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
    let mut v_clientY: V = V::Undef;
    let mut v_clientX: V = V::Undef;
    let mut v_initialClientX: V = V::Undef;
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
    let mut v_port_17: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_value_21: V = V::Undef;
    let mut v_value_22: V = V::Undef;
    let mut v_value_23: V = V::Undef;
    let mut v_value_24: V = V::Undef;
    if matches!(v_options, V::Undef) {
        v_options = obj(vec![]);
    }
    v_check_1 = destructure(v_event, &crate::lit!("clientY"), &crate::lit!("event"))?;
    v_clientY = (member(v_event, &crate::lit!("clientY"))?);
    v_clientX = (member(v_event, &crate::lit!("clientX"))?);
    v_initialClientX = (member(v_event, &crate::lit!("initialClientX"))?);
    v_initialClientY = (member(v_event, &crate::lit!("initialClientY"))?);
    v_part_6 = member(v_event, &crate::lit!("targetWidth"))?;
    if matches!(v_part_6, V::Undef) {
        v_part_6 = n(0.0_f64);
    }
    v_targetWidth = v_part_6.clone();
    v_part_7 = member(v_event, &crate::lit!("targetHeight"))?;
    if matches!(v_part_7, V::Undef) {
        v_part_7 = n(0.0_f64);
    }
    v_targetHeight = v_part_7.clone();
    v_part_8 = member(v_event, &crate::lit!("targetX"))?;
    if matches!(v_part_8, V::Undef) {
        v_part_8 = n(0.0_f64);
    }
    v_targetX = v_part_8.clone();
    v_part_9 = member(v_event, &crate::lit!("targetY"))?;
    if matches!(v_part_9, V::Undef) {
        v_part_9 = n(0.0_f64);
    }
    v_targetY = v_part_9.clone();
    v_check_10 = destructure(&v_options, &crate::lit!("cols"), &crate::lit!("options"))?;
    v_part_11 = member_lit(&v_options, "cols")?;
    if matches!(v_part_11, V::Undef) {
        v_part_11 = n(12.0_f64);
    }
    v_cols = v_part_11.clone();
    v_part_12 = member_lit(&v_options, "edgeSize")?;
    if matches!(v_part_12, V::Undef) {
        v_part_12 = n(8.0_f64);
    }
    v_edgeSize = v_part_12.clone();
    v_value_13 = p_KitDnd_DndIntents_value(&[], &[])?;
    v_value_14 = p_KitDnd_DndIntents_value(&[], &[])?;
    v_intent = obj_lit(vec![("x", member_lit(&v_value_13, "same")?), ("y", member_lit(&v_value_14, "same")?), ("colX", n(0.0_f64)), ("colY", n(0.0_f64)), ("edgeY", V::Undef), ("edgeX", V::Undef), ("posQuarter", V::Undef)]);
    v_offsetX = (match (&v_clientX, &v_targetX,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) - (*scalar_1))), _ => arith("sub", &v_clientX, &v_targetX)? });
    v_offsetY = (match (&v_clientY, &v_targetY,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) - (*scalar_1))), _ => arith("sub", &v_clientY, &v_targetY)? });
    v_port_17 = adapters::port("js.Math.ceil", &[(adapters::port("js.Number", &[(method_call(&(match (&v_offsetX, &v_targetWidth, &v_cols,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => V::Num(((*scalar_0) / ((*scalar_1) / (*scalar_2)))), _ => arith("div", &v_offsetX, &arith("div", &v_targetWidth, &v_cols)?)? }), &crate::lit!("toFixed"), &[n(0.0_f64)], false, false, "")?)], "Number")?)], "Math.ceil")?;
    let _ = put(&v_intent, &crate::lit!("colX"), v_port_17.clone()).map(|_| V::Null)?;
    v_port_20 = adapters::port("js.Math.ceil", &[(adapters::port("js.Number", &[(method_call(&(match (&v_offsetY, &v_targetHeight, &v_cols,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => V::Num(((*scalar_0) / ((*scalar_1) / (*scalar_2)))), _ => arith("div", &v_offsetY, &arith("div", &v_targetHeight, &v_cols)?)? }), &crate::lit!("toFixed"), &[n(0.0_f64)], false, false, "")?)], "Number")?)], "Math.ceil")?;
    let _ = put(&v_intent, &crate::lit!("colY"), v_port_20.clone()).map(|_| V::Null)?;
    if (truthy(&compare("gt", &member_lit(&v_intent, "colX")?, &n(6.0_f64))?) && truthy(&compare("le", &member_lit(&v_intent, "colY")?, &n(6.0_f64))?)) {
        let _ = put(&v_intent, &crate::lit!("posQuarter"), crate::lit!("top-right")).map(|_| V::Null)?;
    } else if (truthy(&compare("le", &member_lit(&v_intent, "colX")?, &n(6.0_f64))?) && truthy(&compare("le", &member_lit(&v_intent, "colY")?, &n(6.0_f64))?)) {
        let _ = put(&v_intent, &crate::lit!("posQuarter"), crate::lit!("top-left")).map(|_| V::Null)?;
    } else if (truthy(&compare("le", &member_lit(&v_intent, "colX")?, &n(6.0_f64))?) && truthy(&compare("gt", &member_lit(&v_intent, "colY")?, &n(6.0_f64))?)) {
        let _ = put(&v_intent, &crate::lit!("posQuarter"), crate::lit!("bottom-left")).map(|_| V::Null)?;
    } else if (truthy(&compare("gt", &member_lit(&v_intent, "colX")?, &n(6.0_f64))?) && truthy(&compare("gt", &member_lit(&v_intent, "colY")?, &n(6.0_f64))?)) {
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
        let _ = put(&v_intent, &crate::lit!("x"), member_lit(&v_value_21, "right")?).map(|_| V::Null)?;
    } else if (match (&v_clientX, &v_initialClientX,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &v_clientX, &v_initialClientX)?) }) {
        v_value_22 = p_KitDnd_DndIntents_value(&[], &[])?;
        let _ = put(&v_intent, &crate::lit!("x"), member_lit(&v_value_22, "left")?).map(|_| V::Null)?;
    }
    if (match (&v_clientY, &v_initialClientY,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) > (*scalar_1)), _ => truthy(&compare("gt", &v_clientY, &v_initialClientY)?) }) {
        v_value_23 = p_KitDnd_DndIntents_value(&[], &[])?;
        let _ = put(&v_intent, &crate::lit!("y"), member_lit(&v_value_23, "down")?).map(|_| V::Null)?;
    } else if (match (&v_clientY, &v_initialClientY,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &v_clientY, &v_initialClientY)?) }) {
        v_value_24 = p_KitDnd_DndIntents_value(&[], &[])?;
        let _ = put(&v_intent, &crate::lit!("y"), member_lit(&v_value_24, "up")?).map(|_| V::Null)?;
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
    let mut v_toIndex: V = V::Undef;
    let mut v_toDataKeys: V = V::Undef;
    let mut v_fromIndex: V = V::Undef;
    let mut v_fromDataKeys: V = V::Undef;
    let mut v_toRelativeLeadingKeys: V = V::Undef;
    let mut v_toIndexRelativeFirst: V = V::Undef;
    let mut v_willBeParent: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_wasBeforeRelative: V = V::Undef;
    let mut v_value_13: V = V::Undef;
    let mut v_t_15: V = V::Undef;
    let mut v_willBeDirectRoot: V = V::Undef;
    let mut v_value_20: V = V::Undef;
    let mut v_value_23: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("toIndex"), &V::Null)?;
    v_toIndex = (member(v_arg_0, &crate::lit!("toIndex"))?);
    v_toDataKeys = (member(v_arg_0, &crate::lit!("toDataKeys"))?);
    v_fromIndex = (member(v_arg_0, &crate::lit!("fromIndex"))?);
    v_fromDataKeys = (member(v_arg_0, &crate::lit!("fromDataKeys"))?);
    if truthy(&compare("lt", &member_lit(&v_fromDataKeys, "size")?, &member_lit(&v_toDataKeys, "size")?)?) {
        v_toRelativeLeadingKeys = (method_call(&v_toDataKeys, &crate::lit!("slice"), &[n(0.0_f64), add(&member_lit(&v_fromDataKeys, "size")?, &n(1.0_f64))?], false, false, "toDataKeys.slice")?);
        v_toIndexRelativeFirst = (method_call(&v_toRelativeLeadingKeys, &crate::lit!("last"), &[], false, false, "toRelativeLeadingKeys.last")?);
        v_willBeParent = (method_call(&v_toRelativeLeadingKeys, &crate::lit!("equals"), &[(method_call(&v_fromDataKeys, &crate::lit!("push"), &[v_fromIndex.clone()], false, false, "fromDataKeys.push")?)], false, false, "toRelativeLeadingKeys.equals")?);
        v_t_12 = V::Bool(type_is(&v_toIndexRelativeFirst, "number"));
        if truthy(&v_t_12) {
            v_t_12 = (method_call(&(method_call(&v_toRelativeLeadingKeys, &crate::lit!("splice"), &[n(-1.0_f64), n(1.0_f64)], false, false, "toRelativeLeadingKeys.splice")?), &crate::lit!("equals"), &[v_fromDataKeys.clone()], false, false, "")?);
        }
        v_wasBeforeRelative = (if (truthy(&v_t_12)) { (match (&v_fromIndex, &v_toIndexRelativeFirst,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &v_fromIndex, &v_toIndexRelativeFirst)? }) } else { v_t_12.clone() });
        v_value_13 = p_KitDnd_DndIntents_value(&[], &[])?;
        return Ok(obj_lit(vec![("wasBeforeRelative", v_wasBeforeRelative.clone()), ("willBeParent", v_willBeParent.clone()), ("level", member_lit(&v_value_13, "down")?)]));
    } else if truthy(&compare("gt", &member_lit(&v_fromDataKeys, "size")?, &member_lit(&v_toDataKeys, "size")?)?) {
        v_t_15 = member_lit(&v_toDataKeys, "size")?;
        v_willBeParent = (method_call(&(method_call(&v_fromDataKeys, &crate::lit!("slice"), &[n(0.0_f64), add(&(if (truthy(&v_t_15)) { v_t_15.clone() } else { n(0.0_f64) }), &n(1.0_f64))?], false, false, "fromDataKeys.slice")?), &crate::lit!("equals"), &[(method_call(&v_toDataKeys, &crate::lit!("push"), &[v_toIndex.clone()], false, false, "toDataKeys.push")?)], false, false, "")?);
        v_willBeDirectRoot = (method_call(&v_fromDataKeys, &crate::lit!("equals"), &[(method_call(&v_toDataKeys, &crate::lit!("push"), &[v_toIndex.clone()], false, false, "toDataKeys.push")?)], false, false, "fromDataKeys.equals")?);
        v_value_20 = p_KitDnd_DndIntents_value(&[], &[])?;
        return Ok(obj_lit(vec![("isParent", (if (truthy(&v_willBeParent)) { V::Bool(strict_eq(&arith("sub", &member_lit(&v_fromDataKeys, "size")?, &member_lit(&v_toDataKeys, "size")?)?, &n(1.0_f64))) } else { v_willBeParent.clone() })), ("willBeParent", v_willBeParent.clone()), ("willBeDirectRoot", v_willBeDirectRoot.clone()), ("level", member_lit(&v_value_20, "up")?)]));
    } else {
        if !(truthy(&((method_call(&v_fromDataKeys, &crate::lit!("equals"), &[v_toDataKeys.clone()], false, false, "fromDataKeys.equals")?)))) {
            return Ok(obj_lit(vec![("level", member_lit(&(p_KitDnd_DndIntents_value(&[], &[])?), "switch")?)]));
        } else if (match (&v_fromIndex, &v_toIndex,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) == (*scalar_1)), _ => (strict_eq(&v_fromIndex, &v_toIndex)) }) {
            return Ok(V::Undef);
        } else {
            v_wasBeforeRelative = (match (&v_fromIndex, &v_toIndex,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &v_fromIndex, &v_toIndex)? });
            v_value_23 = p_KitDnd_DndIntents_value(&[], &[])?;
            if (truthy(&v_wasBeforeRelative)) {
                v_t_26 = member_lit(&(p_KitDnd_DndIntents_value(&[], &[])?), "down")?;
            } else {
                v_t_26 = member_lit(&(p_KitDnd_DndIntents_value(&[], &[])?), "up")?;
            }
            return Ok(obj_lit(vec![("wasBeforeRelative", v_wasBeforeRelative.clone()), ("level", member_lit(&v_value_23, "same")?), ("container", v_t_26.clone())]));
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
    if matches!(v_length, V::Undef) {
        v_length = n(9.0_f64);
    }
    if matches!(v_prefix, V::Undef) {
        v_prefix = crate::lit!("_");
    }
    return Ok(add(&(v_prefix.clone()), &(method_call(&(method_call(&(adapters::port("js.Math.random", &[], "Math.random")?), &crate::lit!("toString"), &[n(36.0_f64)], false, false, "")?), &crate::lit!("slice"), &[n(2.0_f64), v_length.clone()], false, false, "")?))?);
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
        let _ = put(&v_app, &crate::lit!("KitDnd_DndIntents_value"), obj_lit(vec![("switch", crate::lit!("switch")), ("same", crate::lit!("same")), ("up", crate::lit!("up")), ("down", crate::lit!("down")), ("left", crate::lit!("left")), ("right", crate::lit!("right"))])).map(|_| V::Null)?;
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
    return Ok((adapters::port("react.useContext", &[(p_KitDndProvider_KitDndProviderContext_value(&[], &[])?)], "React.useContext")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// KitDndProvider (packages/kit-dnd/src/KitDndProvider/KitDndProvider.tsx)
/// @origin @ui-schema/kit-dnd@0.0.0/KitDndProvider/KitDndProvider.tsx:16#KitDndProvider
pub fn p_KitDndProvider_KitDndProvider(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_onMove: V = V::Undef;
    let mut v_scope: V = V::Undef;
    let mut v_ctx: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_children = (member(v_arg_0, &crate::lit!("children"))?);
    v_onMove = (member(v_arg_0, &crate::lit!("onMove"))?);
    v_scope = (member(v_arg_0, &crate::lit!("scope"))?);
    v_ctx = (adapters::port("react.useMemo", &[proc_value(p_KitDndProvider_KitDndProvider_lambda_155, vec![v_onMove.clone(), v_scope.clone()], ""), arr(vec![v_onMove.clone(), v_scope.clone()])], "React.useMemo")?);
    return Ok((adapters::element(member_lit(&(p_KitDndProvider_KitDndProviderContext_value(&[], &[])?), "Provider")?, &[("value", v_ctx.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDraggable (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:25#useDraggable
pub fn p_useDraggable_useDraggable(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_item: V = V::Undef;
    let mut v_allowedTypes: V = V::Undef;
    let mut v_localScope: V = V::Undef;
    let mut v_refRoot: V = V::Undef;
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
    let mut v_onMove: V = V::Undef;
    let mut v_scope: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_done_20: V = V::Undef;
    let mut v_part_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_check_23: V = V::Undef;
    let mut v_isOver: V = V::Undef;
    let mut v_canDrop: V = V::Undef;
    let mut v_part_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_drop: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_done_31: V = V::Undef;
    let mut v_part_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_check_34: V = V::Undef;
    let mut v_canDrag: V = V::Undef;
    let mut v_isDragging: V = V::Undef;
    let mut v_part_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_drag: V = V::Undef;
    let mut v_part_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_preview: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("item"), &V::Null)?;
    v_item = (member(v_arg_0, &crate::lit!("item"))?);
    v_allowedTypes = (member(v_arg_0, &crate::lit!("allowedTypes"))?);
    v_localScope = (member(v_arg_0, &crate::lit!("scope"))?);
    v_refRoot = (member(v_arg_0, &crate::lit!("refRoot"))?);
    v_port_7 = adapters::loop_port("iterator", &[(or_not_iterable(adapters::port("react.useState", &[V::Bool(false)], "React.useState"))?)], "")?;
    v_done_8 = V::Bool(false);
    v_part_9 = V::Undef;
    if truthy(&not(&v_done_8)) {
        v_port_10 = adapters::loop_port("next", &[v_port_7.clone()], "")?;
        if truthy(&member_lit(&v_port_10, "done")?) {
            v_done_8 = V::Bool(true);
        } else {
            v_part_9 = member_lit(&v_port_10, "value")?;
        }
    }
    v_disableDrag = v_part_9.clone();
    v_part_11 = V::Undef;
    if truthy(&not(&v_done_8)) {
        v_port_12 = adapters::loop_port("next", &[v_port_7.clone()], "")?;
        if truthy(&member_lit(&v_port_12, "done")?) {
            v_done_8 = V::Bool(true);
        } else {
            v_part_11 = member_lit(&v_port_12, "value")?;
        }
    }
    v_setDisableDrag = v_part_11.clone();
    if truthy(&not(&v_done_8)) {
        v_port_13 = adapters::port("js.iteratorClose", &[v_port_7.clone()], "")?;
    }
    v_r_14 = p_KitDndProvider_useKitDnd(&[], &[])?;
    v_check_15 = destructure(&v_r_14, &crate::lit!("onMove"), &V::Null)?;
    v_onMove = (member_lit(&v_r_14, "onMove")?);
    v_scope = (member_lit(&v_r_14, "scope")?);
    v_port_19 = adapters::loop_port("iterator", &[(or_not_iterable(adapters::port("react-dnd.useDrop", &[proc_value(p_useDraggable_useDraggable_lambda_156, vec![v_localScope.clone(), v_scope.clone(), v_item.clone(), v_allowedTypes.clone(), v_onMove.clone(), v_refRoot.clone()], ""), arr(vec![v_item.clone(), v_localScope.clone(), v_scope.clone(), v_allowedTypes.clone(), v_refRoot.clone()])], "useDrop"))?)], "")?;
    v_done_20 = V::Bool(false);
    v_part_21 = V::Undef;
    if truthy(&not(&v_done_20)) {
        v_port_22 = adapters::loop_port("next", &[v_port_19.clone()], "")?;
        if truthy(&member_lit(&v_port_22, "done")?) {
            v_done_20 = V::Bool(true);
        } else {
            v_part_21 = member_lit(&v_port_22, "value")?;
        }
    }
    v_check_23 = destructure(&v_part_21, &crate::lit!("isOver"), &V::Null)?;
    v_isOver = (member_lit(&v_part_21, "isOver")?);
    v_canDrop = (member_lit(&v_part_21, "canDrop")?);
    v_part_26 = V::Undef;
    if truthy(&not(&v_done_20)) {
        v_port_27 = adapters::loop_port("next", &[v_port_19.clone()], "")?;
        if truthy(&member_lit(&v_port_27, "done")?) {
            v_done_20 = V::Bool(true);
        } else {
            v_part_26 = member_lit(&v_port_27, "value")?;
        }
    }
    v_drop = v_part_26.clone();
    if truthy(&not(&v_done_20)) {
        v_port_28 = adapters::port("js.iteratorClose", &[v_port_19.clone()], "")?;
    }
    v_port_30 = adapters::loop_port("iterator", &[(or_not_iterable(adapters::port("react-dnd.useDrag", &[proc_value(p_useDraggable_useDraggable_lambda_157, vec![v_localScope.clone(), v_scope.clone(), v_item.clone(), v_disableDrag.clone()], ""), arr(vec![v_item.clone(), v_localScope.clone(), v_scope.clone(), v_disableDrag.clone()])], "useDrag"))?)], "")?;
    v_done_31 = V::Bool(false);
    v_part_32 = V::Undef;
    if truthy(&not(&v_done_31)) {
        v_port_33 = adapters::loop_port("next", &[v_port_30.clone()], "")?;
        if truthy(&member_lit(&v_port_33, "done")?) {
            v_done_31 = V::Bool(true);
        } else {
            v_part_32 = member_lit(&v_port_33, "value")?;
        }
    }
    v_check_34 = destructure(&v_part_32, &crate::lit!("canDrag"), &V::Null)?;
    v_canDrag = (member_lit(&v_part_32, "canDrag")?);
    v_isDragging = (member_lit(&v_part_32, "isDragging")?);
    v_part_37 = V::Undef;
    if truthy(&not(&v_done_31)) {
        v_port_38 = adapters::loop_port("next", &[v_port_30.clone()], "")?;
        if truthy(&member_lit(&v_port_38, "done")?) {
            v_done_31 = V::Bool(true);
        } else {
            v_part_37 = member_lit(&v_port_38, "value")?;
        }
    }
    v_drag = v_part_37.clone();
    v_part_39 = V::Undef;
    if truthy(&not(&v_done_31)) {
        v_port_40 = adapters::loop_port("next", &[v_port_30.clone()], "")?;
        if truthy(&member_lit(&v_port_40, "done")?) {
            v_done_31 = V::Bool(true);
        } else {
            v_part_39 = member_lit(&v_port_40, "value")?;
        }
    }
    v_preview = v_part_39.clone();
    if truthy(&not(&v_done_31)) {
        v_port_41 = adapters::port("js.iteratorClose", &[v_port_30.clone()], "")?;
    }
    return Ok(obj_lit(vec![("isOver", v_isOver.clone()), ("canDrop", v_canDrop.clone()), ("drop", v_drop.clone()), ("isDragging", v_isDragging.clone()), ("drag", v_drag.clone()), ("preview", v_preview.clone()), ("setDisableDrag", v_setDisableDrag.clone()), ("canDrag", (if (truthy(&v_canDrag)) { not(&V::Bool(truthy(&v_disableDrag))) } else { v_canDrag.clone() }))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnIntent (packages/kit-dnd/src/useOnIntent/useOnIntent.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useOnIntent/useOnIntent.ts:21#useOnIntent
pub fn p_useOnIntent_useOnIntent(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_cols: V = V::Undef;
    let mut v_edgeSize: V = V::Undef;
    if matches!(v_arg_0, V::Undef) {
        v_arg_0 = obj(vec![]);
    }
    v_check_1 = destructure(&v_arg_0, &crate::lit!("cols"), &V::Null)?;
    v_cols = (member_lit(&v_arg_0, "cols")?);
    v_edgeSize = (member_lit(&v_arg_0, "edgeSize")?);
    return Ok(obj_lit(vec![("onIntent", ((adapters::port("react.useCallback", &[proc_value(p_useOnIntent_useOnIntent_lambda_158, vec![((adapters::port("react.useRef", &[V::Undef], "React.useRef")?)), v_cols.clone(), v_edgeSize.clone()], ""), arr(vec![v_cols.clone(), v_edgeSize.clone()])], "React.useCallback")?)))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// addNestKey (packages/kit-dnd/src/Utils/addNestKey/addNestKey.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/Utils/addNestKey/addNestKey.ts:3#addNestKey
pub fn p_addNestKey_addNestKey(bound: &[V], args: &[V]) -> R {
    let v_nestKey = args.get(0).unwrap_or(&V::Undef);
    let v_keys = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    if (truthy(v_nestKey)) {
        v_port_1 = adapters::port("immutable.List", &[arr(vec![])], "List")?;
        v_t_3 = (adapters::lib_method("immutable.reduce", &[(*v_keys).clone(), proc_value(p_addNestKey_addNestKey_lambda_159, vec![(*v_nestKey).clone()], ""), v_port_1.clone()], "keys.reduce")?);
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
    let mut v_toIndex: V = V::Undef;
    let mut v_toDataKeys: V = V::Undef;
    let mut v_fromIndex: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("toIndex"), &V::Null)?;
    v_toIndex = (member(v_arg_0, &crate::lit!("toIndex"))?);
    v_toDataKeys = (member(v_arg_0, &crate::lit!("toDataKeys"))?);
    v_fromIndex = (member(v_arg_0, &crate::lit!("fromIndex"))?);
    return Ok({ let t = not(&V::Bool(truthy(&((method_call(&((member(v_arg_0, &crate::lit!("fromDataKeys"))?)), &crate::lit!("equals"), &[v_toDataKeys.clone()], false, false, "fromDataKeys.equals")?))))); if truthy(&t) { t } else { (match (&v_toIndex, &v_fromIndex,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) != (*scalar_1))), _ => V::Bool(!strict_eq(&v_toIndex, &v_fromIndex)) }) } });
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
    let mut v_item: V = V::Undef;
    v_port_1 = adapters::lib_method("immutable.push", &[(*v_fromKeys).clone(), (*v_fromIndex).clone()], "fromKeys.push")?;
    v_item = (adapters::lib_method("immutable.getIn", &[v_store.clone(), v_port_1.clone()], "store.getIn")?);
    v_store = (adapters::lib_method("immutable.updateIn", &[(adapters::lib_method("immutable.updateIn", &[v_store.clone(), (*v_fromKeys).clone(), proc_value(p_moveDraggedValue_moveDraggedValue_lambda_160, vec![(*v_fromIndex).clone(), (*v_fromKeys).clone()], "")], "")?), (*v_toKeys).clone(), proc_value(p_moveDraggedValue_moveDraggedValue_lambda_161, vec![(*v_toIndex).clone(), v_item.clone(), (*v_toKeys).clone()], "")], "")?);
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// KitDndProvider_KitDndProvider_lambda_155 (packages/kit-dnd/src/KitDndProvider/KitDndProvider.tsx)
/// @origin @ui-schema/kit-dnd@0.0.0/KitDndProvider/KitDndProvider.tsx:23#KitDndProvider_KitDndProvider_lambda_155
pub fn p_KitDndProvider_KitDndProvider_lambda_155(bound: &[V], args: &[V]) -> R {
    let mut v_onMove = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_scope = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    return Ok(obj_lit(vec![("onMove", v_onMove.clone()), ("scope", v_scope.clone())]));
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
    return Ok(obj_lit(vec![("accept", (if (truthy(&v_localScope)) { v_localScope.clone() } else { (if (truthy(&v_scope)) { add(&crate::lit!("_"), &v_scope)? } else { crate::lit!("_") }) })), ("options", obj(vec![])), ("collect", proc_value(p_useDraggable_useDraggable_lambda_156_lambda_278, vec![], "collect")), ("canDrop", proc_value(p_useDraggable_useDraggable_lambda_156_lambda_279, vec![v_item.clone(), v_allowedTypes.clone()], "canDrop")), ("hover", v_method_1.clone())]));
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
    return Ok(obj_lit(vec![("type", (if (truthy(&v_localScope)) { v_localScope.clone() } else { (if (truthy(&v_scope)) { add(&crate::lit!("_"), &v_scope)? } else { crate::lit!("_") }) })), ("item", merge_list(&[v_item.clone()])?), ("collect", proc_value(p_useDraggable_useDraggable_lambda_157_lambda_281, vec![], "collect")), ("canDrag", proc_value(p_useDraggable_useDraggable_lambda_157_lambda_282, vec![v_disableDrag.clone()], "canDrag")), ("isDragging", proc_value(p_useDraggable_useDraggable_lambda_157_lambda_283, vec![v_item.clone()], "isDragging"))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnIntent_useOnIntent_lambda_158 (packages/kit-dnd/src/useOnIntent/useOnIntent.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useOnIntent/useOnIntent.ts:29#useOnIntent_useOnIntent_lambda_158
pub fn p_useOnIntent_useOnIntent_lambda_158(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_cb: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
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
    let ao_undef = V::Undef;
    let v_nk: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_sk: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_nestKey = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.List", &[arr(vec![v_nestKey.clone()])], "List")?;
    return Ok((adapters::lib_method("immutable.concat", &[v_nk.clone(), v_sk.clone(), v_port_1.clone()], "nk.concat")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// moveDraggedValue_moveDraggedValue_lambda_160 (packages/kit-dnd/src/Utils/moveDraggedValue/moveDraggedValue.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/Utils/moveDraggedValue/moveDraggedValue.ts:26#moveDraggedValue_moveDraggedValue_lambda_160
pub fn p_moveDraggedValue_moveDraggedValue_lambda_160(bound: &[V], args: &[V]) -> R {
    let mut v_list = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_fromIndex = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_fromKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    if matches!(v_list, V::Undef) {
        v_list = (adapters::port("immutable.List", &[], "List")?);
    }
    if truthy(&has_property(&v_list, &crate::lit!("splice"))?) {
        return Ok((adapters::lib_method("immutable.splice", &[v_list.clone(), v_fromIndex.clone(), n(1.0_f64)], "list.splice")?));
    } else {
        return Err((adapters::port("js.new.Error", &[add(&crate::lit!("try to move item from list, which is not of type list "), &string_join(&(adapters::lib_method("immutable.toJS", &[(adapters::lib_method("immutable.push", &[v_fromKeys.clone(), v_fromIndex.clone()], "fromKeys.push")?)], "")?), &crate::lit!("."))?)?], "")?));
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
    if matches!(v_list, V::Undef) {
        v_list = (adapters::port("immutable.List", &[], "List")?);
    }
    if truthy(&has_property(&v_list, &crate::lit!("splice"))?) {
        return Ok((adapters::lib_method("immutable.splice", &[v_list.clone(), v_toIndex.clone(), n(0.0_f64), v_item.clone()], "list.splice")?));
    } else {
        return Err((adapters::port("js.new.Error", &[add(&crate::lit!("try to move item to list, which is not of type list "), &string_join(&(adapters::lib_method("immutable.toJS", &[(adapters::lib_method("immutable.push", &[v_toKeys.clone(), v_toIndex.clone()], "toKeys.push")?)], "")?), &crate::lit!("."))?)?], "")?));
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
    v_port_1 = adapters::port("react-dnd.isOver", &[(*v_monitor).clone(), obj_lit(vec![("shallow", V::Bool(true))])], "monitor.isOver")?;
    v_port_2 = adapters::port("react-dnd.canDrop", &[(*v_monitor).clone()], "monitor.canDrop")?;
    v_port_3 = adapters::port("react-dnd.getHandlerId", &[(*v_monitor).clone()], "monitor.getHandlerId")?;
    return Ok(obj_lit(vec![("isOver", v_port_1.clone()), ("canDrop", v_port_2.clone()), ("handlerId", v_port_3.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDraggable_useDraggable_lambda_156_lambda_279 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:59#useDraggable_useDraggable_lambda_156_lambda_279
pub fn p_useDraggable_useDraggable_lambda_156_lambda_279(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_fromItem: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_monitor: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_item = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_allowedTypes = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    if !(truthy(&(adapters::port("react-dnd.isOver", &[v_monitor.clone(), obj_lit(vec![("shallow", V::Bool(true))])], "monitor.isOver")?))) {
        return Ok(V::Bool(false));
    } else {
        v_port_2 = adapters::lib_method("immutable.push", &[member_lit(&v_fromItem, "dataKeys")?, member_lit(&v_fromItem, "index")?], "fromItem.dataKeys.push")?;
        v_port_3 = adapters::lib_method("immutable.push", &[member_lit(&v_item, "dataKeys")?, member_lit(&v_item, "index")?], "item.dataKeys.push")?;
        v_t_7 = { let t = not(&V::Bool(truthy(&(adapters::lib_method("immutable.equals", &[v_port_2.clone(), v_port_3.clone()], "")?)))); if truthy(&t) { V::Bool(!strict_eq(&member_lit(&v_fromItem, "id")?, &member_lit(&v_item, "id")?)) } else { t } };
        if truthy(&v_t_7) {
            v_t_6 = not(&V::Bool(truthy(&v_allowedTypes)));
            if truthy(&not(&v_t_6)) {
                v_t_6 = V::Bool(!strict_eq(&(adapters::lib_method("immutable.indexOf", &[v_allowedTypes.clone(), member_lit(&v_fromItem, "type")?], "allowedTypes.indexOf")?), &n(-1.0_f64)));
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
    let ao_undef = V::Undef;
    let v_fromItem: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_monitor: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_onMove = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_refRoot = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_item = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_called_2: V = V::Undef;
    if (truthy(&(adapters::port("react-dnd.canDrop", &[v_monitor.clone()], "monitor.canDrop")?))) {
        v_called_2 = call_text(&v_onMove, &[obj_lit(vec![("targetElement", member_lit(&v_refRoot, "current")?), ("toItem", v_item.clone()), ("fromItem", v_fromItem.clone()), ("monitor", v_monitor.clone())])], "onMove")?;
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
    return Ok(obj_lit(vec![("isDragging", v_port_1.clone()), ("canDrag", v_port_2.clone())]));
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
    let ao_undef = V::Undef;
    let v_monitor: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_item = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_check_1: V = V::Undef;
    let mut v_index: V = V::Undef;
    let mut v_dataKeys: V = V::Undef;
    let mut v_tmpItem: V = V::Undef;
    let mut v_itemDataKeys: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    v_check_1 = destructure(&v_item, &crate::lit!("index"), &crate::lit!("item"))?;
    v_index = (member_lit(&v_item, "index")?);
    v_dataKeys = (member_lit(&v_item, "dataKeys")?);
    v_tmpItem = (adapters::port("react-dnd.getItem", &[v_monitor.clone()], "monitor.getItem")?);
    if !(truthy(&v_tmpItem)) {
        return Ok(V::Bool(false));
    } else {
        v_itemDataKeys = member_lit(&v_tmpItem, "dataKeys")?;
        if !(truthy(&(adapters::port("immutable.List.isList", &[v_itemDataKeys.clone()], "List.isList")?))) {
            v_itemDataKeys = (adapters::port("immutable.List", &[v_itemDataKeys.clone()], "List")?);
        }
        v_port_7 = adapters::lib_method("immutable.push", &[member_lit(&v_tmpItem, "dataKeys")?, member_lit(&v_tmpItem, "index")?], "tmpItem.dataKeys.push")?;
        v_port_8 = adapters::lib_method("immutable.push", &[v_dataKeys.clone(), v_index.clone()], "dataKeys.push")?;
        v_t_14 = (adapters::lib_method("immutable.equals", &[v_port_7.clone(), v_port_8.clone()], "")?);
        if (truthy(&v_t_14)) {
            if !(truthy(&(adapters::port("immutable.List.isList", &[v_dataKeys.clone()], "List.isList")?))) {
                v_t_12 = (adapters::port("immutable.List", &[v_dataKeys.clone()], "List")?);
            } else {
                v_t_12 = v_dataKeys.clone();
            }
            v_t_14 = (adapters::lib_method("immutable.equals", &[v_itemDataKeys.clone(), v_t_12.clone()], "itemDataKeys.equals")?);
        }
        return Ok(v_t_14.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnIntent_useOnIntent_lambda_158_lambda_284 (packages/kit-dnd/src/useOnIntent/useOnIntent.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useOnIntent/useOnIntent.ts:30#useOnIntent_useOnIntent_lambda_158_lambda_284
pub fn p_useOnIntent_useOnIntent_lambda_158_lambda_284(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_details: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_initialHoverClientOffset = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_cols = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_edgeSize = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_cb = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_check_1: V = V::Undef;
    let mut v_fromItem: V = V::Undef;
    let mut v_toItem: V = V::Undef;
    let mut v_monitor: V = V::Undef;
    let mut v_targetElement: V = V::Undef;
    let mut v_check_6: V = V::Undef;
    let mut v_toDataKeys: V = V::Undef;
    let mut v_toIndex: V = V::Undef;
    let mut v_check_9: V = V::Undef;
    let mut v_fromDataKeys: V = V::Undef;
    let mut v_fromIndex: V = V::Undef;
    let mut v_clientOffset: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_initialClientOffset: V = V::Undef;
    let mut v_opt_19: V = V::Undef;
    let mut v_boundingClientRect: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_t_25: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_t_27: V = V::Undef;
    let mut v_intent: V = V::Undef;
    let mut v_intentKeys: V = V::Undef;
    let mut v_done: V = V::Undef;
    let mut v_called_30: V = V::Undef;
    v_check_1 = destructure(&v_details, &crate::lit!("fromItem"), &crate::lit!("details"))?;
    v_fromItem = (member_lit(&v_details, "fromItem")?);
    v_toItem = (member_lit(&v_details, "toItem")?);
    v_monitor = (member_lit(&v_details, "monitor")?);
    v_targetElement = (member_lit(&v_details, "targetElement")?);
    v_check_6 = destructure(&v_toItem, &crate::lit!("dataKeys"), &crate::lit!("toItem"))?;
    v_toDataKeys = (member_lit(&v_toItem, "dataKeys")?);
    v_toIndex = (member_lit(&v_toItem, "index")?);
    v_check_9 = destructure(&v_fromItem, &crate::lit!("dataKeys"), &crate::lit!("fromItem"))?;
    v_fromDataKeys = (member_lit(&v_fromItem, "dataKeys")?);
    v_fromIndex = (member_lit(&v_fromItem, "index")?);
    v_clientOffset = (method_call(&v_monitor, &crate::lit!("getClientOffset"), &[], false, false, "monitor.getClientOffset")?);
    if !(truthy(&member_lit(&v_initialHoverClientOffset, "current")?)) {
        v_t_13 = (if ((strict_eq(&v_clientOffset, &V::Null)) || matches!(v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&v_clientOffset, "x")? });
        v_t_14 = (if ((strict_eq(&v_clientOffset, &V::Null)) || matches!(v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&v_clientOffset, "y")? });
        let _ = put(&v_initialHoverClientOffset, &crate::lit!("current"), obj_lit(vec![("x", (if (truthy(&v_t_13)) { v_t_13.clone() } else { n(0.0_f64) })), ("y", (if (truthy(&v_t_14)) { v_t_14.clone() } else { n(0.0_f64) }))])).map(|_| V::Null)?;
    }
    if !(truthy(&(p_checkIsOtherTarget_checkIsOtherTarget(&[], &[obj_lit(vec![("toIndex", v_toIndex.clone()), ("toDataKeys", v_toDataKeys.clone()), ("fromIndex", v_fromIndex.clone()), ("fromDataKeys", v_fromDataKeys.clone())])])?))) {
        v_t_16 = (if ((strict_eq(&v_clientOffset, &V::Null)) || matches!(v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&v_clientOffset, "x")? });
        v_t_17 = (if ((strict_eq(&v_clientOffset, &V::Null)) || matches!(v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&v_clientOffset, "y")? });
        let _ = put(&v_initialHoverClientOffset, &crate::lit!("current"), obj_lit(vec![("x", (if (truthy(&v_t_16)) { v_t_16.clone() } else { n(0.0_f64) })), ("y", (if (truthy(&v_t_17)) { v_t_17.clone() } else { n(0.0_f64) }))])).map(|_| V::Null)?;
        return Ok(V::Undef);
    } else {
        v_initialClientOffset = member_lit(&v_initialHoverClientOffset, "current")?;
        if ((strict_eq(&v_targetElement, &V::Null)) || matches!(v_targetElement, V::Undef)) {
            v_opt_19 = V::Undef;
        } else {
            v_opt_19 = (method_call(&v_targetElement, &crate::lit!("getBoundingClientRect"), &[], true, false, "targetElement?.getBoundingClientRect")?);
        }
        v_boundingClientRect = v_opt_19.clone();
        v_t_20 = (if ((strict_eq(&v_initialClientOffset, &V::Null)) || matches!(v_initialClientOffset, V::Undef)) { V::Undef } else { member_lit(&v_initialClientOffset, "x")? });
        v_t_21 = (if ((strict_eq(&v_initialClientOffset, &V::Null)) || matches!(v_initialClientOffset, V::Undef)) { V::Undef } else { member_lit(&v_initialClientOffset, "y")? });
        v_t_22 = (if ((strict_eq(&v_clientOffset, &V::Null)) || matches!(v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&v_clientOffset, "x")? });
        v_t_23 = (if ((strict_eq(&v_clientOffset, &V::Null)) || matches!(v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&v_clientOffset, "y")? });
        v_t_24 = (if ((strict_eq(&v_boundingClientRect, &V::Null)) || matches!(v_boundingClientRect, V::Undef)) { V::Undef } else { member_lit(&v_boundingClientRect, "height")? });
        v_t_25 = (if ((strict_eq(&v_boundingClientRect, &V::Null)) || matches!(v_boundingClientRect, V::Undef)) { V::Undef } else { member_lit(&v_boundingClientRect, "width")? });
        v_t_26 = (if ((strict_eq(&v_boundingClientRect, &V::Null)) || matches!(v_boundingClientRect, V::Undef)) { V::Undef } else { member_lit(&v_boundingClientRect, "x")? });
        v_t_27 = (if ((strict_eq(&v_boundingClientRect, &V::Null)) || matches!(v_boundingClientRect, V::Undef)) { V::Undef } else { member_lit(&v_boundingClientRect, "y")? });
        v_intent = (p_calcIntentPos_calcIntentPos(&[], &[(obj_lit(vec![("initialClientX", (if (truthy(&v_t_20)) { v_t_20.clone() } else { n(-1.0_f64) })), ("initialClientY", (if (truthy(&v_t_21)) { v_t_21.clone() } else { n(-1.0_f64) })), ("clientX", (if (truthy(&v_t_22)) { v_t_22.clone() } else { n(-1.0_f64) })), ("clientY", (if (truthy(&v_t_23)) { v_t_23.clone() } else { n(-1.0_f64) })), ("targetHeight", (if (truthy(&v_t_24)) { v_t_24.clone() } else { n(-1.0_f64) })), ("targetWidth", (if (truthy(&v_t_25)) { v_t_25.clone() } else { n(-1.0_f64) })), ("targetX", (if (truthy(&v_t_26)) { v_t_26.clone() } else { n(-1.0_f64) })), ("targetY", (if (truthy(&v_t_27)) { v_t_27.clone() } else { n(-1.0_f64) }))])), obj_lit(vec![("cols", v_cols.clone()), ("edgeSize", v_edgeSize.clone())])])?);
        v_intentKeys = (p_calcIntentDataKeys_calcIntentDataKeys(&[], &[obj_lit(vec![("toIndex", v_toIndex.clone()), ("toDataKeys", v_toDataKeys.clone()), ("fromDataKeys", v_fromDataKeys.clone()), ("fromIndex", v_fromIndex.clone())])])?);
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
    let ao_undef = V::Undef;
    let mut v_keys = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let v_ix: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_initialHoverClientOffset = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_clientOffset = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_fromItem = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_toDataKeys = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_toIndex = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 4) };
    let mut v_t_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    v_t_1 = (if ((strict_eq(&v_clientOffset, &V::Null)) || matches!(v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&v_clientOffset, "x")? });
    v_t_2 = (if ((strict_eq(&v_clientOffset, &V::Null)) || matches!(v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&v_clientOffset, "y")? });
    let _ = put(&v_initialHoverClientOffset, &crate::lit!("current"), obj_lit(vec![("x", (if (truthy(&v_t_1)) { v_t_1.clone() } else { n(0.0_f64) })), ("y", (if (truthy(&v_t_2)) { v_t_2.clone() } else { n(0.0_f64) }))])).map(|_| V::Null)?;
    let _ = put(&v_fromItem, &crate::lit!("dataKeys"), (if matches!(v_keys, V::Undef) { v_toDataKeys.clone() } else { v_keys.clone() })).map(|_| V::Null)?;
    let _ = put(&v_fromItem, &crate::lit!("index"), (if matches!(v_keys, V::Undef) { v_toIndex.clone() } else { (if (type_is(&v_ix, "number")) { v_ix.clone() } else { v_toIndex.clone() }) })).map(|_| V::Null)?;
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
