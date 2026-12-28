// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;

/// calcIntentPos (packages/kit-dnd/src/calcIntentPos/calcIntentPos.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/calcIntentPos/calcIntentPos.ts:21#calcIntentPos
pub fn p_calcIntentPos_calcIntentPos(bound: &[V], args: &[V]) -> R {
    let v_event = args.get(0).unwrap_or(&V::Undef);
    let mut v_options = arg(args, 1);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_clientY: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_clientX: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_initialClientX: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_initialClientY: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_targetWidth: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_targetHeight: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_targetX: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_targetY: V = V::Undef;
    let mut v_check_10: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_cols: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_edgeSize: V = V::Undef;
    let mut v_value_13: V = V::Undef;
    let mut v_value_14: V = V::Undef;
    let mut v_intent: V = V::Undef;
    let mut v_offsetX: V = V::Undef;
    let mut v_offsetY: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_value_21: V = V::Undef;
    let mut v_value_22: V = V::Undef;
    let mut v_value_23: V = V::Undef;
    let mut v_value_24: V = V::Undef;
    if truthy(&is_undefined(&v_options)) {
        v_options = obj(vec![]);
    }
    v_check_1 = destructure(v_event, &crate::lit!("clientY"), &crate::lit!("event"))?;
    v_part_2 = member(v_event, &crate::lit!("clientY"))?;
    v_clientY = v_part_2.clone();
    v_part_3 = member(v_event, &crate::lit!("clientX"))?;
    v_clientX = v_part_3.clone();
    v_part_4 = member(v_event, &crate::lit!("initialClientX"))?;
    v_initialClientX = v_part_4.clone();
    v_part_5 = member(v_event, &crate::lit!("initialClientY"))?;
    v_initialClientY = v_part_5.clone();
    v_part_6 = member(v_event, &crate::lit!("targetWidth"))?;
    if truthy(&is_undefined(&v_part_6)) {
        v_part_6 = n(0.0_f64);
    }
    v_targetWidth = v_part_6.clone();
    v_part_7 = member(v_event, &crate::lit!("targetHeight"))?;
    if truthy(&is_undefined(&v_part_7)) {
        v_part_7 = n(0.0_f64);
    }
    v_targetHeight = v_part_7.clone();
    v_part_8 = member(v_event, &crate::lit!("targetX"))?;
    if truthy(&is_undefined(&v_part_8)) {
        v_part_8 = n(0.0_f64);
    }
    v_targetX = v_part_8.clone();
    v_part_9 = member(v_event, &crate::lit!("targetY"))?;
    if truthy(&is_undefined(&v_part_9)) {
        v_part_9 = n(0.0_f64);
    }
    v_targetY = v_part_9.clone();
    v_check_10 = destructure(&v_options, &crate::lit!("cols"), &crate::lit!("options"))?;
    v_part_11 = member(&v_options, &crate::lit!("cols"))?;
    if truthy(&is_undefined(&v_part_11)) {
        v_part_11 = n(12.0_f64);
    }
    v_cols = v_part_11.clone();
    v_part_12 = member(&v_options, &crate::lit!("edgeSize"))?;
    if truthy(&is_undefined(&v_part_12)) {
        v_part_12 = n(8.0_f64);
    }
    v_edgeSize = v_part_12.clone();
    v_value_13 = p_KitDnd_DndIntents_value(&[], &[])?;
    v_value_14 = p_KitDnd_DndIntents_value(&[], &[])?;
    v_intent = obj(vec![("x", member(&v_value_13, &crate::lit!("same"))?), ("y", member(&v_value_14, &crate::lit!("same"))?), ("colX", n(0.0_f64)), ("colY", n(0.0_f64)), ("edgeY", V::Undef), ("edgeX", V::Undef), ("posQuarter", V::Undef)]);
    v_offsetX = (match (&v_clientX, &v_targetX,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) - (*scalar_1))), _ => arith("sub", &v_clientX, &v_targetX)? });
    v_offsetY = (match (&v_clientY, &v_targetY,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) - (*scalar_1))), _ => arith("sub", &v_clientY, &v_targetY)? });
    v_called_15 = method_call(&(match (&v_offsetX, &v_targetWidth, &v_cols,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => V::Num(((*scalar_0) / ((*scalar_1) / (*scalar_2)))), _ => arith("div", &v_offsetX, &arith("div", &v_targetWidth, &v_cols)?)? }), &crate::lit!("toFixed"), &[n(0.0_f64)], false, false, "")?;
    v_port_16 = adapters::port("js.Number", &[v_called_15.clone()], "Number")?;
    v_port_17 = adapters::port("js.Math.ceil", &[v_port_16.clone()], "Math.ceil")?;
    let _ = put(&v_intent, &crate::lit!("colX"), v_port_17.clone()).map(|_| V::Null)?;
    v_called_18 = method_call(&(match (&v_offsetY, &v_targetHeight, &v_cols,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => V::Num(((*scalar_0) / ((*scalar_1) / (*scalar_2)))), _ => arith("div", &v_offsetY, &arith("div", &v_targetHeight, &v_cols)?)? }), &crate::lit!("toFixed"), &[n(0.0_f64)], false, false, "")?;
    v_port_19 = adapters::port("js.Number", &[v_called_18.clone()], "Number")?;
    v_port_20 = adapters::port("js.Math.ceil", &[v_port_19.clone()], "Math.ceil")?;
    let _ = put(&v_intent, &crate::lit!("colY"), v_port_20.clone()).map(|_| V::Null)?;
    if truthy(&{ let t = compare("gt", &member(&v_intent, &crate::lit!("colX"))?, &n(6.0_f64))?; if truthy(&t) { compare("le", &member(&v_intent, &crate::lit!("colY"))?, &n(6.0_f64))? } else { t } }) {
        let _ = put(&v_intent, &crate::lit!("posQuarter"), crate::lit!("top-right")).map(|_| V::Null)?;
    } else if truthy(&{ let t = compare("le", &member(&v_intent, &crate::lit!("colX"))?, &n(6.0_f64))?; if truthy(&t) { compare("le", &member(&v_intent, &crate::lit!("colY"))?, &n(6.0_f64))? } else { t } }) {
        let _ = put(&v_intent, &crate::lit!("posQuarter"), crate::lit!("top-left")).map(|_| V::Null)?;
    } else if truthy(&{ let t = compare("le", &member(&v_intent, &crate::lit!("colX"))?, &n(6.0_f64))?; if truthy(&t) { compare("gt", &member(&v_intent, &crate::lit!("colY"))?, &n(6.0_f64))? } else { t } }) {
        let _ = put(&v_intent, &crate::lit!("posQuarter"), crate::lit!("bottom-left")).map(|_| V::Null)?;
    } else if truthy(&{ let t = compare("gt", &member(&v_intent, &crate::lit!("colX"))?, &n(6.0_f64))?; if truthy(&t) { compare("gt", &member(&v_intent, &crate::lit!("colY"))?, &n(6.0_f64))? } else { t } }) {
        let _ = put(&v_intent, &crate::lit!("posQuarter"), crate::lit!("bottom-right")).map(|_| V::Null)?;
    }
    if (match (&v_offsetX, &v_edgeSize,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &v_offsetX, &v_edgeSize)?) }) {
        let _ = put(&v_intent, &crate::lit!("edgeX"), crate::lit!("left")).map(|_| V::Null)?;
    } else if (match (&v_targetWidth, &v_offsetX, &v_edgeSize,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => (((*scalar_0) - (*scalar_1)) < (*scalar_2)), _ => truthy(&compare("lt", &arith("sub", &v_targetWidth, &v_offsetX)?, &v_edgeSize)?) }) {
        let _ = put(&v_intent, &crate::lit!("edgeX"), crate::lit!("right")).map(|_| V::Null)?;
    }
    if (match (&v_offsetY, &v_edgeSize,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &v_offsetY, &v_edgeSize)?) }) {
        let _ = put(&v_intent, &crate::lit!("edgeY"), crate::lit!("top")).map(|_| V::Null)?;
    } else if (match (&v_targetHeight, &v_offsetY, &v_edgeSize,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => (((*scalar_0) - (*scalar_1)) < (*scalar_2)), _ => truthy(&compare("lt", &arith("sub", &v_targetHeight, &v_offsetY)?, &v_edgeSize)?) }) {
        let _ = put(&v_intent, &crate::lit!("edgeY"), crate::lit!("bottom")).map(|_| V::Null)?;
    }
    if (match (&v_clientX, &v_initialClientX,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) > (*scalar_1)), _ => truthy(&compare("gt", &v_clientX, &v_initialClientX)?) }) {
        v_value_21 = p_KitDnd_DndIntents_value(&[], &[])?;
        let _ = put(&v_intent, &crate::lit!("x"), member(&v_value_21, &crate::lit!("right"))?).map(|_| V::Null)?;
    } else if (match (&v_clientX, &v_initialClientX,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &v_clientX, &v_initialClientX)?) }) {
        v_value_22 = p_KitDnd_DndIntents_value(&[], &[])?;
        let _ = put(&v_intent, &crate::lit!("x"), member(&v_value_22, &crate::lit!("left"))?).map(|_| V::Null)?;
    }
    if (match (&v_clientY, &v_initialClientY,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) > (*scalar_1)), _ => truthy(&compare("gt", &v_clientY, &v_initialClientY)?) }) {
        v_value_23 = p_KitDnd_DndIntents_value(&[], &[])?;
        let _ = put(&v_intent, &crate::lit!("y"), member(&v_value_23, &crate::lit!("down"))?).map(|_| V::Null)?;
    } else if (match (&v_clientY, &v_initialClientY,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &v_clientY, &v_initialClientY)?) }) {
        v_value_24 = p_KitDnd_DndIntents_value(&[], &[])?;
        let _ = put(&v_intent, &crate::lit!("y"), member(&v_value_24, &crate::lit!("up"))?).map(|_| V::Null)?;
    }
    return Ok(v_intent.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// calcIntentDataKeys (packages/kit-dnd/src/calcIntentDataKeys/calcIntentDataKeys.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/calcIntentDataKeys/calcIntentDataKeys.ts:11#calcIntentDataKeys
pub fn p_calcIntentDataKeys_calcIntentDataKeys(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_toIndex: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_toDataKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_fromIndex: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_fromDataKeys: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_toRelativeLeadingKeys: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_toIndexRelativeFirst: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_willBeParent: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_wasBeforeRelative: V = V::Undef;
    let mut v_value_13: V = V::Undef;
    let mut v_t_15: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_called_17: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_called_19: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    let mut v_willBeDirectRoot: V = V::Undef;
    let mut v_value_20: V = V::Undef;
    let mut v_called_21: V = V::Undef;
    let mut v_hasSameDirectRoot: V = V::Undef;
    let mut v_value_22: V = V::Undef;
    let mut v_value_23: V = V::Undef;
    let mut v_value_24: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_value_25: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("toIndex"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("toIndex"))?;
    v_toIndex = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("toDataKeys"))?;
    v_toDataKeys = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("fromIndex"))?;
    v_fromIndex = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("fromDataKeys"))?;
    v_fromDataKeys = v_part_5.clone();
    if truthy(&compare("lt", &member(&v_fromDataKeys, &crate::lit!("size"))?, &member(&v_toDataKeys, &crate::lit!("size"))?)?) {
        v_called_6 = method_call(&v_toDataKeys, &crate::lit!("slice"), &[n(0.0_f64), add(&member(&v_fromDataKeys, &crate::lit!("size"))?, &n(1.0_f64))?], false, false, "toDataKeys.slice")?;
        v_toRelativeLeadingKeys = v_called_6.clone();
        v_called_7 = method_call(&v_toRelativeLeadingKeys, &crate::lit!("last"), &[], false, false, "toRelativeLeadingKeys.last")?;
        v_toIndexRelativeFirst = v_called_7.clone();
        v_called_9 = method_call(&v_fromDataKeys, &crate::lit!("push"), &[v_fromIndex.clone()], false, false, "fromDataKeys.push")?;
        v_called_8 = method_call(&v_toRelativeLeadingKeys, &crate::lit!("equals"), &[v_called_9.clone()], false, false, "toRelativeLeadingKeys.equals")?;
        v_willBeParent = v_called_8.clone();
        v_t_12 = V::Bool(strict_eq(&type_of(&v_toIndexRelativeFirst), &crate::lit!("number")));
        if truthy(&v_t_12) {
            v_called_10 = method_call(&v_toRelativeLeadingKeys, &crate::lit!("splice"), &[n(-1.0_f64), n(1.0_f64)], false, false, "toRelativeLeadingKeys.splice")?;
            v_called_11 = method_call(&v_called_10, &crate::lit!("equals"), &[v_fromDataKeys.clone()], false, false, "")?;
            v_t_12 = v_called_11.clone();
        }
        v_wasBeforeRelative = (if truthy(&V::Bool(truthy(&v_t_12))) { (match (&v_fromIndex, &v_toIndexRelativeFirst,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &v_fromIndex, &v_toIndexRelativeFirst)? }) } else { v_t_12.clone() });
        v_value_13 = p_KitDnd_DndIntents_value(&[], &[])?;
        return Ok(obj(vec![("wasBeforeRelative", v_wasBeforeRelative.clone()), ("willBeParent", v_willBeParent.clone()), ("level", member(&v_value_13, &crate::lit!("down"))?)]));
    } else if truthy(&compare("gt", &member(&v_fromDataKeys, &crate::lit!("size"))?, &member(&v_toDataKeys, &crate::lit!("size"))?)?) {
        v_t_15 = member(&v_toDataKeys, &crate::lit!("size"))?;
        v_called_14 = method_call(&v_fromDataKeys, &crate::lit!("slice"), &[n(0.0_f64), add(&(if truthy(&V::Bool(truthy(&v_t_15))) { v_t_15.clone() } else { n(0.0_f64) }), &n(1.0_f64))?], false, false, "fromDataKeys.slice")?;
        v_called_17 = method_call(&v_toDataKeys, &crate::lit!("push"), &[v_toIndex.clone()], false, false, "toDataKeys.push")?;
        v_called_16 = method_call(&v_called_14, &crate::lit!("equals"), &[v_called_17.clone()], false, false, "")?;
        v_willBeParent = v_called_16.clone();
        v_called_19 = method_call(&v_toDataKeys, &crate::lit!("push"), &[v_toIndex.clone()], false, false, "toDataKeys.push")?;
        v_called_18 = method_call(&v_fromDataKeys, &crate::lit!("equals"), &[v_called_19.clone()], false, false, "fromDataKeys.equals")?;
        v_willBeDirectRoot = v_called_18.clone();
        v_value_20 = p_KitDnd_DndIntents_value(&[], &[])?;
        return Ok(obj(vec![("isParent", (if truthy(&V::Bool(truthy(&v_willBeParent))) { V::Bool(strict_eq(&arith("sub", &member(&v_fromDataKeys, &crate::lit!("size"))?, &member(&v_toDataKeys, &crate::lit!("size"))?)?, &n(1.0_f64))) } else { v_willBeParent.clone() })), ("willBeParent", v_willBeParent.clone()), ("willBeDirectRoot", v_willBeDirectRoot.clone()), ("level", member(&v_value_20, &crate::lit!("up"))?)]));
    } else {
        v_called_21 = method_call(&v_fromDataKeys, &crate::lit!("equals"), &[v_toDataKeys.clone()], false, false, "fromDataKeys.equals")?;
        v_hasSameDirectRoot = v_called_21.clone();
        if truthy(&not(&V::Bool(truthy(&v_hasSameDirectRoot)))) {
            v_value_22 = p_KitDnd_DndIntents_value(&[], &[])?;
            return Ok(obj(vec![("level", member(&v_value_22, &crate::lit!("switch"))?)]));
        } else if truthy(&V::Bool(strict_eq(&v_fromIndex, &v_toIndex))) {
            return Ok(V::Undef);
        } else {
            v_wasBeforeRelative = (match (&v_fromIndex, &v_toIndex,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &v_fromIndex, &v_toIndex)? });
            v_value_23 = p_KitDnd_DndIntents_value(&[], &[])?;
            if truthy(&V::Bool(truthy(&v_wasBeforeRelative))) {
                v_value_24 = p_KitDnd_DndIntents_value(&[], &[])?;
                v_t_26 = member(&v_value_24, &crate::lit!("down"))?;
            } else {
                v_value_25 = p_KitDnd_DndIntents_value(&[], &[])?;
                v_t_26 = member(&v_value_25, &crate::lit!("up"))?;
            }
            return Ok(obj(vec![("wasBeforeRelative", v_wasBeforeRelative.clone()), ("level", member(&v_value_23, &crate::lit!("same"))?), ("container", v_t_26.clone())]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// genId (packages/kit-dnd/src/genId/genId.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/genId/genId.ts:19#genId
pub fn p_genId_genId(bound: &[V], args: &[V]) -> R {
    let mut v_length = arg(args, 0);
    let mut v_prefix = arg(args, 1);
    let mut v_left_4: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    if truthy(&is_undefined(&v_length)) {
        v_length = n(9.0_f64);
    }
    if truthy(&is_undefined(&v_prefix)) {
        v_prefix = crate::lit!("_");
    }
    v_left_4 = v_prefix.clone();
    v_port_1 = adapters::port("js.Math.random", &[], "Math.random")?;
    v_called_2 = method_call(&v_port_1, &crate::lit!("toString"), &[n(36.0_f64)], false, false, "")?;
    v_called_3 = method_call(&v_called_2, &crate::lit!("slice"), &[n(2.0_f64), v_length.clone()], false, false, "")?;
    return Ok(add(&v_left_4, &v_called_3)?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndIntents (made once)
/// @origin @ui-schema/kit-dnd@0.0.0/KitDnd/KitDnd.ts:35#DndIntents (made once)
pub fn p_KitDnd_DndIntents_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("KitDnd_DndIntents_value"))?) {
        return Ok(property(&v_app, &crate::lit!("KitDnd_DndIntents_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("KitDnd_DndIntents_value"), obj(vec![("switch", crate::lit!("switch")), ("same", crate::lit!("same")), ("up", crate::lit!("up")), ("down", crate::lit!("down")), ("left", crate::lit!("left")), ("right", crate::lit!("right"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("KitDnd_DndIntents_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// KitDndProviderContext (made once)
/// @origin @ui-schema/kit-dnd@0.0.0/KitDndProvider/KitDndProvider.tsx:12#KitDndProviderContext (made once)
pub fn p_KitDndProvider_KitDndProviderContext_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("KitDndProvider_KitDndProviderContext_value"))?) {
        return Ok(property(&v_app, &crate::lit!("KitDndProvider_KitDndProviderContext_value"))?);
    } else {
        v_port_1 = adapters::port("react.createContext", &[V::Undef], "React.createContext")?;
        let _ = put(&v_app, &crate::lit!("KitDndProvider_KitDndProviderContext_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("KitDndProvider_KitDndProviderContext_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useKitDnd (packages/kit-dnd/src/KitDndProvider/KitDndProvider.tsx)
/// @origin @ui-schema/kit-dnd@0.0.0/KitDndProvider/KitDndProvider.tsx:14#useKitDnd
pub fn p_KitDndProvider_useKitDnd(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_value_1 = p_KitDndProvider_KitDndProviderContext_value(&[], &[])?;
    v_port_2 = adapters::port("react.useContext", &[v_value_1.clone()], "React.useContext")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// KitDndProvider (packages/kit-dnd/src/KitDndProvider/KitDndProvider.tsx)
/// @origin @ui-schema/kit-dnd@0.0.0/KitDndProvider/KitDndProvider.tsx:16#KitDndProvider
pub fn p_KitDndProvider_KitDndProvider(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_onMove: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_scope: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_ctx: V = V::Undef;
    let mut v_value_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("onMove"))?;
    v_onMove = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("scope"))?;
    v_scope = v_part_4.clone();
    v_port_5 = adapters::port("react.useMemo", &[proc_value(p_KitDndProvider_KitDndProvider_lambda_155, vec![v_onMove.clone(), v_scope.clone()], ""), arr(vec![v_onMove.clone(), v_scope.clone()])], "React.useMemo")?;
    v_ctx = v_port_5.clone();
    v_value_6 = p_KitDndProvider_KitDndProviderContext_value(&[], &[])?;
    v_port_7 = adapters::port("framework.element", &[member(&v_value_6, &crate::lit!("Provider"))?, obj(vec![("value", v_ctx.clone())]), v_children.clone()], "")?;
    return Ok(v_port_7.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDraggable (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:25#useDraggable
pub fn p_useDraggable_useDraggable(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_item: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_allowedTypes: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_localScope: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_refRoot: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_done_8: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_disableDrag: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_setDisableDrag: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_r_14: V = V::Undef;
    let mut v_check_15: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_onMove: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_scope: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_done_20: V = V::Undef;
    let mut v_part_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_check_23: V = V::Undef;
    let mut v_part_24: V = V::Undef;
    let mut v_isOver: V = V::Undef;
    let mut v_part_25: V = V::Undef;
    let mut v_canDrop: V = V::Undef;
    let mut v_part_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_drop: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_done_31: V = V::Undef;
    let mut v_part_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_check_34: V = V::Undef;
    let mut v_part_35: V = V::Undef;
    let mut v_canDrag: V = V::Undef;
    let mut v_part_36: V = V::Undef;
    let mut v_isDragging: V = V::Undef;
    let mut v_part_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_drag: V = V::Undef;
    let mut v_part_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_preview: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("item"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("item"))?;
    v_item = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("allowedTypes"))?;
    v_allowedTypes = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("scope"))?;
    v_localScope = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("refRoot"))?;
    v_refRoot = v_part_5.clone();
    v_port_6 = or_not_iterable(adapters::port("react.useState", &[V::Bool(false)], "React.useState"))?;
    v_port_7 = adapters::port("js.iterator", &[v_port_6.clone()], "")?;
    v_done_8 = V::Bool(false);
    v_part_9 = V::Undef;
    if truthy(&not(&v_done_8)) {
        v_port_10 = adapters::port("js.next", &[v_port_7.clone()], "")?;
        if truthy(&member(&v_port_10, &crate::lit!("done"))?) {
            v_done_8 = V::Bool(true);
        } else {
            v_part_9 = member(&v_port_10, &crate::lit!("value"))?;
        }
    }
    v_disableDrag = v_part_9.clone();
    v_part_11 = V::Undef;
    if truthy(&not(&v_done_8)) {
        v_port_12 = adapters::port("js.next", &[v_port_7.clone()], "")?;
        if truthy(&member(&v_port_12, &crate::lit!("done"))?) {
            v_done_8 = V::Bool(true);
        } else {
            v_part_11 = member(&v_port_12, &crate::lit!("value"))?;
        }
    }
    v_setDisableDrag = v_part_11.clone();
    if truthy(&not(&v_done_8)) {
        v_port_13 = adapters::port("js.iteratorClose", &[v_port_7.clone()], "")?;
    }
    v_r_14 = p_KitDndProvider_useKitDnd(&[], &[])?;
    v_check_15 = destructure(&v_r_14, &crate::lit!("onMove"), &V::Null)?;
    v_part_16 = member(&v_r_14, &crate::lit!("onMove"))?;
    v_onMove = v_part_16.clone();
    v_part_17 = member(&v_r_14, &crate::lit!("scope"))?;
    v_scope = v_part_17.clone();
    v_port_18 = or_not_iterable(adapters::port("react-dnd.useDrop", &[proc_value(p_useDraggable_useDraggable_lambda_156, vec![v_localScope.clone(), v_scope.clone(), v_item.clone(), v_allowedTypes.clone(), v_onMove.clone(), v_refRoot.clone()], ""), arr(vec![v_item.clone(), v_localScope.clone(), v_scope.clone(), v_allowedTypes.clone(), v_refRoot.clone()])], "useDrop"))?;
    v_port_19 = adapters::port("js.iterator", &[v_port_18.clone()], "")?;
    v_done_20 = V::Bool(false);
    v_part_21 = V::Undef;
    if truthy(&not(&v_done_20)) {
        v_port_22 = adapters::port("js.next", &[v_port_19.clone()], "")?;
        if truthy(&member(&v_port_22, &crate::lit!("done"))?) {
            v_done_20 = V::Bool(true);
        } else {
            v_part_21 = member(&v_port_22, &crate::lit!("value"))?;
        }
    }
    v_check_23 = destructure(&v_part_21, &crate::lit!("isOver"), &V::Null)?;
    v_part_24 = member(&v_part_21, &crate::lit!("isOver"))?;
    v_isOver = v_part_24.clone();
    v_part_25 = member(&v_part_21, &crate::lit!("canDrop"))?;
    v_canDrop = v_part_25.clone();
    v_part_26 = V::Undef;
    if truthy(&not(&v_done_20)) {
        v_port_27 = adapters::port("js.next", &[v_port_19.clone()], "")?;
        if truthy(&member(&v_port_27, &crate::lit!("done"))?) {
            v_done_20 = V::Bool(true);
        } else {
            v_part_26 = member(&v_port_27, &crate::lit!("value"))?;
        }
    }
    v_drop = v_part_26.clone();
    if truthy(&not(&v_done_20)) {
        v_port_28 = adapters::port("js.iteratorClose", &[v_port_19.clone()], "")?;
    }
    v_port_29 = or_not_iterable(adapters::port("react-dnd.useDrag", &[proc_value(p_useDraggable_useDraggable_lambda_157, vec![v_localScope.clone(), v_scope.clone(), v_item.clone(), v_disableDrag.clone()], ""), arr(vec![v_item.clone(), v_localScope.clone(), v_scope.clone(), v_disableDrag.clone()])], "useDrag"))?;
    v_port_30 = adapters::port("js.iterator", &[v_port_29.clone()], "")?;
    v_done_31 = V::Bool(false);
    v_part_32 = V::Undef;
    if truthy(&not(&v_done_31)) {
        v_port_33 = adapters::port("js.next", &[v_port_30.clone()], "")?;
        if truthy(&member(&v_port_33, &crate::lit!("done"))?) {
            v_done_31 = V::Bool(true);
        } else {
            v_part_32 = member(&v_port_33, &crate::lit!("value"))?;
        }
    }
    v_check_34 = destructure(&v_part_32, &crate::lit!("canDrag"), &V::Null)?;
    v_part_35 = member(&v_part_32, &crate::lit!("canDrag"))?;
    v_canDrag = v_part_35.clone();
    v_part_36 = member(&v_part_32, &crate::lit!("isDragging"))?;
    v_isDragging = v_part_36.clone();
    v_part_37 = V::Undef;
    if truthy(&not(&v_done_31)) {
        v_port_38 = adapters::port("js.next", &[v_port_30.clone()], "")?;
        if truthy(&member(&v_port_38, &crate::lit!("done"))?) {
            v_done_31 = V::Bool(true);
        } else {
            v_part_37 = member(&v_port_38, &crate::lit!("value"))?;
        }
    }
    v_drag = v_part_37.clone();
    v_part_39 = V::Undef;
    if truthy(&not(&v_done_31)) {
        v_port_40 = adapters::port("js.next", &[v_port_30.clone()], "")?;
        if truthy(&member(&v_port_40, &crate::lit!("done"))?) {
            v_done_31 = V::Bool(true);
        } else {
            v_part_39 = member(&v_port_40, &crate::lit!("value"))?;
        }
    }
    v_preview = v_part_39.clone();
    if truthy(&not(&v_done_31)) {
        v_port_41 = adapters::port("js.iteratorClose", &[v_port_30.clone()], "")?;
    }
    return Ok(obj(vec![("isOver", v_isOver.clone()), ("canDrop", v_canDrop.clone()), ("drop", v_drop.clone()), ("isDragging", v_isDragging.clone()), ("drag", v_drag.clone()), ("preview", v_preview.clone()), ("setDisableDrag", v_setDisableDrag.clone()), ("canDrag", (if truthy(&V::Bool(truthy(&v_canDrag))) { not(&V::Bool(truthy(&v_disableDrag))) } else { v_canDrag.clone() }))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnIntent (packages/kit-dnd/src/useOnIntent/useOnIntent.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useOnIntent/useOnIntent.ts:21#useOnIntent
pub fn p_useOnIntent_useOnIntent(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_cols: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_edgeSize: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_initialHoverClientOffset: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_onIntent: V = V::Undef;
    if truthy(&is_undefined(&v_arg_0)) {
        v_arg_0 = obj(vec![]);
    }
    v_check_1 = destructure(&v_arg_0, &crate::lit!("cols"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("cols"))?;
    v_cols = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("edgeSize"))?;
    v_edgeSize = v_part_3.clone();
    v_port_4 = adapters::port("react.useRef", &[V::Undef], "React.useRef")?;
    v_initialHoverClientOffset = v_port_4.clone();
    v_port_5 = adapters::port("react.useCallback", &[proc_value(p_useOnIntent_useOnIntent_lambda_158, vec![v_initialHoverClientOffset.clone(), v_cols.clone(), v_edgeSize.clone()], ""), arr(vec![v_cols.clone(), v_edgeSize.clone()])], "React.useCallback")?;
    v_onIntent = v_port_5.clone();
    return Ok(obj(vec![("onIntent", v_onIntent.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// addNestKey (packages/kit-dnd/src/Utils/addNestKey/addNestKey.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/Utils/addNestKey/addNestKey.ts:3#addNestKey
pub fn p_addNestKey_addNestKey(bound: &[V], args: &[V]) -> R {
    let v_nestKey = args.get(0).unwrap_or(&V::Undef);
    let v_keys = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    if truthy(&V::Bool(truthy(v_nestKey))) {
        v_port_1 = adapters::port("immutable.List", &[arr(vec![])], "List")?;
        v_port_2 = adapters::port("immutable.reduce", &[(*v_keys).clone(), proc_value(p_addNestKey_addNestKey_lambda_159, vec![(*v_nestKey).clone()], ""), v_port_1.clone()], "keys.reduce")?;
        v_t_3 = v_port_2.clone();
    } else {
        v_t_3 = (*v_keys).clone();
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkIsOtherTarget (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/Utils/checkIsOtherTarget/checkIsOtherTarget.ts:3#checkIsOtherTarget
pub fn p_checkIsOtherTarget_checkIsOtherTarget(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_toIndex: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_toDataKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_fromIndex: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_fromDataKeys: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_sameKeys: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("toIndex"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("toIndex"))?;
    v_toIndex = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("toDataKeys"))?;
    v_toDataKeys = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("fromIndex"))?;
    v_fromIndex = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("fromDataKeys"))?;
    v_fromDataKeys = v_part_5.clone();
    v_called_6 = method_call(&v_fromDataKeys, &crate::lit!("equals"), &[v_toDataKeys.clone()], false, false, "fromDataKeys.equals")?;
    v_sameKeys = v_called_6.clone();
    return Ok({ let t = not(&V::Bool(truthy(&v_sameKeys))); if truthy(&t) { t } else { V::Bool(!strict_eq(&v_toIndex, &v_fromIndex)) } });
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// moveDraggedValue (packages/kit-dnd/src/Utils/moveDraggedValue/moveDraggedValue.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/Utils/moveDraggedValue/moveDraggedValue.ts:12#moveDraggedValue
pub fn p_moveDraggedValue_moveDraggedValue(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_fromKeys = args.get(1).unwrap_or(&V::Undef);
    let v_fromIndex = args.get(2).unwrap_or(&V::Undef);
    let v_toKeys = args.get(3).unwrap_or(&V::Undef);
    let v_toIndex = args.get(4).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_item: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.push", &[(*v_fromKeys).clone(), (*v_fromIndex).clone()], "fromKeys.push")?;
    v_port_2 = adapters::port("immutable.getIn", &[v_store.clone(), v_port_1.clone()], "store.getIn")?;
    v_item = v_port_2.clone();
    v_port_3 = adapters::port("immutable.updateIn", &[v_store.clone(), (*v_fromKeys).clone(), proc_value(p_moveDraggedValue_moveDraggedValue_lambda_160, vec![(*v_fromIndex).clone(), (*v_fromKeys).clone()], "")], "")?;
    v_port_4 = adapters::port("immutable.updateIn", &[v_port_3.clone(), (*v_toKeys).clone(), proc_value(p_moveDraggedValue_moveDraggedValue_lambda_161, vec![(*v_toIndex).clone(), v_item.clone(), (*v_toKeys).clone()], "")], "")?;
    v_store = v_port_4.clone();
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// KitDndProvider_KitDndProvider_lambda_155 (packages/kit-dnd/src/KitDndProvider/KitDndProvider.tsx)
/// @origin @ui-schema/kit-dnd@0.0.0/KitDndProvider/KitDndProvider.tsx:23#KitDndProvider_KitDndProvider_lambda_155
pub fn p_KitDndProvider_KitDndProvider_lambda_155(bound: &[V], args: &[V]) -> R {
    let mut v_onMove = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_scope = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    return Ok(obj(vec![("onMove", v_onMove.clone()), ("scope", v_scope.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDraggable_useDraggable_lambda_156 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:51#useDraggable_useDraggable_lambda_156
pub fn p_useDraggable_useDraggable_lambda_156(bound: &[V], args: &[V]) -> R {
    let mut v_localScope = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_scope = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_item = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_allowedTypes = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_onMove = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_refRoot = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 5) };
    let mut v_method_1: V = V::Undef;
    v_method_1 = proc_value(p_useDraggable_useDraggable_lambda_156_lambda_280, vec![v_onMove.clone(), v_refRoot.clone(), v_item.clone()], "hover");
    return Ok(obj(vec![("accept", (if truthy(&V::Bool(truthy(&v_localScope))) { v_localScope.clone() } else { (if truthy(&V::Bool(truthy(&v_scope))) { add(&crate::lit!("_"), &v_scope)? } else { crate::lit!("_") }) })), ("options", obj(vec![])), ("collect", proc_value(p_useDraggable_useDraggable_lambda_156_lambda_278, vec![], "collect")), ("canDrop", proc_value(p_useDraggable_useDraggable_lambda_156_lambda_279, vec![v_item.clone(), v_allowedTypes.clone()], "canDrop")), ("hover", v_method_1.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDraggable_useDraggable_lambda_157 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:83#useDraggable_useDraggable_lambda_157
pub fn p_useDraggable_useDraggable_lambda_157(bound: &[V], args: &[V]) -> R {
    let mut v_localScope = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_scope = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_item = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_disableDrag = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    return Ok(obj(vec![("type", (if truthy(&V::Bool(truthy(&v_localScope))) { v_localScope.clone() } else { (if truthy(&V::Bool(truthy(&v_scope))) { add(&crate::lit!("_"), &v_scope)? } else { crate::lit!("_") }) })), ("item", merge_maps(&arr(vec![v_item.clone()]))?), ("collect", proc_value(p_useDraggable_useDraggable_lambda_157_lambda_281, vec![], "collect")), ("canDrag", proc_value(p_useDraggable_useDraggable_lambda_157_lambda_282, vec![v_disableDrag.clone()], "canDrag")), ("isDragging", proc_value(p_useDraggable_useDraggable_lambda_157_lambda_283, vec![v_item.clone()], "isDragging"))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnIntent_useOnIntent_lambda_158 (packages/kit-dnd/src/useOnIntent/useOnIntent.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useOnIntent/useOnIntent.ts:29#useOnIntent_useOnIntent_lambda_158
pub fn p_useOnIntent_useOnIntent_lambda_158(bound: &[V], args: &[V]) -> R {
    let mut v_cb = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_initialHoverClientOffset = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_cols = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_edgeSize = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    return Ok(proc_value(p_useOnIntent_useOnIntent_lambda_158_lambda_284, vec![v_initialHoverClientOffset.clone(), v_cols.clone(), v_edgeSize.clone(), v_cb.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// addNestKey_addNestKey_lambda_159 (packages/kit-dnd/src/Utils/addNestKey/addNestKey.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/Utils/addNestKey/addNestKey.ts:6#addNestKey_addNestKey_lambda_159
pub fn p_addNestKey_addNestKey_lambda_159(bound: &[V], args: &[V]) -> R {
    let mut v_nk = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_sk = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_nestKey = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.List", &[arr(vec![v_nestKey.clone()])], "List")?;
    v_port_2 = adapters::port("immutable.concat", &[v_nk.clone(), v_sk.clone(), v_port_1.clone()], "nk.concat")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// moveDraggedValue_moveDraggedValue_lambda_160 (packages/kit-dnd/src/Utils/moveDraggedValue/moveDraggedValue.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/Utils/moveDraggedValue/moveDraggedValue.ts:26#moveDraggedValue_moveDraggedValue_lambda_160
pub fn p_moveDraggedValue_moveDraggedValue_lambda_160(bound: &[V], args: &[V]) -> R {
    let mut v_list = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_fromIndex = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_fromKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    if truthy(&is_undefined(&v_list)) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_list = v_port_1.clone();
    }
    if truthy(&has_property(&v_list, &crate::lit!("splice"))?) {
        v_port_2 = adapters::port("immutable.splice", &[v_list.clone(), v_fromIndex.clone(), n(1.0_f64)], "list.splice")?;
        return Ok(v_port_2.clone());
    } else {
        v_port_3 = adapters::port("immutable.push", &[v_fromKeys.clone(), v_fromIndex.clone()], "fromKeys.push")?;
        v_port_4 = adapters::port("immutable.toJS", &[v_port_3.clone()], "")?;
        v_port_5 = adapters::port("js.new.Error", &[add(&crate::lit!("try to move item from list, which is not of type list "), &string_join(&v_port_4, &crate::lit!("."))?)?], "")?;
        return Err(v_port_5.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// moveDraggedValue_moveDraggedValue_lambda_161 (packages/kit-dnd/src/Utils/moveDraggedValue/moveDraggedValue.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/Utils/moveDraggedValue/moveDraggedValue.ts:38#moveDraggedValue_moveDraggedValue_lambda_161
pub fn p_moveDraggedValue_moveDraggedValue_lambda_161(bound: &[V], args: &[V]) -> R {
    let mut v_list = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_toIndex = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_item = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_toKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    if truthy(&is_undefined(&v_list)) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_list = v_port_1.clone();
    }
    if truthy(&has_property(&v_list, &crate::lit!("splice"))?) {
        v_port_2 = adapters::port("immutable.splice", &[v_list.clone(), v_toIndex.clone(), n(0.0_f64), v_item.clone()], "list.splice")?;
        return Ok(v_port_2.clone());
    } else {
        v_port_3 = adapters::port("immutable.push", &[v_toKeys.clone(), v_toIndex.clone()], "toKeys.push")?;
        v_port_4 = adapters::port("immutable.toJS", &[v_port_3.clone()], "")?;
        v_port_5 = adapters::port("js.new.Error", &[add(&crate::lit!("try to move item to list, which is not of type list "), &string_join(&v_port_4, &crate::lit!("."))?)?], "")?;
        return Err(v_port_5.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDraggable_useDraggable_lambda_156_lambda_278 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:54#useDraggable_useDraggable_lambda_156_lambda_278
pub fn p_useDraggable_useDraggable_lambda_156_lambda_278(bound: &[V], args: &[V]) -> R {
    let v_monitor = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_port_1 = adapters::port("react-dnd.isOver", &[(*v_monitor).clone(), obj(vec![("shallow", V::Bool(true))])], "monitor.isOver")?;
    v_port_2 = adapters::port("react-dnd.canDrop", &[(*v_monitor).clone()], "monitor.canDrop")?;
    v_port_3 = adapters::port("react-dnd.getHandlerId", &[(*v_monitor).clone()], "monitor.getHandlerId")?;
    return Ok(obj(vec![("isOver", v_port_1.clone()), ("canDrop", v_port_2.clone()), ("handlerId", v_port_3.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDraggable_useDraggable_lambda_156_lambda_279 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:59#useDraggable_useDraggable_lambda_156_lambda_279
pub fn p_useDraggable_useDraggable_lambda_156_lambda_279(bound: &[V], args: &[V]) -> R {
    let mut v_fromItem = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_monitor = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_item = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_allowedTypes = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_port_1 = adapters::port("react-dnd.isOver", &[v_monitor.clone(), obj(vec![("shallow", V::Bool(true))])], "monitor.isOver")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        return Ok(V::Bool(false));
    } else {
        v_port_2 = adapters::port("immutable.push", &[member(&v_fromItem, &crate::lit!("dataKeys"))?, member(&v_fromItem, &crate::lit!("index"))?], "fromItem.dataKeys.push")?;
        v_port_3 = adapters::port("immutable.push", &[member(&v_item, &crate::lit!("dataKeys"))?, member(&v_item, &crate::lit!("index"))?], "item.dataKeys.push")?;
        v_port_4 = adapters::port("immutable.equals", &[v_port_2.clone(), v_port_3.clone()], "")?;
        v_t_7 = { let t = not(&V::Bool(truthy(&v_port_4))); if truthy(&t) { V::Bool(!strict_eq(&member(&v_fromItem, &crate::lit!("id"))?, &member(&v_item, &crate::lit!("id"))?)) } else { t } };
        if truthy(&v_t_7) {
            v_t_6 = not(&V::Bool(truthy(&v_allowedTypes)));
            if truthy(&not(&v_t_6)) {
                v_port_5 = adapters::port("immutable.indexOf", &[v_allowedTypes.clone(), member(&v_fromItem, &crate::lit!("type"))?], "allowedTypes.indexOf")?;
                v_t_6 = V::Bool(!strict_eq(&v_port_5, &n(-1.0_f64)));
            }
            v_t_7 = v_t_6.clone();
        }
        return Ok(v_t_7.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDraggable_useDraggable_lambda_156_lambda_280 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:71#useDraggable_useDraggable_lambda_156_lambda_280
pub fn p_useDraggable_useDraggable_lambda_156_lambda_280(bound: &[V], args: &[V]) -> R {
    let mut v_fromItem = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_monitor = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_onMove = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_refRoot = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_item = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_port_1 = adapters::port("react-dnd.canDrop", &[v_monitor.clone()], "monitor.canDrop")?;
    if truthy(&V::Bool(truthy(&v_port_1))) {
        v_called_2 = call_text(&v_onMove, &[obj(vec![("targetElement", member(&v_refRoot, &crate::lit!("current"))?), ("toItem", v_item.clone()), ("fromItem", v_fromItem.clone()), ("monitor", v_monitor.clone())])], "onMove")?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDraggable_useDraggable_lambda_157_lambda_281 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:86#useDraggable_useDraggable_lambda_157_lambda_281
pub fn p_useDraggable_useDraggable_lambda_157_lambda_281(bound: &[V], args: &[V]) -> R {
    let v_monitor = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("react-dnd.isDragging", &[(*v_monitor).clone()], "monitor.isDragging")?;
    v_port_2 = adapters::port("react-dnd.canDrag", &[(*v_monitor).clone()], "monitor.canDrag")?;
    return Ok(obj(vec![("isDragging", v_port_1.clone()), ("canDrag", v_port_2.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}


#[inline]
fn native_p_useDraggable_useDraggable_lambda_157_lambda_282(a0: bool) -> bool {
    (!a0)
}
/// useDraggable_useDraggable_lambda_157_lambda_282 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:90#useDraggable_useDraggable_lambda_157_lambda_282
pub fn p_useDraggable_useDraggable_lambda_157_lambda_282(bound: &[V], args: &[V]) -> R {
    if bound.is_empty() {
        if let Some(out) = (|| -> Option<bool> {
        let a0: bool = match args.get(0)? { V::Bool(v) => *v, _ => return None };
        Some(native_p_useDraggable_useDraggable_lambda_157_lambda_282(a0))
        })() { return Ok(V::Bool(out)); }
    }
    let mut v_disableDrag = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(not(&V::Bool(truthy(&v_disableDrag))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDraggable_useDraggable_lambda_157_lambda_283 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:93#useDraggable_useDraggable_lambda_157_lambda_283
pub fn p_useDraggable_useDraggable_lambda_157_lambda_283(bound: &[V], args: &[V]) -> R {
    let mut v_monitor = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_item = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_index: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_dataKeys: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_tmpItem: V = V::Undef;
    let mut v_itemDataKeys: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    v_check_1 = destructure(&v_item, &crate::lit!("index"), &crate::lit!("item"))?;
    v_part_2 = member(&v_item, &crate::lit!("index"))?;
    v_index = v_part_2.clone();
    v_part_3 = member(&v_item, &crate::lit!("dataKeys"))?;
    v_dataKeys = v_part_3.clone();
    v_port_4 = adapters::port("react-dnd.getItem", &[v_monitor.clone()], "monitor.getItem")?;
    v_tmpItem = v_port_4.clone();
    if truthy(&not(&V::Bool(truthy(&v_tmpItem)))) {
        return Ok(V::Bool(false));
    } else {
        v_itemDataKeys = member(&v_tmpItem, &crate::lit!("dataKeys"))?;
        v_port_5 = adapters::port("immutable.List.isList", &[v_itemDataKeys.clone()], "List.isList")?;
        if truthy(&not(&V::Bool(truthy(&v_port_5)))) {
            v_port_6 = adapters::port("immutable.List", &[v_itemDataKeys.clone()], "List")?;
            v_itemDataKeys = v_port_6.clone();
        }
        v_port_7 = adapters::port("immutable.push", &[member(&v_tmpItem, &crate::lit!("dataKeys"))?, member(&v_tmpItem, &crate::lit!("index"))?], "tmpItem.dataKeys.push")?;
        v_port_8 = adapters::port("immutable.push", &[v_dataKeys.clone(), v_index.clone()], "dataKeys.push")?;
        v_port_9 = adapters::port("immutable.equals", &[v_port_7.clone(), v_port_8.clone()], "")?;
        v_t_14 = v_port_9.clone();
        if truthy(&V::Bool(truthy(&v_t_14))) {
            v_port_10 = adapters::port("immutable.List.isList", &[v_dataKeys.clone()], "List.isList")?;
            if truthy(&not(&V::Bool(truthy(&v_port_10)))) {
                v_port_11 = adapters::port("immutable.List", &[v_dataKeys.clone()], "List")?;
                v_t_12 = v_port_11.clone();
            } else {
                v_t_12 = v_dataKeys.clone();
            }
            v_port_13 = adapters::port("immutable.equals", &[v_itemDataKeys.clone(), v_t_12.clone()], "itemDataKeys.equals")?;
            v_t_14 = v_port_13.clone();
        }
        return Ok(v_t_14.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnIntent_useOnIntent_lambda_158_lambda_284 (packages/kit-dnd/src/useOnIntent/useOnIntent.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useOnIntent/useOnIntent.ts:30#useOnIntent_useOnIntent_lambda_158_lambda_284
pub fn p_useOnIntent_useOnIntent_lambda_158_lambda_284(bound: &[V], args: &[V]) -> R {
    let mut v_details = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_initialHoverClientOffset = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_cols = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_edgeSize = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_cb = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_fromItem: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_toItem: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_monitor: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_targetElement: V = V::Undef;
    let mut v_check_6: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_toDataKeys: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_toIndex: V = V::Undef;
    let mut v_check_9: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_fromDataKeys: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_fromIndex: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_clientOffset: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_r_15: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_initialClientOffset: V = V::Undef;
    let mut v_opt_19: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    let mut v_boundingClientRect: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_t_25: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_t_27: V = V::Undef;
    let mut v_intentNumbers: V = V::Undef;
    let mut v_r_28: V = V::Undef;
    let mut v_intent: V = V::Undef;
    let mut v_r_29: V = V::Undef;
    let mut v_intentKeys: V = V::Undef;
    let mut v_done: V = V::Undef;
    let mut v_called_30: V = V::Undef;
    v_check_1 = destructure(&v_details, &crate::lit!("fromItem"), &crate::lit!("details"))?;
    v_part_2 = member(&v_details, &crate::lit!("fromItem"))?;
    v_fromItem = v_part_2.clone();
    v_part_3 = member(&v_details, &crate::lit!("toItem"))?;
    v_toItem = v_part_3.clone();
    v_part_4 = member(&v_details, &crate::lit!("monitor"))?;
    v_monitor = v_part_4.clone();
    v_part_5 = member(&v_details, &crate::lit!("targetElement"))?;
    v_targetElement = v_part_5.clone();
    v_check_6 = destructure(&v_toItem, &crate::lit!("dataKeys"), &crate::lit!("toItem"))?;
    v_part_7 = member(&v_toItem, &crate::lit!("dataKeys"))?;
    v_toDataKeys = v_part_7.clone();
    v_part_8 = member(&v_toItem, &crate::lit!("index"))?;
    v_toIndex = v_part_8.clone();
    v_check_9 = destructure(&v_fromItem, &crate::lit!("dataKeys"), &crate::lit!("fromItem"))?;
    v_part_10 = member(&v_fromItem, &crate::lit!("dataKeys"))?;
    v_fromDataKeys = v_part_10.clone();
    v_part_11 = member(&v_fromItem, &crate::lit!("index"))?;
    v_fromIndex = v_part_11.clone();
    v_called_12 = method_call(&v_monitor, &crate::lit!("getClientOffset"), &[], false, false, "monitor.getClientOffset")?;
    v_clientOffset = v_called_12.clone();
    if truthy(&not(&V::Bool(truthy(&member(&v_initialHoverClientOffset, &crate::lit!("current"))?)))) {
        v_t_13 = (if truthy(&{ let t = V::Bool(strict_eq(&v_clientOffset, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_clientOffset) } }) { V::Undef } else { member(&v_clientOffset, &crate::lit!("x"))? });
        v_t_14 = (if truthy(&{ let t = V::Bool(strict_eq(&v_clientOffset, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_clientOffset) } }) { V::Undef } else { member(&v_clientOffset, &crate::lit!("y"))? });
        let _ = put(&v_initialHoverClientOffset, &crate::lit!("current"), obj(vec![("x", (if truthy(&V::Bool(truthy(&v_t_13))) { v_t_13.clone() } else { n(0.0_f64) })), ("y", (if truthy(&V::Bool(truthy(&v_t_14))) { v_t_14.clone() } else { n(0.0_f64) }))])).map(|_| V::Null)?;
    }
    v_r_15 = p_checkIsOtherTarget_checkIsOtherTarget(&[], &[obj(vec![("toIndex", v_toIndex.clone()), ("toDataKeys", v_toDataKeys.clone()), ("fromIndex", v_fromIndex.clone()), ("fromDataKeys", v_fromDataKeys.clone())])])?;
    if truthy(&not(&V::Bool(truthy(&v_r_15)))) {
        v_t_16 = (if truthy(&{ let t = V::Bool(strict_eq(&v_clientOffset, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_clientOffset) } }) { V::Undef } else { member(&v_clientOffset, &crate::lit!("x"))? });
        v_t_17 = (if truthy(&{ let t = V::Bool(strict_eq(&v_clientOffset, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_clientOffset) } }) { V::Undef } else { member(&v_clientOffset, &crate::lit!("y"))? });
        let _ = put(&v_initialHoverClientOffset, &crate::lit!("current"), obj(vec![("x", (if truthy(&V::Bool(truthy(&v_t_16))) { v_t_16.clone() } else { n(0.0_f64) })), ("y", (if truthy(&V::Bool(truthy(&v_t_17))) { v_t_17.clone() } else { n(0.0_f64) }))])).map(|_| V::Null)?;
        return Ok(V::Undef);
    } else {
        v_initialClientOffset = member(&v_initialHoverClientOffset, &crate::lit!("current"))?;
        if truthy(&{ let t = V::Bool(strict_eq(&v_targetElement, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_targetElement) } }) {
            v_opt_19 = V::Undef;
        } else {
            v_called_18 = method_call(&v_targetElement, &crate::lit!("getBoundingClientRect"), &[], true, false, "targetElement?.getBoundingClientRect")?;
            v_opt_19 = v_called_18.clone();
        }
        v_boundingClientRect = v_opt_19.clone();
        v_t_20 = (if truthy(&{ let t = V::Bool(strict_eq(&v_initialClientOffset, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_initialClientOffset) } }) { V::Undef } else { member(&v_initialClientOffset, &crate::lit!("x"))? });
        v_t_21 = (if truthy(&{ let t = V::Bool(strict_eq(&v_initialClientOffset, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_initialClientOffset) } }) { V::Undef } else { member(&v_initialClientOffset, &crate::lit!("y"))? });
        v_t_22 = (if truthy(&{ let t = V::Bool(strict_eq(&v_clientOffset, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_clientOffset) } }) { V::Undef } else { member(&v_clientOffset, &crate::lit!("x"))? });
        v_t_23 = (if truthy(&{ let t = V::Bool(strict_eq(&v_clientOffset, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_clientOffset) } }) { V::Undef } else { member(&v_clientOffset, &crate::lit!("y"))? });
        v_t_24 = (if truthy(&{ let t = V::Bool(strict_eq(&v_boundingClientRect, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_boundingClientRect) } }) { V::Undef } else { member(&v_boundingClientRect, &crate::lit!("height"))? });
        v_t_25 = (if truthy(&{ let t = V::Bool(strict_eq(&v_boundingClientRect, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_boundingClientRect) } }) { V::Undef } else { member(&v_boundingClientRect, &crate::lit!("width"))? });
        v_t_26 = (if truthy(&{ let t = V::Bool(strict_eq(&v_boundingClientRect, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_boundingClientRect) } }) { V::Undef } else { member(&v_boundingClientRect, &crate::lit!("x"))? });
        v_t_27 = (if truthy(&{ let t = V::Bool(strict_eq(&v_boundingClientRect, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_boundingClientRect) } }) { V::Undef } else { member(&v_boundingClientRect, &crate::lit!("y"))? });
        v_intentNumbers = obj(vec![("initialClientX", (if truthy(&V::Bool(truthy(&v_t_20))) { v_t_20.clone() } else { n(-1.0_f64) })), ("initialClientY", (if truthy(&V::Bool(truthy(&v_t_21))) { v_t_21.clone() } else { n(-1.0_f64) })), ("clientX", (if truthy(&V::Bool(truthy(&v_t_22))) { v_t_22.clone() } else { n(-1.0_f64) })), ("clientY", (if truthy(&V::Bool(truthy(&v_t_23))) { v_t_23.clone() } else { n(-1.0_f64) })), ("targetHeight", (if truthy(&V::Bool(truthy(&v_t_24))) { v_t_24.clone() } else { n(-1.0_f64) })), ("targetWidth", (if truthy(&V::Bool(truthy(&v_t_25))) { v_t_25.clone() } else { n(-1.0_f64) })), ("targetX", (if truthy(&V::Bool(truthy(&v_t_26))) { v_t_26.clone() } else { n(-1.0_f64) })), ("targetY", (if truthy(&V::Bool(truthy(&v_t_27))) { v_t_27.clone() } else { n(-1.0_f64) }))]);
        v_r_28 = p_calcIntentPos_calcIntentPos(&[], &[v_intentNumbers.clone(), obj(vec![("cols", v_cols.clone()), ("edgeSize", v_edgeSize.clone())])])?;
        v_intent = v_r_28.clone();
        v_r_29 = p_calcIntentDataKeys_calcIntentDataKeys(&[], &[obj(vec![("toIndex", v_toIndex.clone()), ("toDataKeys", v_toDataKeys.clone()), ("fromDataKeys", v_fromDataKeys.clone()), ("fromIndex", v_fromIndex.clone())])])?;
        v_intentKeys = v_r_29.clone();
        v_done = proc_value(p_useOnIntent_useOnIntent_lambda_158_lambda_284_lambda_353, vec![v_initialHoverClientOffset.clone(), v_clientOffset.clone(), v_fromItem.clone(), v_toDataKeys.clone(), v_toIndex.clone()], "done");
        v_called_30 = call_text(&v_cb, &[v_details.clone(), v_intent.clone(), v_intentKeys.clone(), v_done.clone()], "cb")?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnIntent_useOnIntent_lambda_158_lambda_284_lambda_353 (packages/kit-dnd/src/useOnIntent/useOnIntent.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useOnIntent/useOnIntent.ts:82#useOnIntent_useOnIntent_lambda_158_lambda_284_lambda_353
pub fn p_useOnIntent_useOnIntent_lambda_158_lambda_284_lambda_353(bound: &[V], args: &[V]) -> R {
    let mut v_keys = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_ix = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_initialHoverClientOffset = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_clientOffset = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_fromItem = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_toDataKeys = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_toIndex = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 4) };
    let mut v_t_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    v_t_1 = (if truthy(&{ let t = V::Bool(strict_eq(&v_clientOffset, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_clientOffset) } }) { V::Undef } else { member(&v_clientOffset, &crate::lit!("x"))? });
    v_t_2 = (if truthy(&{ let t = V::Bool(strict_eq(&v_clientOffset, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_clientOffset) } }) { V::Undef } else { member(&v_clientOffset, &crate::lit!("y"))? });
    let _ = put(&v_initialHoverClientOffset, &crate::lit!("current"), obj(vec![("x", (if truthy(&V::Bool(truthy(&v_t_1))) { v_t_1.clone() } else { n(0.0_f64) })), ("y", (if truthy(&V::Bool(truthy(&v_t_2))) { v_t_2.clone() } else { n(0.0_f64) }))])).map(|_| V::Null)?;
    let _ = put(&v_fromItem, &crate::lit!("dataKeys"), (if truthy(&is_undefined(&v_keys)) { v_toDataKeys.clone() } else { v_keys.clone() })).map(|_| V::Null)?;
    let _ = put(&v_fromItem, &crate::lit!("index"), (if truthy(&is_undefined(&v_keys)) { v_toIndex.clone() } else { (if truthy(&V::Bool(strict_eq(&type_of(&v_ix), &crate::lit!("number")))) { v_ix.clone() } else { v_toIndex.clone() }) })).map(|_| V::Null)?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "calcIntentPos_calcIntentPos" => Some((p_calcIntentPos_calcIntentPos as ProcFn, &["event", "options"])),
        "calcIntentDataKeys_calcIntentDataKeys" => Some((p_calcIntentDataKeys_calcIntentDataKeys as ProcFn, &["arg_0"])),
        "genId_genId" => Some((p_genId_genId as ProcFn, &["length", "prefix"])),
        "KitDnd_DndIntents_value" => Some((p_KitDnd_DndIntents_value as ProcFn, &[])),
        "KitDndProvider_KitDndProviderContext_value" => Some((p_KitDndProvider_KitDndProviderContext_value as ProcFn, &[])),
        "KitDndProvider_useKitDnd" => Some((p_KitDndProvider_useKitDnd as ProcFn, &[])),
        "KitDndProvider_KitDndProvider" => Some((p_KitDndProvider_KitDndProvider as ProcFn, &["arg_0"])),
        "useDraggable_useDraggable" => Some((p_useDraggable_useDraggable as ProcFn, &["arg_0"])),
        "useOnIntent_useOnIntent" => Some((p_useOnIntent_useOnIntent as ProcFn, &["arg_0"])),
        "addNestKey_addNestKey" => Some((p_addNestKey_addNestKey as ProcFn, &["nestKey", "keys"])),
        "checkIsOtherTarget_checkIsOtherTarget" => Some((p_checkIsOtherTarget_checkIsOtherTarget as ProcFn, &["arg_0"])),
        "moveDraggedValue_moveDraggedValue" => Some((p_moveDraggedValue_moveDraggedValue as ProcFn, &["store", "fromKeys", "fromIndex", "toKeys", "toIndex"])),
        "KitDndProvider_KitDndProvider_lambda_155" => Some((p_KitDndProvider_KitDndProvider_lambda_155 as ProcFn, &["onMove", "scope"])),
        "useDraggable_useDraggable_lambda_156" => Some((p_useDraggable_useDraggable_lambda_156 as ProcFn, &["localScope", "scope", "item", "allowedTypes", "onMove", "refRoot"])),
        "useDraggable_useDraggable_lambda_157" => Some((p_useDraggable_useDraggable_lambda_157 as ProcFn, &["localScope", "scope", "item", "disableDrag"])),
        "useOnIntent_useOnIntent_lambda_158" => Some((p_useOnIntent_useOnIntent_lambda_158 as ProcFn, &["cb", "initialHoverClientOffset", "cols", "edgeSize"])),
        "addNestKey_addNestKey_lambda_159" => Some((p_addNestKey_addNestKey_lambda_159 as ProcFn, &["nk", "sk", "nestKey"])),
        "moveDraggedValue_moveDraggedValue_lambda_160" => Some((p_moveDraggedValue_moveDraggedValue_lambda_160 as ProcFn, &["list", "fromIndex", "fromKeys"])),
        "moveDraggedValue_moveDraggedValue_lambda_161" => Some((p_moveDraggedValue_moveDraggedValue_lambda_161 as ProcFn, &["list", "toIndex", "item", "toKeys"])),
        "useDraggable_useDraggable_lambda_156_lambda_278" => Some((p_useDraggable_useDraggable_lambda_156_lambda_278 as ProcFn, &["monitor"])),
        "useDraggable_useDraggable_lambda_156_lambda_279" => Some((p_useDraggable_useDraggable_lambda_156_lambda_279 as ProcFn, &["fromItem", "monitor", "item", "allowedTypes"])),
        "useDraggable_useDraggable_lambda_156_lambda_280" => Some((p_useDraggable_useDraggable_lambda_156_lambda_280 as ProcFn, &["fromItem", "monitor", "onMove", "refRoot", "item"])),
        "useDraggable_useDraggable_lambda_157_lambda_281" => Some((p_useDraggable_useDraggable_lambda_157_lambda_281 as ProcFn, &["monitor"])),
        "useDraggable_useDraggable_lambda_157_lambda_282" => Some((p_useDraggable_useDraggable_lambda_157_lambda_282 as ProcFn, &["disableDrag"])),
        "useDraggable_useDraggable_lambda_157_lambda_283" => Some((p_useDraggable_useDraggable_lambda_157_lambda_283 as ProcFn, &["monitor", "item"])),
        "useOnIntent_useOnIntent_lambda_158_lambda_284" => Some((p_useOnIntent_useOnIntent_lambda_158_lambda_284 as ProcFn, &["details", "initialHoverClientOffset", "cols", "edgeSize", "cb"])),
        "useOnIntent_useOnIntent_lambda_158_lambda_284_lambda_353" => Some((p_useOnIntent_useOnIntent_lambda_158_lambda_284_lambda_353 as ProcFn, &["keys", "ix", "initialHoverClientOffset", "clientOffset", "fromItem", "toDataKeys", "toIndex"])),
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
