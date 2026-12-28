// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_ds_material::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_kit_dnd::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;

/// DndBlocksRendererBase (packages/material-dnd/src/DndBlocksRenderer/DndBlocksRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DndBlocksRenderer/DndBlocksRenderer.tsx:27#DndBlocksRendererBase
pub fn p_DndBlocksRenderer_DndBlocksRendererBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_internalValue: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_Item: V = V::Undef;
    let mut v_listSchema: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_check_10: V = V::Undef;
    let mut v_blocks: V = V::Undef;
    let mut v_matched: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_acc_15: V = V::Undef;
    let mut v_i_14: V = V::Undef;
    let mut v_info: V = V::Undef;
    let mut v_j: V = V::Undef;
    let mut v_ret_17: V = V::Undef;
    let mut v_check_18: V = V::Undef;
    let mut v_block: V = V::Undef;
    let mut v_id: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_internalValue = (member(v_arg_0, &crate::lit!("internalValue"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_Item = (member(v_arg_0, &crate::lit!("Item"))?);
    v_listSchema = (member(v_arg_0, &crate::lit!("listSchema"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_r_9 = p_DragDropBlockProvider_useBlocks(&[], &[])?;
    v_check_10 = destructure(&v_r_9, &crate::lit!("blocks"), &V::Null)?;
    v_blocks = (member_lit(&v_r_9, "blocks")?);
    v_matched = (adapters::port("react.useMemo", &[proc_value(p_DndBlocksRenderer_DndBlocksRendererBase_lambda_171, vec![v_value.clone(), v_storeKeys.clone(), v_blocks.clone()], ""), arr(vec![v_blocks.clone(), v_value.clone(), v_storeKeys.clone()])], "React.useMemo")?);
    v_port_13 = adapters::port("framework.fragment", &[], "")?;
    if truthy(&{ let t = { let t = not(&V::Bool(kind_is(&v_matched, "list"))); if truthy(&t) { not(&V::Bool(kind_is(&property(&v_matched, &crate::lit!("map"))?, "function"))) } else { t } }; if truthy(&t) { not(&{ let t = V::Bool(strict_eq(&v_matched, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_matched) } }) } else { t } }) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("matched?.map is not a function")], "matched?.map")?));
    } else {
        v_acc_15 = (if (strict_eq(&v_matched, &V::Null)) { V::Null } else { arr(vec![]) });
        v_i_14 = n(1.0_f64);
        while truthy(&compare("le", &v_i_14, &count(&coalesce(&v_matched, &arr(vec![])))?)?) {
            v_info = at(&v_matched, &v_i_14)?;
            v_j = (match (&v_i_14,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_i_14, &n(1.0_f64))? });
            v_ret_17 = V::Null;
            if (true) {
                if (!(truthy(&v_info)) || !(truthy(&member_lit(&v_info, "block")?))) {
                    v_ret_17 = V::Null;
                } else {
                    v_check_18 = destructure(&v_info, &crate::lit!("block"), &crate::lit!("info"))?;
                    v_block = (member_lit(&v_info, "block")?);
                    v_id = (member_lit(&v_info, "id")?);
                    v_port_21 = adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_j.clone()], "storeKeys.push")?;
                    v_ret_17 = (adapters::element(v_Item.clone(), &[("key", v_id.clone()), ("id", v_id.clone()), ("index", v_j.clone()), ("isLast", compare("ge", &v_j, &arith("sub", &length_of(&v_matched), &n(1.0_f64))?)?), ("isFirst", V::Bool(strict_eq(&v_j, &n(0.0_f64)))), ("storeKeys", v_port_21.clone()), ("listSchema", v_listSchema.clone()), ("block", v_block.clone()), ("onChange", v_onChange.clone()), ("required", v_required.clone())], &[], "")?);
                }
            }
            v_acc_15 = append(&v_acc_15, &[v_ret_17.clone()])?;
            v_i_14 = add(&v_i_14, &n(1.0_f64))?;
        }
        return Ok((adapters::port("framework.element", &[v_port_13.clone(), V::Null, v_acc_15.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndBlocksRenderer (made once)
/// @origin @ui-schema/material-dnd@0.0.0/DndBlocksRenderer/DndBlocksRenderer.tsx:80#DndBlocksRenderer (made once)
pub fn p_DndBlocksRenderer_DndBlocksRenderer_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("DndBlocksRenderer_DndBlocksRenderer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("DndBlocksRenderer_DndBlocksRenderer_value"))?);
    } else {
        v_r_2 = p_extractValue_extractValue(&[], &[(p_memo_memo(&[], &[declared_value(proc_value(p_DndBlocksRenderer_DndBlocksRendererBase, vec![], "DndBlocksRendererBase"), p_DndBlocksRenderer_DndBlocksRendererBase as ProcFn)])?)])?;
        let _ = put(&v_app, &crate::lit!("DndBlocksRenderer_DndBlocksRenderer_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("DndBlocksRenderer_DndBlocksRenderer_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// matchBlock (packages/material-dnd/src/DndBlocksRenderer/matchBlock.ts)
/// @origin @ui-schema/material-dnd@0.0.0/DndBlocksRenderer/matchBlock.ts:4#matchBlock
pub fn p_matchBlock_matchBlock(bound: &[V], args: &[V]) -> R {
    let v_blocks = args.get(0).unwrap_or(&V::Undef);
    let v_val = args.get(1).unwrap_or(&V::Undef);
    let mut v_block: V = V::Undef;
    let mut v_keys_1: V = V::Undef;
    let mut v_i_2: V = V::Undef;
    let mut v_blockId: V = V::Undef;
    let mut v_obj_3: V = V::Undef;
    let mut v_check_4: V = V::Undef;
    let mut v_idKey: V = V::Undef;
    let mut v_typeKey: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    v_block = V::Undef;
    v_keys_1 = keys_in(v_blocks)?;
    v_i_2 = n(1.0_f64);
    while truthy(&compare("le", &v_i_2, &count(&v_keys_1)?)?) {
        v_blockId = at(&v_keys_1, &v_i_2)?;
        v_obj_3 = member(v_blocks, &v_blockId)?;
        v_check_4 = destructure(&v_obj_3, &crate::lit!("idKey"), &crate::lit!("blocks[blockId]"))?;
        v_idKey = (member_lit(&v_obj_3, "idKey")?);
        v_typeKey = (member_lit(&v_obj_3, "typeKey")?);
        v_t_9 = (adapters::lib_method("immutable.has", &[(*v_val).clone(), v_typeKey.clone()], "val.has")?);
        if (truthy(&v_t_9)) {
            v_t_9 = (adapters::lib_method("immutable.has", &[(*v_val).clone(), v_idKey.clone()], "val.has")?);
        }
        v_t_11 = v_t_9.clone();
        if (truthy(&v_t_11)) {
            v_t_11 = V::Bool(strict_eq(&(adapters::lib_method("immutable.get", &[(*v_val).clone(), v_typeKey.clone()], "val.get")?), &v_blockId));
        }
        if (truthy(&v_t_11)) {
            v_block = member(v_blocks, &v_blockId)?;
        } else {
            v_i_2 = add(&v_i_2, &n(1.0_f64))?;
            continue;
        }
        break;
    }
    if !(truthy(&v_block)) {
        return Ok(V::Undef);
    } else {
        v_port_12 = adapters::lib_method("immutable.get", &[(*v_val).clone(), member_lit(&v_block, "idKey")?], "val.get")?;
        return Ok(obj_lit(vec![("block", v_block.clone()), ("id", v_port_12.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndListRendererBase (packages/material-dnd/src/DndListRenderer/DndListRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DndListRenderer/DndListRenderer.tsx:42#DndListRendererBase
pub fn p_DndListRenderer_DndListRendererBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_idKey: V = V::Undef;
    let mut v_scoped: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_internalValue: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_Item: V = V::Undef;
    let mut v_parentSchema: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_itemsSchema: V = V::Undef;
    let mut v_itemType: V = V::Undef;
    let mut v_opt_15: V = V::Undef;
    let mut v_opt_17: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("idKey"), &V::Null)?;
    v_idKey = (member(v_arg_0, &crate::lit!("idKey"))?);
    v_scoped = (member(v_arg_0, &crate::lit!("scoped"))?);
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_internalValue = (member(v_arg_0, &crate::lit!("internalValue"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_Item = (member(v_arg_0, &crate::lit!("Item"))?);
    v_parentSchema = (member(v_arg_0, &crate::lit!("parentSchema"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_itemsSchema = (member(v_arg_0, &crate::lit!("itemsSchema"))?);
    v_itemType = (member(v_arg_0, &crate::lit!("itemType"))?);
    if !(truthy(&(adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?))) {
        return Ok(V::Null);
    } else {
        if ((strict_eq(&v_value, &V::Null)) || matches!(v_value, V::Undef)) {
            v_opt_15 = V::Undef;
        } else {
            v_opt_15 = (adapters::lib_method("immutable.map", &[v_value.clone(), proc_value(p_DndListRenderer_DndListRendererBase_lambda_172, vec![v_storeKeys.clone(), v_value.clone(), v_idKey.clone(), v_Item.clone(), v_scoped.clone(), v_itemType.clone(), v_itemsSchema.clone(), v_parentSchema.clone(), v_onChange.clone(), v_required.clone()], "")], "value?.map")?);
        }
        if ((strict_eq(&v_value, &V::Null)) || matches!(v_value, V::Undef)) {
            v_opt_17 = V::Undef;
        } else {
            v_opt_17 = (adapters::lib_method("immutable.valueSeq", &[v_opt_15.clone()], "")?);
        }
        return Ok((if (truthy(&v_opt_17)) { v_opt_17.clone() } else { V::Null }));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndListRenderer (made once)
/// @origin @ui-schema/material-dnd@0.0.0/DndListRenderer/DndListRenderer.tsx:90#DndListRenderer (made once)
pub fn p_DndListRenderer_DndListRenderer_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("DndListRenderer_DndListRenderer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("DndListRenderer_DndListRenderer_value"))?);
    } else {
        v_r_2 = p_extractValue_extractValue(&[], &[(p_memo_memo(&[], &[declared_value(proc_value(p_DndListRenderer_DndListRendererBase, vec![], "DndListRendererBase"), p_DndListRenderer_DndListRendererBase as ProcFn)])?)])?;
        let _ = put(&v_app, &crate::lit!("DndListRenderer_DndListRenderer_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("DndListRenderer_DndListRenderer_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropBlockContext (made once)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockProvider/DragDropBlockProvider.tsx:26#DragDropBlockContext (made once)
pub fn p_DragDropBlockProvider_DragDropBlockContext_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("DragDropBlockProvider_DragDropBlockContext_value"))?) {
        return Ok(property(&v_app, &crate::lit!("DragDropBlockProvider_DragDropBlockContext_value"))?);
    } else {
        v_port_1 = adapters::port("react.createContext", &[obj(vec![])], "React.createContext")?;
        let _ = put(&v_app, &crate::lit!("DragDropBlockProvider_DragDropBlockContext_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("DragDropBlockProvider_DragDropBlockContext_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useBlocks (packages/material-dnd/src/DragDropBlockProvider/DragDropBlockProvider.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockProvider/DragDropBlockProvider.tsx:28#useBlocks
pub fn p_DragDropBlockProvider_useBlocks(bound: &[V], args: &[V]) -> R {
    return Ok((adapters::port("react.useContext", &[(p_DragDropBlockProvider_DragDropBlockContext_value(&[], &[])?)], "React.useContext")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropBlockProvider (packages/material-dnd/src/DragDropBlockProvider/DragDropBlockProvider.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockProvider/DragDropBlockProvider.tsx:30#DragDropBlockProvider
pub fn p_DragDropBlockProvider_DragDropBlockProvider(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_blocks: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_ctx: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("blocks"), &V::Null)?;
    v_blocks = (member(v_arg_0, &crate::lit!("blocks"))?);
    v_children = (member(v_arg_0, &crate::lit!("children"))?);
    v_ctx = (adapters::port("react.useMemo", &[proc_value(p_DragDropBlockProvider_DragDropBlockProvider_lambda_173, vec![v_blocks.clone()], ""), arr(vec![v_blocks.clone()])], "React.useMemo")?);
    return Ok((adapters::element(member_lit(&(p_DragDropBlockProvider_DragDropBlockContext_value(&[], &[])?), "Provider")?, &[("value", v_ctx.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropBlockSelector (packages/material-dnd/src/DragDropBlockSelector/DragDropBlockSelector.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockSelector/DragDropBlockSelector.tsx:8#DragDropBlockSelector
pub fn p_DragDropBlockSelector_DragDropBlockSelector(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_onSelect: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_check_4: V = V::Undef;
    let mut v_blocks: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_list_8: V = V::Undef;
    let mut v_acc_10: V = V::Undef;
    let mut v_i_9: V = V::Undef;
    let mut v_blockId: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_prop_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_r_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("onSelect"), &V::Null)?;
    v_onSelect = (member(v_arg_0, &crate::lit!("onSelect"))?);
    v_r_3 = p_DragDropBlockProvider_useBlocks(&[], &[])?;
    v_check_4 = destructure(&v_r_3, &crate::lit!("blocks"), &V::Null)?;
    v_blocks = (member_lit(&v_r_3, "blocks")?);
    v_port_6 = adapters::port("framework.fragment", &[], "")?;
    v_port_7 = adapters::port("@mui/material/List.value.MuiList", &[], "")?;
    v_list_8 = keys_of(&v_blocks)?;
    if (!(kind_is(&v_list_8, "list")) && !(kind_is(&property(&v_list_8, &crate::lit!("map"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("Object.keys(blocks).map is not a function")], "")?));
    } else {
        v_acc_10 = arr(vec![]);
        v_i_9 = n(1.0_f64);
        while truthy(&compare("le", &v_i_9, &count(&coalesce(&v_list_8, &arr(vec![])))?)?) {
            v_blockId = at(&v_list_8, &v_i_9)?;
            v_port_12 = adapters::port("@mui/material/ListItemButton.value.ListItemButton", &[], "")?;
            v_prop_13 = proc_value(p_DragDropBlockSelector_DragDropBlockSelector_lambda_174, vec![v_onSelect.clone(), v_blocks.clone(), v_blockId.clone()], "");
            v_port_14 = adapters::port("@mui/material/ListItemText.value.ListItemText", &[], "")?;
            v_r_15 = p_beautify_beautifyKey(&[], &[v_blockId.clone(), V::Undef])?;
            v_port_16 = adapters::element(v_port_14.clone(), &[("primary", v_r_15.clone())], &[], "")?;
            v_acc_10 = append(&v_acc_10, &[(adapters::element(v_port_12.clone(), &[("key", v_blockId.clone()), ("dense", V::Bool(true)), ("onClick", v_prop_13.clone())], &[v_port_16.clone()], "")?)])?;
            v_i_9 = add(&v_i_9, &n(1.0_f64))?;
        }
        v_port_18 = adapters::port("framework.element", &[v_port_7.clone(), V::Null, v_acc_10.clone()], "")?;
        return Ok((adapters::port("framework.element", &[v_port_6.clone(), V::Null, v_port_18.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// handleMouseMoveInDraggable (packages/material-dnd/src/handleMouseMoveInDraggable/handleMouseMoveInDraggable.ts)
/// @origin @ui-schema/material-dnd@0.0.0/handleMouseMoveInDraggable/handleMouseMoveInDraggable.ts:3#handleMouseMoveInDraggable
pub fn p_handleMouseMoveInDraggable_handleMouseMoveInDraggable(bound: &[V], args: &[V]) -> R {
    let v_noDragOnNodes = args.get(0).unwrap_or(&V::Undef);
    let v_canDrag = args.get(1).unwrap_or(&V::Undef);
    let v_setDisableDrag = args.get(2).unwrap_or(&V::Undef);
    return Ok(proc_value(p_handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_175, vec![(*v_noDragOnNodes).clone(), (*v_canDrag).clone(), (*v_setDisableDrag).clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// injectBlock (packages/material-dnd/src/injectBlock/injectBlock.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/injectBlock/injectBlock.tsx:13#injectBlock
pub fn p_injectBlock_injectBlock(bound: &[V], args: &[V]) -> R {
    let v_Component = args.get(0).unwrap_or(&V::Undef);
    let mut v_InjectBlock: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    v_InjectBlock = proc_value(p_injectBlock_injectBlock_lambda_176, vec![(*v_Component).clone()], "InjectBlock");
    v_r_1 = p_getDisplayName_getDisplayName(&[], &[(*v_Component).clone()])?;
    let _ = put(&v_InjectBlock, &crate::lit!("displayName"), add(&add(&crate::lit!("InjectBlock("), &string_of(&v_r_1)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_InjectBlock.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnDirectedMove (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:8#useOnDirectedMove
pub fn p_useOnDirectedMove_useOnDirectedMove(bound: &[V], args: &[V]) -> R {
    let v_onIntent = args.get(0).unwrap_or(&V::Undef);
    let v_onChange = args.get(1).unwrap_or(&V::Undef);
    let v_debug = args.get(2).unwrap_or(&V::Undef);
    let mut v_lastMergeTag: V = V::Undef;
    v_lastMergeTag = (adapters::port("react.useRef", &[obj_lit(vec![("time", n(0.0_f64)), ("timer", V::Undef), ("merge", V::Undef), ("id", V::Undef)])], "React.useRef")?);
    return Ok(obj_lit(vec![("onMove", ((adapters::port("react.useMemo", &[proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177, vec![(*v_onIntent).clone(), v_lastMergeTag.clone(), (*v_debug).clone(), (*v_onChange).clone()], ""), arr(vec![(*v_onChange).clone(), (*v_onIntent).clone(), v_lastMergeTag.clone(), (*v_debug).clone()])], "React.useMemo")?)))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropAreaBase (packages/material-dnd/src/Widgets/DragDropArea/DragDropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:21#DragDropAreaBase
pub fn p_DragDropArea_DragDropAreaBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_block: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_done_7: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_showSelector: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_setShowSelector: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_check_13: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_notAddable: V = V::Undef;
    let mut v_Selector: V = V::Undef;
    let mut v_storeKeysList: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_t_29: V = V::Undef;
    let mut v_value_30: V = V::Undef;
    let mut v_value_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_t_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_t_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_t_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("binding"), &V::Null)?;
    v_binding = (member(v_arg_0, &crate::lit!("binding"))?);
    v_block = (member(v_arg_0, &crate::lit!("block"))?);
    v_props = (adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("binding"), crate::lit!("block")])], "")?);
    v_port_6 = adapters::loop_port("iterator", &[(or_not_iterable(adapters::port("react.useState", &[V::Bool(false)], "React.useState"))?)], "")?;
    v_done_7 = V::Bool(false);
    v_part_8 = V::Undef;
    if truthy(&not(&v_done_7)) {
        v_port_9 = adapters::loop_port("next", &[v_port_6.clone()], "")?;
        if truthy(&member_lit(&v_port_9, "done")?) {
            v_done_7 = V::Bool(true);
        } else {
            v_part_8 = member_lit(&v_port_9, "value")?;
        }
    }
    v_showSelector = v_part_8.clone();
    v_part_10 = V::Undef;
    if truthy(&not(&v_done_7)) {
        v_port_11 = adapters::loop_port("next", &[v_port_6.clone()], "")?;
        if truthy(&member_lit(&v_port_11, "done")?) {
            v_done_7 = V::Bool(true);
        } else {
            v_part_10 = member_lit(&v_port_11, "value")?;
        }
    }
    v_setShowSelector = v_part_10.clone();
    if truthy(&not(&v_done_7)) {
        v_port_12 = adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?;
    }
    v_check_13 = destructure(&v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_schema = (member_lit(&v_props, "schema")?);
    v_storeKeys = (member_lit(&v_props, "storeKeys")?);
    v_onChange = (member_lit(&v_props, "onChange")?);
    v_required = (member_lit(&v_props, "required")?);
    v_port_18 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?;
    v_btnSize = (if (truthy(&v_port_18)) { v_port_18.clone() } else { crate::lit!("medium") });
    v_notAddable = (adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("notAddable")], "schema.get")?);
    v_Selector = (if ((strict_eq(&v_binding, &V::Null)) || matches!(v_binding, V::Undef)) { V::Undef } else { member_lit(&v_binding, "DndBlockSelector")? });
    if !(truthy(&v_block)) {
        return Err((adapters::port("js.new.Error", &[crate::lit!("Missing `block` in DragDropArea")], "")?));
    } else {
        v_storeKeysList = (adapters::lib_method("immutable.push", &[v_storeKeys.clone(), (if ((strict_eq(&v_block, &V::Null)) || matches!(v_block, V::Undef)) { V::Undef } else { member_lit(&v_block, "listKey")? })], "storeKeys.push")?);
        v_port_22 = adapters::port("framework.fragment", &[], "")?;
        if (truthy(&(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showTitle")])], "schema.getIn")?))) {
            v_port_24 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
            v_port_25 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?;
            v_port_26 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?;
            v_port_27 = adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
            v_t_29 = (adapters::element(v_port_24.clone(), &[("variant", (if (truthy(&v_port_25)) { v_port_25.clone() } else { crate::lit!("h5") })), ("component", (if (truthy(&v_port_26)) { v_port_26.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))], &[v_port_27.clone()], "")?);
        } else {
            v_t_29 = V::Null;
        }
        v_value_30 = p_DndBlocksRenderer_DndBlocksRenderer_value(&[], &[])?;
        v_value_31 = p_AreaRenderer_AreaRenderer_value(&[], &[])?;
        v_port_32 = adapters::element(v_value_30.clone(), &[("listSchema", v_schema.clone()), ("storeKeys", v_storeKeysList.clone()), ("required", v_required.clone()), ("Item", v_value_31.clone())], &[], "")?;
        if (truthy(&v_Selector)) {
            v_port_33 = adapters::port("@mui/material/Dialog.value.Dialog", &[], "")?;
            v_port_34 = adapters::element(v_Selector.clone(), &[("onSelect", proc_value(p_DragDropArea_DragDropAreaBase_lambda_179, vec![v_onChange.clone(), v_storeKeysList.clone()], ""))], &[], "")?;
            v_t_36 = (adapters::element(v_port_33.clone(), &[("open", v_showSelector.clone()), ("onClose", proc_value(p_DragDropArea_DragDropAreaBase_lambda_178, vec![v_setShowSelector.clone()], ""))], &[v_port_34.clone()], "")?);
        } else {
            v_t_36 = V::Null;
        }
        v_port_37 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_t_39 = { let t = not(&V::Bool(truthy(&(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?)))); if truthy(&t) { not(&V::Bool(truthy(&v_notAddable))) } else { t } };
        if (truthy(&(if truthy(&v_t_39) { v_Selector.clone() } else { v_t_39.clone() }))) {
            v_port_40 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
            v_port_41 = adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", crate::lit!("labels.add-item"))], &[], "")?;
            v_port_43 = adapters::element((adapters::port("@mui/icons-material/Add.value.Add", &[], "")?), &[("fontSize", crate::lit!("inherit"))], &[], "")?;
            v_port_44 = adapters::element(declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), &[("title", v_port_41.clone())], &[v_port_43.clone()], "")?;
            v_t_46 = (adapters::element(v_port_40.clone(), &[("onClick", proc_value(p_DragDropArea_DragDropAreaBase_lambda_180, vec![v_setShowSelector.clone()], "")), ("size", v_btnSize.clone())], &[v_port_44.clone()], "")?);
        } else {
            v_t_46 = V::Null;
        }
        v_port_47 = adapters::element(v_port_37.clone(), &[("mt", n(1.0_f64))], &[v_t_46.clone()], "")?;
        return Ok((adapters::port("framework.element", &[v_port_22.clone(), V::Null, v_t_29.clone(), v_port_32.clone(), v_t_36.clone(), v_port_47.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropArea (made once)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:86#DragDropArea (made once)
pub fn p_DragDropArea_DragDropArea_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("DragDropArea_DragDropArea_value"))?) {
        return Ok(property(&v_app, &crate::lit!("DragDropArea_DragDropArea_value"))?);
    } else {
        v_r_2 = p_injectBlock_injectBlock(&[], &[(p_memo_memo(&[], &[declared_value(proc_value(p_DragDropArea_DragDropAreaBase, vec![], "DragDropAreaBase"), p_DragDropArea_DragDropAreaBase as ProcFn)])?)])?;
        let _ = put(&v_app, &crate::lit!("DragDropArea_DragDropArea_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("DragDropArea_DragDropArea_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DropAreaBase (packages/material-dnd/src/Widgets/DropArea/DropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:20#DropAreaBase
pub fn p_DropArea_DropAreaBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_done_6: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_showSelector: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_setShowSelector: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_check_12: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_notAddable: V = V::Undef;
    let mut v_Selector: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_value_27: V = V::Undef;
    let mut v_value_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_t_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_t_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_t_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("binding"), &V::Null)?;
    v_binding = (member(v_arg_0, &crate::lit!("binding"))?);
    v_props = (adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("binding")])], "")?);
    v_port_5 = adapters::loop_port("iterator", &[(or_not_iterable(adapters::port("react.useState", &[V::Bool(false)], "React.useState"))?)], "")?;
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
    v_showSelector = v_part_7.clone();
    v_part_9 = V::Undef;
    if truthy(&not(&v_done_6)) {
        v_port_10 = adapters::loop_port("next", &[v_port_5.clone()], "")?;
        if truthy(&member_lit(&v_port_10, "done")?) {
            v_done_6 = V::Bool(true);
        } else {
            v_part_9 = member_lit(&v_port_10, "value")?;
        }
    }
    v_setShowSelector = v_part_9.clone();
    if truthy(&not(&v_done_6)) {
        v_port_11 = adapters::port("js.iteratorClose", &[v_port_5.clone()], "")?;
    }
    v_check_12 = destructure(&v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_schema = (member_lit(&v_props, "schema")?);
    v_storeKeys = (member_lit(&v_props, "storeKeys")?);
    v_onChange = (member_lit(&v_props, "onChange")?);
    v_required = (member_lit(&v_props, "required")?);
    v_port_17 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?;
    v_btnSize = (if (truthy(&v_port_17)) { v_port_17.clone() } else { crate::lit!("medium") });
    v_notAddable = (adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("notAddable")], "schema.get")?);
    v_Selector = (if ((strict_eq(&v_binding, &V::Null)) || matches!(v_binding, V::Undef)) { V::Undef } else { member_lit(&v_binding, "DndBlockSelector")? });
    v_port_19 = adapters::port("framework.fragment", &[], "")?;
    if (truthy(&(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showTitle")])], "schema.getIn")?))) {
        v_port_21 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
        v_port_22 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?;
        v_port_23 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?;
        v_port_24 = adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
        v_t_26 = (adapters::element(v_port_21.clone(), &[("variant", (if (truthy(&v_port_22)) { v_port_22.clone() } else { crate::lit!("h5") })), ("component", (if (truthy(&v_port_23)) { v_port_23.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))], &[v_port_24.clone()], "")?);
    } else {
        v_t_26 = V::Null;
    }
    v_value_27 = p_DndBlocksRenderer_DndBlocksRenderer_value(&[], &[])?;
    v_value_28 = p_AreaRenderer_AreaRenderer_value(&[], &[])?;
    v_port_29 = adapters::element(v_value_27.clone(), &[("listSchema", v_schema.clone()), ("storeKeys", v_storeKeys.clone()), ("required", v_required.clone()), ("Item", v_value_28.clone())], &[], "")?;
    if (truthy(&v_Selector)) {
        v_port_30 = adapters::port("@mui/material/Dialog.value.Dialog", &[], "")?;
        v_port_31 = adapters::element(v_Selector.clone(), &[("onSelect", proc_value(p_DropArea_DropAreaBase_lambda_182, vec![v_onChange.clone(), v_storeKeys.clone()], ""))], &[], "")?;
        v_t_33 = (adapters::element(v_port_30.clone(), &[("open", v_showSelector.clone()), ("onClose", proc_value(p_DropArea_DropAreaBase_lambda_181, vec![v_setShowSelector.clone()], ""))], &[v_port_31.clone()], "")?);
    } else {
        v_t_33 = V::Null;
    }
    v_port_34 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_t_36 = { let t = not(&V::Bool(truthy(&(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?)))); if truthy(&t) { not(&V::Bool(truthy(&v_notAddable))) } else { t } };
    if (truthy(&(if truthy(&v_t_36) { v_Selector.clone() } else { v_t_36.clone() }))) {
        v_port_37 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
        v_port_38 = adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", crate::lit!("labels.add-item"))], &[], "")?;
        v_port_40 = adapters::element((adapters::port("@mui/icons-material/Add.value.Add", &[], "")?), &[("fontSize", crate::lit!("inherit"))], &[], "")?;
        v_port_41 = adapters::element(declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), &[("title", v_port_38.clone())], &[v_port_40.clone()], "")?;
        v_t_43 = (adapters::element(v_port_37.clone(), &[("onClick", proc_value(p_DropArea_DropAreaBase_lambda_183, vec![v_setShowSelector.clone()], "")), ("size", v_btnSize.clone())], &[v_port_41.clone()], "")?);
    } else {
        v_t_43 = V::Null;
    }
    v_port_44 = adapters::element(v_port_34.clone(), &[("mt", n(1.0_f64))], &[v_t_43.clone()], "")?;
    return Ok((adapters::port("framework.element", &[v_port_19.clone(), V::Null, v_t_26.clone(), v_port_29.clone(), v_t_33.clone(), v_port_44.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DropArea (made once)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:81#DropArea (made once)
pub fn p_DropArea_DropArea_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("DropArea_DropArea_value"))?) {
        return Ok(property(&v_app, &crate::lit!("DropArea_DropArea_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_DropArea_DropAreaBase, vec![], "DropAreaBase"), p_DropArea_DropAreaBase as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("DropArea_DropArea_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("DropArea_DropArea_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortableListBase (packages/material-dnd/src/Widgets/SortableList/SortableList.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/SortableList/SortableList.tsx:24#SortableListBase
pub fn p_SortableList_SortableListBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_idKey: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_check_5: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_notAddable: V = V::Undef;
    let mut v_itemsSchema: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_value_20: V = V::Undef;
    let mut v_value_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_t_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("idKey"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("idKey"))?;
    if matches!(v_part_2, V::Undef) {
        v_part_2 = crate::lit!("_bid");
    }
    v_idKey = v_part_2.clone();
    v_props = (adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("idKey")])], "")?);
    v_uid = (adapters::port("react.useId", &[], "React.useId")?);
    v_check_5 = destructure(&v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_schema = (member_lit(&v_props, "schema")?);
    v_storeKeys = (member_lit(&v_props, "storeKeys")?);
    v_onChange = (member_lit(&v_props, "onChange")?);
    v_port_9 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?;
    v_btnSize = (if (truthy(&v_port_9)) { v_port_9.clone() } else { crate::lit!("medium") });
    v_notAddable = (adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("notAddable")], "schema.get")?);
    v_itemsSchema = (adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?);
    v_port_12 = adapters::port("framework.fragment", &[], "")?;
    if (truthy(&(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], "schema.getIn")?))) {
        v_t_19 = V::Null;
    } else {
        v_port_14 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
        v_port_15 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?;
        v_port_16 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?;
        v_port_17 = adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
        v_t_19 = (adapters::element(v_port_14.clone(), &[("variant", (if (truthy(&v_port_15)) { v_port_15.clone() } else { crate::lit!("h5") })), ("component", (if (truthy(&v_port_16)) { v_port_16.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))], &[v_port_17.clone()], "")?);
    }
    v_value_20 = p_DndListRenderer_DndListRenderer_value(&[], &[])?;
    v_value_21 = p_SortableListItem_SortableListItem_value(&[], &[])?;
    v_port_22 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("widget")], "schema.get")?;
    v_port_23 = adapters::port("framework.element", &[v_value_20.clone(), merge_then(&[v_props.clone()], vec![("Item", v_value_21.clone()), ("idKey", v_idKey.clone()), ("scoped", add(&crate::lit!("#"), &v_uid)?), ("itemsSchema", v_itemsSchema.clone()), ("parentSchema", v_schema.clone()), ("itemType", v_port_22.clone())])?], "")?;
    v_port_24 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    if (!(truthy(&(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?))) && !(truthy(&v_notAddable))) {
        v_port_26 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
        v_port_27 = adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", crate::lit!("labels.add-item"))], &[], "")?;
        v_port_29 = adapters::element((adapters::port("@mui/icons-material/Add.value.Add", &[], "")?), &[("fontSize", crate::lit!("inherit"))], &[], "")?;
        v_port_30 = adapters::element(declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), &[("title", v_port_27.clone())], &[v_port_29.clone()], "")?;
        v_t_32 = (adapters::element(v_port_26.clone(), &[("onClick", proc_value(p_SortableList_SortableListBase_lambda_184, vec![v_onChange.clone(), v_storeKeys.clone(), v_idKey.clone()], "")), ("size", v_btnSize.clone())], &[v_port_30.clone()], "")?);
    } else {
        v_t_32 = V::Null;
    }
    v_port_33 = adapters::element(v_port_24.clone(), &[("mt", n(1.0_f64))], &[v_t_32.clone()], "")?;
    return Ok((adapters::port("framework.element", &[v_port_12.clone(), V::Null, v_t_19.clone(), v_port_23.clone(), v_port_33.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortableList (made once)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/SortableList/SortableList.tsx:79#SortableList (made once)
pub fn p_SortableList_SortableList_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SortableList_SortableList_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SortableList_SortableList_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_SortableList_SortableListBase, vec![], "SortableListBase"), p_SortableList_SortableListBase as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("SortableList_SortableList_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SortableList_SortableList_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// AreaRendererBase (packages/material-dnd/src/WidgetsBase/AreaRenderer/AreaRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/AreaRenderer/AreaRenderer.tsx:16#AreaRendererBase
pub fn p_AreaRenderer_AreaRendererBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_id: V = V::Undef;
    let mut v_index: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_listSchema: V = V::Undef;
    let mut v_block: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_noDragOnNodes: V = V::Undef;
    let mut v_refRoot: V = V::Undef;
    let mut v_check_11: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_listKey: V = V::Undef;
    let mut v_isDroppable: V = V::Undef;
    let mut v_opt_17: V = V::Undef;
    let mut v_allowedTypesList: V = V::Undef;
    let mut v_opt_19: V = V::Undef;
    let mut v_allowedTypesBlock: V = V::Undef;
    let mut v_opt_21: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_allowedTypes: V = V::Undef;
    let mut v_r_24: V = V::Undef;
    let mut v_check_25: V = V::Undef;
    let mut v_drop: V = V::Undef;
    let mut v_preview: V = V::Undef;
    let mut v_drag: V = V::Undef;
    let mut v_isDragging: V = V::Undef;
    let mut v_setDisableDrag: V = V::Undef;
    let mut v_canDrag: V = V::Undef;
    let mut v_called_32: V = V::Undef;
    let mut v_called_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_prop_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_r_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_prop_46: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("id"), &V::Null)?;
    v_id = (member(v_arg_0, &crate::lit!("id"))?);
    v_index = (member(v_arg_0, &crate::lit!("index"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_listSchema = (member(v_arg_0, &crate::lit!("listSchema"))?);
    v_block = (member(v_arg_0, &crate::lit!("block"))?);
    v_part_9 = member(v_arg_0, &crate::lit!("noDragOnNodes"))?;
    if matches!(v_part_9, V::Undef) {
        v_part_9 = arr(vec![crate::lit!("INPUT")]);
    }
    v_noDragOnNodes = v_part_9.clone();
    v_refRoot = (adapters::port("react.useRef", &[V::Null], "React.useRef")?);
    v_check_11 = destructure(&v_block, &crate::lit!("schema"), &crate::lit!("block"))?;
    v_schema = (member_lit(&v_block, "schema")?);
    v_type = (member_lit(&v_block, "type")?);
    v_listKey = (member_lit(&v_block, "listKey")?);
    v_isDroppable = (member_lit(&v_block, "isDroppable")?);
    if ((strict_eq(&v_listSchema, &V::Null)) || matches!(v_listSchema, V::Undef)) {
        v_opt_17 = V::Undef;
    } else {
        v_opt_17 = (adapters::lib_method("immutable.getIn", &[v_listSchema.clone(), arr(vec![crate::lit!("dragDrop"), crate::lit!("allowed")])], "listSchema?.getIn")?);
    }
    v_allowedTypesList = v_opt_17.clone();
    if ((strict_eq(&v_schema, &V::Null)) || matches!(v_schema, V::Undef)) {
        v_opt_19 = V::Undef;
    } else {
        v_opt_19 = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("dragDrop"), crate::lit!("allowed")])], "schema?.getIn")?);
    }
    v_allowedTypesBlock = v_opt_19.clone();
    if (truthy(&v_allowedTypesList)) {
        if ((strict_eq(&v_allowedTypesBlock, &V::Null)) || matches!(v_allowedTypesBlock, V::Undef)) {
            v_opt_21 = V::Undef;
        } else {
            v_opt_21 = (adapters::lib_method("immutable.concat", &[v_allowedTypesBlock.clone(), v_allowedTypesList.clone()], "allowedTypesBlock?.concat")?);
        }
        v_t_22 = (if (truthy(&v_opt_21)) { v_opt_21.clone() } else { v_allowedTypesList.clone() });
    } else {
        v_t_22 = v_allowedTypesBlock.clone();
    }
    v_allowedTypes = v_t_22.clone();
    v_r_24 = p_useDraggable_useDraggable(&[], &[obj_lit(vec![("item", ((adapters::port("react.useMemo", &[proc_value(p_AreaRenderer_AreaRendererBase_lambda_185, vec![v_type.clone(), v_id.clone(), v_storeKeys.clone(), v_listKey.clone(), v_isDroppable.clone(), v_index.clone()], ""), arr(vec![v_type.clone(), v_listKey.clone(), v_id.clone(), v_index.clone(), v_storeKeys.clone(), v_isDroppable.clone()])], "React.useMemo")?))), ("allowedTypes", v_allowedTypes.clone()), ("refRoot", v_refRoot.clone())])])?;
    v_check_25 = destructure(&v_r_24, &crate::lit!("drop"), &V::Null)?;
    v_drop = (member_lit(&v_r_24, "drop")?);
    v_preview = (member_lit(&v_r_24, "preview")?);
    v_drag = (member_lit(&v_r_24, "drag")?);
    v_isDragging = (member_lit(&v_r_24, "isDragging")?);
    v_setDisableDrag = (member_lit(&v_r_24, "setDisableDrag")?);
    v_canDrag = (member_lit(&v_r_24, "canDrag")?);
    v_called_32 = call_text(&v_drop, &[(call_text(&v_preview, &[v_refRoot.clone()], "preview")?)], "drop")?;
    v_called_34 = call_text(&v_drag, &[v_refRoot.clone()], "drag")?;
    v_port_35 = adapters::port("@mui/material/Paper.value.Paper", &[], "")?;
    v_prop_36 = obj_lit(vec![("padding", n(6.0_f64)), ("display", crate::lit!("flex")), ("alignItems", crate::lit!("center")), ("opacity", (if (truthy(&v_isDragging)) { n(0.4_f64) } else { n(1.0_f64) })), ("flexGrow", n(1.0_f64)), ("transition", crate::lit!("opacity 0.25s ease-out"))]);
    v_port_37 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
    v_port_39 = adapters::port("framework.element", &[(adapters::port("@mui/icons-material/DragHandle.value.IcDrag", &[], "")?), V::Null], "")?;
    v_port_40 = adapters::element(v_port_37.clone(), &[("style", obj_lit(vec![("cursor", crate::lit!("grab")), ("padding", n(6.0_f64))]))], &[v_port_39.clone()], "")?;
    v_port_41 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_r_42 = p_handleMouseMoveInDraggable_handleMouseMoveInDraggable(&[], &[v_noDragOnNodes.clone(), v_canDrag.clone(), v_setDisableDrag.clone()])?;
    v_port_43 = adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("schema", v_schema.clone()), ("parentSchema", v_listSchema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
    v_port_44 = adapters::element(v_port_41.clone(), &[("style", obj_lit(vec![("flexGrow", n(1.0_f64))])), ("mx", n(1.0_f64)), ("my", n(2.0_f64)), ("onMouseMoveCapture", v_r_42.clone()), ("onMouseLeave", proc_value(p_AreaRenderer_AreaRendererBase_lambda_186, vec![v_setDisableDrag.clone()], ""))], &[v_port_43.clone()], "")?;
    v_port_45 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
    v_prop_46 = proc_value(p_AreaRenderer_AreaRendererBase_lambda_187, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_48 = adapters::port("framework.element", &[(adapters::port("@mui/icons-material/Delete.value.IcDelete", &[], "")?), V::Null], "")?;
    v_port_49 = adapters::element(v_port_45.clone(), &[("style", obj_lit(vec![("padding", n(6.0_f64))])), ("onClick", v_prop_46.clone())], &[v_port_48.clone()], "")?;
    v_port_50 = adapters::element(v_port_35.clone(), &[("variant", crate::lit!("outlined")), ("style", v_prop_36.clone())], &[v_port_40.clone(), v_port_44.clone(), v_port_49.clone()], "")?;
    return Ok((adapters::element(crate::lit!("div"), &[("ref", v_called_34.clone()), ("data-item-id", v_id.clone()), ("draggable", v_canDrag.clone()), ("style", obj_lit(vec![("flexBasis", crate::lit!("100%")), ("padding", n(3.0_f64)), ("margin", n(0.0_f64)), ("display", crate::lit!("flex"))]))], &[v_port_50.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// AreaRenderer (made once)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/AreaRenderer/AreaRenderer.tsx:130#AreaRenderer (made once)
pub fn p_AreaRenderer_AreaRenderer_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("AreaRenderer_AreaRenderer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("AreaRenderer_AreaRenderer_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_AreaRenderer_AreaRendererBase, vec![], "AreaRendererBase"), p_AreaRenderer_AreaRendererBase as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("AreaRenderer_AreaRenderer_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("AreaRenderer_AreaRenderer_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortableListItemBase (packages/material-dnd/src/WidgetsBase/SortableListItem/SortableListItem.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/SortableListItem/SortableListItem.tsx:17#SortableListItemBase
pub fn p_SortableListItem_SortableListItemBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_id: V = V::Undef;
    let mut v_index: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_fullDrag: V = V::Undef;
    let mut v_itemType: V = V::Undef;
    let mut v_dataKeys: V = V::Undef;
    let mut v_scope: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_parentSchema: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_noDragOnNodes: V = V::Undef;
    let mut v_refRoot: V = V::Undef;
    let mut v_opt_16: V = V::Undef;
    let mut v_allowedTypes: V = V::Undef;
    let mut v_r_18: V = V::Undef;
    let mut v_check_19: V = V::Undef;
    let mut v_drop: V = V::Undef;
    let mut v_preview: V = V::Undef;
    let mut v_drag: V = V::Undef;
    let mut v_isDragging: V = V::Undef;
    let mut v_setDisableDrag: V = V::Undef;
    let mut v_canDrag: V = V::Undef;
    let mut v_called_26: V = V::Undef;
    let mut v_t_29: V = V::Undef;
    let mut v_rr: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_prop_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_r_37: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_t_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_prop_48: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_port_51: V = V::Undef;
    let mut v_port_52: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("id"), &V::Null)?;
    v_id = (member(v_arg_0, &crate::lit!("id"))?);
    v_index = (member(v_arg_0, &crate::lit!("index"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_fullDrag = (member(v_arg_0, &crate::lit!("fullDrag"))?);
    v_itemType = (member(v_arg_0, &crate::lit!("itemType"))?);
    v_dataKeys = (member(v_arg_0, &crate::lit!("dataKeys"))?);
    v_scope = (member(v_arg_0, &crate::lit!("scope"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_parentSchema = (member(v_arg_0, &crate::lit!("parentSchema"))?);
    v_part_13 = member(v_arg_0, &crate::lit!("noDragOnNodes"))?;
    if matches!(v_part_13, V::Undef) {
        v_part_13 = arr(vec![crate::lit!("INPUT")]);
    }
    v_noDragOnNodes = v_part_13.clone();
    v_refRoot = (adapters::port("react.useRef", &[V::Null], "React.useRef")?);
    if ((strict_eq(&v_schema, &V::Null)) || matches!(v_schema, V::Undef)) {
        v_opt_16 = V::Undef;
    } else {
        v_opt_16 = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("dragDrop"), crate::lit!("allowed")])], "schema?.getIn")?);
    }
    v_allowedTypes = v_opt_16.clone();
    v_r_18 = p_useDraggable_useDraggable(&[], &[obj_lit(vec![("item", ((adapters::port("react.useMemo", &[proc_value(p_SortableListItem_SortableListItemBase_lambda_188, vec![v_itemType.clone(), v_id.clone(), v_dataKeys.clone(), v_index.clone()], ""), arr(vec![v_itemType.clone(), v_id.clone(), v_dataKeys.clone(), v_index.clone()])], "React.useMemo")?))), ("allowedTypes", v_allowedTypes.clone()), ("scope", v_scope.clone()), ("refRoot", v_refRoot.clone())])])?;
    v_check_19 = destructure(&v_r_18, &crate::lit!("drop"), &V::Null)?;
    v_drop = (member_lit(&v_r_18, "drop")?);
    v_preview = (member_lit(&v_r_18, "preview")?);
    v_drag = (member_lit(&v_r_18, "drag")?);
    v_isDragging = (member_lit(&v_r_18, "isDragging")?);
    v_setDisableDrag = (member_lit(&v_r_18, "setDisableDrag")?);
    v_canDrag = (member_lit(&v_r_18, "canDrag")?);
    v_called_26 = call_text(&v_drop, &[(call_text(&v_preview, &[v_refRoot.clone()], "preview")?)], "drop")?;
    if (truthy(&v_fullDrag)) {
        v_t_29 = (call_text(&v_drag, &[v_refRoot.clone()], "drag")?);
    } else {
        v_t_29 = v_refRoot.clone();
    }
    v_rr = v_t_29.clone();
    v_port_30 = adapters::port("@mui/material/Paper.value.Paper", &[], "")?;
    v_prop_31 = obj_lit(vec![("padding", n(6.0_f64)), ("display", crate::lit!("flex")), ("alignItems", crate::lit!("center")), ("opacity", (if (truthy(&v_isDragging)) { n(0.4_f64) } else { n(1.0_f64) })), ("flexGrow", n(1.0_f64)), ("transition", crate::lit!("opacity 0.25s ease-out, background 0.16s ease-in"))]);
    v_port_32 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
    v_port_34 = adapters::port("framework.element", &[(adapters::port("@mui/icons-material/DragHandle.value.IcDrag", &[], "")?), V::Null], "")?;
    v_port_35 = adapters::element(v_port_32.clone(), &[("ref", (if (truthy(&v_fullDrag)) { V::Undef } else { v_drag.clone() })), ("style", obj_lit(vec![("cursor", crate::lit!("grab")), ("padding", n(6.0_f64))]))], &[v_port_34.clone()], "")?;
    v_port_36 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_r_37 = p_handleMouseMoveInDraggable_handleMouseMoveInDraggable(&[], &[v_noDragOnNodes.clone(), v_canDrag.clone(), v_setDisableDrag.clone()])?;
    if (truthy(&(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showTitle")])], "schema.getIn")?))) {
        v_port_39 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
        v_port_40 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?;
        v_port_41 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?;
        v_port_42 = adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
        v_t_44 = (adapters::element(v_port_39.clone(), &[("variant", (if (truthy(&v_port_40)) { v_port_40.clone() } else { crate::lit!("subtitle1") })), ("component", (if (truthy(&v_port_41)) { v_port_41.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))], &[v_port_42.clone()], "")?);
    } else {
        v_t_44 = V::Null;
    }
    v_port_45 = adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("schema", v_schema.clone()), ("parentSchema", v_parentSchema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
    v_port_46 = adapters::element(v_port_36.clone(), &[("style", obj_lit(vec![("flexGrow", n(1.0_f64))])), ("mx", n(1.0_f64)), ("my", n(2.0_f64)), ("onMouseMoveCapture", v_r_37.clone()), ("onMouseLeave", proc_value(p_SortableListItem_SortableListItemBase_lambda_189, vec![v_setDisableDrag.clone()], ""))], &[v_t_44.clone(), v_port_45.clone()], "")?;
    v_port_47 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
    v_prop_48 = proc_value(p_SortableListItem_SortableListItemBase_lambda_190, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_50 = adapters::port("framework.element", &[(adapters::port("@mui/icons-material/Delete.value.IcDelete", &[], "")?), V::Null], "")?;
    v_port_51 = adapters::element(v_port_47.clone(), &[("style", obj_lit(vec![("padding", n(6.0_f64))])), ("onClick", v_prop_48.clone())], &[v_port_50.clone()], "")?;
    v_port_52 = adapters::element(v_port_30.clone(), &[("variant", crate::lit!("outlined")), ("style", v_prop_31.clone())], &[v_port_35.clone(), v_port_46.clone(), v_port_51.clone()], "")?;
    return Ok((adapters::element(crate::lit!("div"), &[("ref", v_rr.clone()), ("data-item-id", v_id.clone()), ("style", obj_lit(vec![("flexBasis", crate::lit!("100%")), ("padding", n(3.0_f64)), ("margin", n(0.0_f64)), ("display", crate::lit!("flex"))]))], &[v_port_52.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortableListItem (made once)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/SortableListItem/SortableListItem.tsx:135#SortableListItem (made once)
pub fn p_SortableListItem_SortableListItem_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SortableListItem_SortableListItem_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SortableListItem_SortableListItem_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_SortableListItem_SortableListItemBase, vec![], "SortableListItemBase"), p_SortableListItem_SortableListItemBase as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("SortableListItem_SortableListItem_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SortableListItem_SortableListItem_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndBlocksRenderer_DndBlocksRendererBase_lambda_171 (packages/material-dnd/src/DndBlocksRenderer/DndBlocksRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DndBlocksRenderer/DndBlocksRenderer.tsx:46#DndBlocksRenderer_DndBlocksRendererBase_lambda_171
pub fn p_DndBlocksRenderer_DndBlocksRendererBase_lambda_171(bound: &[V], args: &[V]) -> R {
    let mut v_value = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_blocks = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_opt_3: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    if !(truthy(&(adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?))) {
        return Ok(arr(vec![]));
    } else {
        if ((strict_eq(&v_value, &V::Null)) || matches!(v_value, V::Undef)) {
            v_opt_3 = V::Undef;
        } else {
            v_opt_3 = (adapters::lib_method("immutable.map", &[v_value.clone(), proc_value(p_DndBlocksRenderer_DndBlocksRendererBase_lambda_171_lambda_285, vec![v_storeKeys.clone(), v_blocks.clone()], "")], "value?.map")?);
        }
        if ((strict_eq(&v_value, &V::Null)) || matches!(v_value, V::Undef)) {
            v_opt_5 = V::Undef;
        } else {
            v_opt_5 = (adapters::lib_method("immutable.toArray", &[v_opt_3.clone()], "")?);
        }
        return Ok(v_opt_5.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndListRenderer_DndListRendererBase_lambda_172 (packages/material-dnd/src/DndListRenderer/DndListRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DndListRenderer/DndListRenderer.tsx:59#DndListRenderer_DndListRendererBase_lambda_172
pub fn p_DndListRenderer_DndListRendererBase_lambda_172(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_val: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_j: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_idKey = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_Item = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_scoped = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 4) };
    let mut v_itemType = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 5) };
    let mut v_itemsSchema = if bound.is_empty() { arg(args, 8) } else { bound_arg(bound, 6) };
    let mut v_parentSchema = if bound.is_empty() { arg(args, 9) } else { bound_arg(bound, 7) };
    let mut v_onChange = if bound.is_empty() { arg(args, 10) } else { bound_arg(bound, 8) };
    let mut v_required = if bound.is_empty() { arg(args, 11) } else { bound_arg(bound, 9) };
    let mut v_t_3: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_itemCount: V = V::Undef;
    let mut v_blockId: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_t_3 = not(&V::Bool(truthy(&(adapters::port("immutable.OrderedMap.isOrderedMap", &[v_val.clone()], "OrderedMap.isOrderedMap")?))));
    if truthy(&v_t_3) {
        v_t_3 = not(&V::Bool(truthy(&(adapters::port("immutable.Map.isMap", &[v_val.clone()], "Map.isMap")?))));
    }
    if (truthy(&v_t_3)) {
        if ((strict_eq(&v_storeKeys, &V::Null)) || matches!(v_storeKeys, V::Undef)) {
            v_opt_5 = V::Undef;
        } else {
            v_opt_5 = (adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys?.toJS")?);
        }
        v_port_6 = adapters::port("js.console.error", &[crate::lit!("Detected non-object in DndListRenderer, atm. only objects are supported as list elements."), v_opt_5.clone()], "console.error")?;
        return Ok(V::Null);
    } else {
        v_itemCount = (adapters::port("immutable.size", &[v_value.clone()], "")?);
        v_blockId = (adapters::lib_method("immutable.get", &[v_val.clone(), v_idKey.clone()], "val.get")?);
        v_port_9 = adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_j.clone()], "storeKeys.push")?;
        return Ok((adapters::element(v_Item.clone(), &[("key", v_blockId.clone()), ("id", v_blockId.clone()), ("isLast", (match (&v_j, &v_itemCount,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) >= ((*scalar_1) - 1.0_f64))), _ => compare("ge", &v_j, &arith("sub", &v_itemCount, &n(1.0_f64))?)? })), ("isFirst", (match (&v_j,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == 0.0_f64)), _ => V::Bool(strict_eq(&v_j, &n(0.0_f64))) })), ("index", v_j.clone()), ("dataKeys", v_storeKeys.clone()), ("scope", v_scoped.clone()), ("itemType", v_itemType.clone()), ("storeKeys", v_port_9.clone()), ("schema", v_itemsSchema.clone()), ("parentSchema", v_parentSchema.clone()), ("onChange", v_onChange.clone()), ("required", v_required.clone())], &[], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropBlockProvider_DragDropBlockProvider_lambda_173 (packages/material-dnd/src/DragDropBlockProvider/DragDropBlockProvider.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockProvider/DragDropBlockProvider.tsx:36#DragDropBlockProvider_DragDropBlockProvider_lambda_173
pub fn p_DragDropBlockProvider_DragDropBlockProvider_lambda_173(bound: &[V], args: &[V]) -> R {
    let mut v_blocks = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(obj_lit(vec![("blocks", (method_call(&v_blocks, &crate::lit!("reduce"), &[proc_value(p_DragDropBlockProvider_DragDropBlockProvider_lambda_173_lambda_286, vec![], ""), obj(vec![])], false, false, "blocks.reduce")?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropBlockSelector_DragDropBlockSelector_lambda_174 (packages/material-dnd/src/DragDropBlockSelector/DragDropBlockSelector.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockSelector/DragDropBlockSelector.tsx:16#DragDropBlockSelector_DragDropBlockSelector_lambda_174
pub fn p_DragDropBlockSelector_DragDropBlockSelector_lambda_174(bound: &[V], args: &[V]) -> R {
    let mut v_onSelect = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_blocks = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_blockId = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    return Ok((call_text(&v_onSelect, &[member(&v_blocks, &v_blockId)?], "onSelect")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_175 (packages/material-dnd/src/handleMouseMoveInDraggable/handleMouseMoveInDraggable.ts)
/// @origin @ui-schema/material-dnd@0.0.0/handleMouseMoveInDraggable/handleMouseMoveInDraggable.ts:8#handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_175
pub fn p_handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_175(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_noDragOnNodes = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_canDrag = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_setDisableDrag = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_called_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if (!(truthy(&v_noDragOnNodes)) || (strict_eq(&member_lit(&v_noDragOnNodes, "length")?, &n(0.0_f64)))) {
        return Ok(V::Undef);
    } else {
        if (strict_eq(&(method_call(&v_noDragOnNodes, &crate::lit!("indexOf"), &[member_lit(&member_lit(&v_e, "target")?, "nodeName")?], false, false, "noDragOnNodes.indexOf")?), &n(-1.0_f64))) {
            if !(truthy(&v_canDrag)) {
                v_called_2 = call_text(&v_setDisableDrag, &[V::Bool(false)], "setDisableDrag")?;
            }
            return Ok(V::Undef);
        } else {
            v_called_3 = method_call(&v_e, &crate::lit!("stopPropagation"), &[], false, false, "e.stopPropagation")?;
            if (truthy(&v_canDrag)) {
                v_called_4 = call_text(&v_setDisableDrag, &[V::Bool(true)], "setDisableDrag")?;
            }
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// injectBlock_injectBlock_lambda_176 (packages/material-dnd/src/injectBlock/injectBlock.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/injectBlock/injectBlock.tsx:16#injectBlock_injectBlock_lambda_176
pub fn p_injectBlock_injectBlock_lambda_176(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_p: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_Component = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_blocks: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_check_5: V = V::Undef;
    let mut v_store: V = V::Undef;
    let mut v_opt_8: V = V::Undef;
    let mut v_val: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_block: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    v_r_1 = p_DragDropBlockProvider_useBlocks(&[], &[])?;
    v_check_2 = destructure(&v_r_1, &crate::lit!("blocks"), &V::Null)?;
    v_blocks = (member_lit(&v_r_1, "blocks")?);
    v_r_4 = p_UIStoreProvider_useUIStore(&[], &[])?;
    v_check_5 = destructure(&v_r_4, &crate::lit!("store"), &V::Null)?;
    v_store = (member_lit(&v_r_4, "store")?);
    if ((strict_eq(&v_store, &V::Null)) || matches!(v_store, V::Undef)) {
        v_opt_8 = V::Undef;
    } else {
        v_opt_8 = (method_call(&v_store, &crate::lit!("extractValues"), &[member_lit(&v_p, "storeKeys")?], true, false, "store?.extractValues")?);
    }
    v_val = v_opt_8.clone();
    v_storeKeys = member_lit(&v_p, "storeKeys")?;
    v_block = (adapters::port("react.useMemo", &[proc_value(p_injectBlock_injectBlock_lambda_176_lambda_287, vec![v_val.clone(), v_storeKeys.clone(), v_blocks.clone()], ""), arr(vec![v_val.clone(), v_blocks.clone(), v_storeKeys.clone()])], "React.useMemo")?);
    if (truthy(&v_store)) {
        v_t_11 = (adapters::port("framework.element", &[v_Component.clone(), merge_then(&[v_p.clone()], vec![("block", (if ((strict_eq(&v_block, &V::Null)) || matches!(v_block, V::Undef)) { V::Undef } else { member_lit(&v_block, "block")? })), ("blockId", (if ((strict_eq(&v_block, &V::Null)) || matches!(v_block, V::Undef)) { V::Undef } else { member_lit(&v_block, "id")? }))])?], "")?);
    } else {
        v_t_11 = V::Null;
    }
    return Ok(v_t_11.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnDirectedMove_useOnDirectedMove_lambda_177 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:22#useOnDirectedMove_useOnDirectedMove_lambda_177
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_177(bound: &[V], args: &[V]) -> R {
    let mut v_onIntent = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_lastMergeTag = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_debug = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_onChange = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    return Ok((call_text(&v_onIntent, &[proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288, vec![v_lastMergeTag.clone(), v_debug.clone(), v_onChange.clone()], "")], "onIntent")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropArea_DragDropAreaBase_lambda_178 (packages/material-dnd/src/Widgets/DragDropArea/DragDropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:59#DragDropArea_DragDropAreaBase_lambda_178
pub fn p_DragDropArea_DragDropAreaBase_lambda_178(bound: &[V], args: &[V]) -> R {
    let mut v_setShowSelector = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok((call_text(&v_setShowSelector, &[V::Bool(false)], "setShowSelector")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropArea_DragDropAreaBase_lambda_179 (packages/material-dnd/src/Widgets/DragDropArea/DragDropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:62#DragDropArea_DragDropAreaBase_lambda_179
pub fn p_DragDropArea_DragDropAreaBase_lambda_179(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_block: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeysList = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_key_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_map_4: V = V::Undef;
    let mut v_key_5: V = V::Undef;
    let mut v_field_6: V = V::Undef;
    let mut v_map_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_key_2 = property_key(&member_lit(&v_block, "idKey")?)?;
    v_r_3 = p_genId_genId(&[], &[V::Undef, V::Undef])?;
    v_map_4 = obj(vec![]);
    let _ = put(&v_map_4, &v_key_2, v_r_3.clone()).map(|_| V::Null)?;
    v_key_5 = property_key(&member_lit(&v_block, "typeKey")?)?;
    v_field_6 = member_lit(&v_block, "type")?;
    v_map_7 = obj(vec![]);
    let _ = put(&v_map_7, &v_key_5, v_field_6.clone()).map(|_| V::Null)?;
    v_port_8 = adapters::port("immutable.OrderedMap", &[merge_list(&[v_map_4.clone(), v_map_7.clone()])?], "OrderedMap")?;
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeysList.clone()), ("type", crate::lit!("list-item-add")), ("itemValue", v_port_8.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropArea_DragDropAreaBase_lambda_180 (packages/material-dnd/src/Widgets/DragDropArea/DragDropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:76#DragDropArea_DragDropAreaBase_lambda_180
pub fn p_DragDropArea_DragDropAreaBase_lambda_180(bound: &[V], args: &[V]) -> R {
    let mut v_setShowSelector = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok((call_text(&v_setShowSelector, &[proc_value(p_DragDropArea_DragDropAreaBase_lambda_180_lambda_289, vec![], "")], "setShowSelector")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DropArea_DropAreaBase_lambda_181 (packages/material-dnd/src/Widgets/DropArea/DropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:54#DropArea_DropAreaBase_lambda_181
pub fn p_DropArea_DropAreaBase_lambda_181(bound: &[V], args: &[V]) -> R {
    let mut v_setShowSelector = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok((call_text(&v_setShowSelector, &[V::Bool(false)], "setShowSelector")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DropArea_DropAreaBase_lambda_182 (packages/material-dnd/src/Widgets/DropArea/DropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:57#DropArea_DropAreaBase_lambda_182
pub fn p_DropArea_DropAreaBase_lambda_182(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_block: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_key_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_map_4: V = V::Undef;
    let mut v_key_5: V = V::Undef;
    let mut v_field_6: V = V::Undef;
    let mut v_map_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_key_2 = property_key(&member_lit(&v_block, "idKey")?)?;
    v_r_3 = p_genId_genId(&[], &[V::Undef, V::Undef])?;
    v_map_4 = obj(vec![]);
    let _ = put(&v_map_4, &v_key_2, v_r_3.clone()).map(|_| V::Null)?;
    v_key_5 = property_key(&member_lit(&v_block, "typeKey")?)?;
    v_field_6 = member_lit(&v_block, "type")?;
    v_map_7 = obj(vec![]);
    let _ = put(&v_map_7, &v_key_5, v_field_6.clone()).map(|_| V::Null)?;
    v_port_8 = adapters::port("immutable.OrderedMap", &[merge_list(&[v_map_4.clone(), v_map_7.clone()])?], "OrderedMap")?;
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-add")), ("itemValue", v_port_8.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DropArea_DropAreaBase_lambda_183 (packages/material-dnd/src/Widgets/DropArea/DropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:71#DropArea_DropAreaBase_lambda_183
pub fn p_DropArea_DropAreaBase_lambda_183(bound: &[V], args: &[V]) -> R {
    let mut v_setShowSelector = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok((call_text(&v_setShowSelector, &[proc_value(p_DropArea_DropAreaBase_lambda_183_lambda_290, vec![], "")], "setShowSelector")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortableList_SortableListBase_lambda_184 (packages/material-dnd/src/Widgets/SortableList/SortableList.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/SortableList/SortableList.tsx:61#SortableList_SortableListBase_lambda_184
pub fn p_SortableList_SortableListBase_lambda_184(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_idKey = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_key_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_map_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_key_2 = property_key(&v_idKey)?;
    v_r_3 = p_genId_genId(&[], &[V::Undef, V::Undef])?;
    v_map_4 = obj(vec![]);
    let _ = put(&v_map_4, &v_key_2, v_r_3.clone()).map(|_| V::Null)?;
    v_port_5 = adapters::port("immutable.OrderedMap", &[merge_list(&[v_map_4.clone()])?], "OrderedMap")?;
    v_called_1 = call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-add")), ("itemValue", v_port_5.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// AreaRenderer_AreaRendererBase_lambda_185 (packages/material-dnd/src/WidgetsBase/AreaRenderer/AreaRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/AreaRenderer/AreaRenderer.tsx:36#AreaRenderer_AreaRendererBase_lambda_185
pub fn p_AreaRenderer_AreaRendererBase_lambda_185(bound: &[V], args: &[V]) -> R {
    let mut v_type = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_id = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_listKey = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_isDroppable = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_index = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 5) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::lib_method("immutable.splice", &[v_storeKeys.clone(), n(-1.0_f64), n(1.0_f64)], "storeKeys.splice")?;
    return Ok(obj_lit(vec![("type", v_type.clone()), ("id", v_id.clone()), ("dataKeys", v_port_1.clone()), ("listKey", v_listKey.clone()), ("isDroppable", v_isDroppable.clone()), ("index", v_index.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// AreaRenderer_AreaRendererBase_lambda_186 (packages/material-dnd/src/WidgetsBase/AreaRenderer/AreaRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/AreaRenderer/AreaRenderer.tsx:104#AreaRenderer_AreaRendererBase_lambda_186
pub fn p_AreaRenderer_AreaRendererBase_lambda_186(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_setDisableDrag = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_called_1 = method_call(&v_e, &crate::lit!("stopPropagation"), &[], false, false, "e.stopPropagation")?;
    v_called_2 = call_text(&v_setDisableDrag, &[V::Bool(false)], "setDisableDrag")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// AreaRenderer_AreaRendererBase_lambda_187 (packages/material-dnd/src/WidgetsBase/AreaRenderer/AreaRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/AreaRenderer/AreaRenderer.tsx:116#AreaRenderer_AreaRendererBase_lambda_187
pub fn p_AreaRenderer_AreaRendererBase_lambda_187(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_port_2 = adapters::lib_method("immutable.splice", &[v_storeKeys.clone(), n(-1.0_f64), n(1.0_f64)], "storeKeys.splice")?;
    v_port_3 = adapters::lib_method("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?;
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_port_2.clone()), ("type", crate::lit!("list-item-delete")), ("index", v_port_3.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortableListItem_SortableListItemBase_lambda_188 (packages/material-dnd/src/WidgetsBase/SortableListItem/SortableListItem.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/SortableListItem/SortableListItem.tsx:32#SortableListItem_SortableListItemBase_lambda_188
pub fn p_SortableListItem_SortableListItemBase_lambda_188(bound: &[V], args: &[V]) -> R {
    let mut v_itemType = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_id = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_dataKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_index = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    return Ok(obj_lit(vec![("type", v_itemType.clone()), ("id", v_id.clone()), ("dataKeys", v_dataKeys.clone()), ("index", v_index.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortableListItem_SortableListItemBase_lambda_189 (packages/material-dnd/src/WidgetsBase/SortableListItem/SortableListItem.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/SortableListItem/SortableListItem.tsx:100#SortableListItem_SortableListItemBase_lambda_189
pub fn p_SortableListItem_SortableListItemBase_lambda_189(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_setDisableDrag = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_called_1 = method_call(&v_e, &crate::lit!("stopPropagation"), &[], false, false, "e.stopPropagation")?;
    v_called_2 = call_text(&v_setDisableDrag, &[V::Bool(false)], "setDisableDrag")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortableListItem_SortableListItemBase_lambda_190 (packages/material-dnd/src/WidgetsBase/SortableListItem/SortableListItem.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/SortableListItem/SortableListItem.tsx:121#SortableListItem_SortableListItemBase_lambda_190
pub fn p_SortableListItem_SortableListItemBase_lambda_190(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_port_2 = adapters::lib_method("immutable.splice", &[v_storeKeys.clone(), n(-1.0_f64), n(1.0_f64)], "storeKeys.splice")?;
    v_port_3 = adapters::lib_method("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?;
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_port_2.clone()), ("type", crate::lit!("list-item-delete")), ("index", v_port_3.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndBlocksRenderer_DndBlocksRendererBase_lambda_171_lambda_285 (packages/material-dnd/src/DndBlocksRenderer/DndBlocksRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DndBlocksRenderer/DndBlocksRenderer.tsx:48#DndBlocksRenderer_DndBlocksRendererBase_lambda_171_lambda_285
pub fn p_DndBlocksRenderer_DndBlocksRendererBase_lambda_171_lambda_285(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_val: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_blocks = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_t_3: V = V::Undef;
    v_t_3 = not(&V::Bool(truthy(&(adapters::port("immutable.OrderedMap.isOrderedMap", &[v_val.clone()], "OrderedMap.isOrderedMap")?))));
    if truthy(&v_t_3) {
        v_t_3 = not(&V::Bool(truthy(&(adapters::port("immutable.Map.isMap", &[v_val.clone()], "Map.isMap")?))));
    }
    if (truthy(&v_t_3)) {
        return Err((adapters::port("js.new.Error", &[add(&crate::lit!("Detected non-object in DndBlocksRenderer, atm. only objects are supported as list elements at storeKeys:"), &string_join(&(adapters::lib_method("immutable.toArray", &[v_storeKeys.clone()], "storeKeys.toArray")?), &crate::lit!("."))?)?], "")?));
    } else {
        return Ok((p_matchBlock_matchBlock(&[], &[v_blocks.clone(), v_val.clone()])?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropBlockProvider_DragDropBlockProvider_lambda_173_lambda_286 (packages/material-dnd/src/DragDropBlockProvider/DragDropBlockProvider.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockProvider/DragDropBlockProvider.tsx:37#DragDropBlockProvider_DragDropBlockProvider_lambda_173_lambda_286
pub fn p_DragDropBlockProvider_DragDropBlockProvider_lambda_173_lambda_286(bound: &[V], args: &[V]) -> R {
    let v_allBlocks = args.get(0).unwrap_or(&V::Undef);
    let v_block = args.get(1).unwrap_or(&V::Undef);
    let mut v_key_1: V = V::Undef;
    let mut v_map_2: V = V::Undef;
    v_key_1 = property_key(&member(v_block, &crate::lit!("type"))?)?;
    v_map_2 = obj(vec![]);
    let _ = put(&v_map_2, &v_key_1, (*v_block).clone()).map(|_| V::Null)?;
    return Ok(merge_list(&[(*v_allBlocks).clone(), v_map_2.clone()])?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// injectBlock_injectBlock_lambda_176_lambda_287 (packages/material-dnd/src/injectBlock/injectBlock.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/injectBlock/injectBlock.tsx:25#injectBlock_injectBlock_lambda_176_lambda_287
pub fn p_injectBlock_injectBlock_lambda_176_lambda_287(bound: &[V], args: &[V]) -> R {
    let mut v_val = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_blocks = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_t_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    if (!(truthy(&v_val)) || !(truthy(&member_lit(&v_val, "value")?))) {
        return Ok(V::Undef);
    } else {
        v_t_3 = not(&V::Bool(truthy(&(adapters::port("immutable.OrderedMap.isOrderedMap", &[member_lit(&v_val, "value")?], "OrderedMap.isOrderedMap")?))));
        if truthy(&v_t_3) {
            v_t_3 = not(&V::Bool(truthy(&(adapters::port("immutable.Map.isMap", &[member_lit(&v_val, "value")?], "Map.isMap")?))));
        }
        if (truthy(&v_t_3)) {
            v_port_5 = adapters::port("js.console.log", &[(adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys.toJS")?), v_val.clone()], "console.log")?;
            return Err((adapters::port("js.new.Error", &[add(&crate::lit!("Detected non-object in injectBlock, atm. only objects are supported as list elements at storeKeys:"), &string_join(&(adapters::lib_method("immutable.toArray", &[v_storeKeys.clone()], "storeKeys.toArray")?), &crate::lit!("."))?)?], "")?));
        } else {
            return Ok((p_matchBlock_matchBlock(&[], &[v_blocks.clone(), member_lit(&v_val, "value")?])?));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:23#useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_intent: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_rawIntentKeys: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let v_done: &V = (if bound.is_empty() { args.get(3) } else { args.get(3) }).unwrap_or(&ao_undef);
    let mut v_lastMergeTag = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 0) };
    let mut v_debug = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 1) };
    let mut v_onChange = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 2) };
    let mut v_check_1: V = V::Undef;
    let mut v_fromItem: V = V::Undef;
    let mut v_toItem: V = V::Undef;
    let mut v_scope_4: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_check_7: V = V::Undef;
    let mut v_fromType: V = V::Undef;
    let mut v_fromDataKeys: V = V::Undef;
    let mut v_fromIndex: V = V::Undef;
    let mut v_fromIsDroppable: V = V::Undef;
    let mut v_fromListKey: V = V::Undef;
    let mut v_fromId: V = V::Undef;
    let mut v_check_14: V = V::Undef;
    let mut v_toType: V = V::Undef;
    let mut v_toIndex: V = V::Undef;
    let mut v_toDataKeys: V = V::Undef;
    let mut v_toId: V = V::Undef;
    let mut v_toIsDroppable: V = V::Undef;
    let mut v_toListKey: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_t_27: V = V::Undef;
    let mut v_t_29: V = V::Undef;
    let mut v_t_30: V = V::Undef;
    let mut v_intentKeys: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_opt_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_t_39: V = V::Undef;
    let mut v_t_38: V = V::Undef;
    let mut v_t_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_field_44: V = V::Undef;
    let mut v_called_42: V = V::Undef;
    let mut v_called_45: V = V::Undef;
    let mut v_t_47: V = V::Undef;
    let mut v_t_49: V = V::Undef;
    let mut v_t_48: V = V::Undef;
    let mut v_t_52: V = V::Undef;
    let mut v_t_50: V = V::Undef;
    let mut v_t_51: V = V::Undef;
    let mut v_setter: V = V::Undef;
    let mut v_doMerge_46: V = V::Undef;
    let mut v_ts: V = V::Undef;
    let mut v_called_57: V = V::Undef;
    let mut v_obj_58: V = V::Undef;
    let mut v_obj_59: V = V::Undef;
    let mut v_obj_60: V = V::Undef;
    let mut v_sinceLastMerge: V = V::Undef;
    let mut v_called_62: V = V::Undef;
    let mut v_obj_63: V = V::Undef;
    let mut v_called_64: V = V::Undef;
    let mut v_obj_65: V = V::Undef;
    let mut v_called_67: V = V::Undef;
    let mut v_called_68: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("fromItem"), &V::Null)?;
    v_fromItem = (member_lit(&v_arg_0, "fromItem")?);
    v_toItem = (member_lit(&v_arg_0, "toItem")?);
    v_scope_4 = obj(vec![]);
    if (!(truthy(&v_intent)) || !(truthy(&v_rawIntentKeys))) {
        return Ok(V::Undef);
    } else {
        if (truthy(&member_lit(&member_lit(&v_lastMergeTag, "current")?, "timer")?)) {
            v_called_6 = method_call(&(adapters::port("js.global.window", &[], "")?), &crate::lit!("clearTimeout"), &[member_lit(&member_lit(&v_lastMergeTag, "current")?, "timer")?], false, false, "window.clearTimeout")?;
        }
        v_check_7 = destructure(&v_fromItem, &crate::lit!("type"), &crate::lit!("fromItem"))?;
        v_fromType = (member_lit(&v_fromItem, "type")?);
        v_fromDataKeys = (member_lit(&v_fromItem, "dataKeys")?);
        v_fromIndex = (member_lit(&v_fromItem, "index")?);
        v_fromIsDroppable = (member_lit(&v_fromItem, "isDroppable")?);
        v_fromListKey = (member_lit(&v_fromItem, "listKey")?);
        v_fromId = (member_lit(&v_fromItem, "id")?);
        v_check_14 = destructure(&v_toItem, &crate::lit!("type"), &crate::lit!("toItem"))?;
        v_toType = (member_lit(&v_toItem, "type")?);
        v_toIndex = (member_lit(&v_toItem, "index")?);
        v_toDataKeys = (member_lit(&v_toItem, "dataKeys")?);
        v_toId = (member_lit(&v_toItem, "id")?);
        v_toIsDroppable = (member_lit(&v_toItem, "isDroppable")?);
        v_toListKey = (member_lit(&v_toItem, "listKey")?);
        v_t_23 = member_lit(&v_rawIntentKeys, "isParent")?;
        if !(truthy(&v_t_23)) {
            v_t_21 = member_lit(&v_rawIntentKeys, "willBeParent")?;
            v_t_22 = (if (truthy(&v_t_21)) { v_toListKey.clone() } else { v_t_21.clone() });
            v_t_23 = (if (truthy(&v_t_22)) { compare("le", &arith("sub", &member_lit(&v_fromDataKeys, "size")?, &member_lit(&v_toDataKeys, "size")?)?, &n(2.0_f64))? } else { v_t_22.clone() });
        }
        if (truthy(&v_toListKey)) {
            if (strict_eq(&member_lit(&v_fromDataKeys, "size")?, &member_lit(&v_toDataKeys, "size")?)) {
                if !(truthy(&(adapters::lib_method("immutable.equals", &[v_fromDataKeys.clone(), v_toDataKeys.clone()], "fromDataKeys.equals")?))) {
                    v_t_26 = member_lit(&(p_KitDnd_DndIntents_value(&[], &[])?), "switch")?;
                } else {
                    v_t_26 = member_lit(&v_rawIntentKeys, "level")?;
                }
                v_t_27 = v_t_26.clone();
            } else {
                v_t_27 = member_lit(&v_rawIntentKeys, "level")?;
            }
            v_t_29 = V::Bool(strict_eq(&member_lit(&v_fromDataKeys, "size")?, &member_lit(&v_toDataKeys, "size")?));
            if truthy(&v_t_29) {
                v_t_29 = not(&V::Bool(truthy(&(adapters::lib_method("immutable.equals", &[v_fromDataKeys.clone(), v_toDataKeys.clone()], "fromDataKeys.equals")?))));
            }
            v_t_30 = obj_lit(vec![("level", v_t_27.clone()), ("container", (if (truthy(&v_t_29)) { V::Undef } else { member_lit(&v_rawIntentKeys, "container")? }))]);
        } else {
            v_t_30 = obj(vec![]);
        }
        v_intentKeys = merge_list(&[v_rawIntentKeys.clone(), obj_lit(vec![("isParent", V::Bool(truthy(&v_t_23)))]), v_t_30.clone()])?;
        if ((truthy(&((if (truthy(&v_fromIsDroppable)) { member_lit(&v_intentKeys, "willBeParent")? } else { v_fromIsDroppable.clone() })))) && (strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("down")))) {
            if (truthy(&v_debug)) {
                v_port_32 = adapters::port("js.console.log", &[add(&add(&add(&crate::lit!(" IGNO from  "), &v_fromType)?, &crate::lit!("  to  "))?, &v_toType)?, v_intent.clone(), v_intentKeys.clone()], "console.log")?;
            }
            return Ok(V::Undef);
        } else {
            if (truthy(&v_debug)) {
                v_port_33 = adapters::port("js.console.log", &[add(&add(&add(&crate::lit!("  from  "), &v_fromType)?, &crate::lit!("  to  "))?, &v_toType)?, v_fromId.clone(), v_fromIsDroppable.clone(), v_toIsDroppable.clone(), v_intent.clone(), v_intentKeys.clone()], "console.log")?;
                if ((strict_eq(&v_fromDataKeys, &V::Null)) || matches!(v_fromDataKeys, V::Undef)) {
                    v_opt_35 = V::Undef;
                } else {
                    v_opt_35 = (adapters::lib_method("immutable.toJS", &[v_fromDataKeys.clone()], "fromDataKeys?.toJS")?);
                }
                v_port_36 = adapters::lib_method("immutable.toJS", &[v_toDataKeys.clone()], "toDataKeys.toJS")?;
                v_port_37 = adapters::port("js.console.log", &[add(&add(&add(&crate::lit!("  from  "), &v_fromType)?, &crate::lit!("  to  "))?, &v_toType)?, v_toId.clone(), v_opt_35.clone(), v_fromIndex.clone(), v_fromListKey.clone(), v_port_36.clone(), v_toIndex.clone(), v_toListKey.clone()], "console.log")?;
            }
            if !(truthy(&v_toIsDroppable)) {
                v_t_39 = { let t = { let t = V::Bool(strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("up"))); if truthy(&t) { t } else { V::Bool(strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("same"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("switch"))) } };
                if truthy(&v_t_39) {
                    v_t_38 = member_lit(&v_intent, "edgeX")?;
                    v_t_39 = (if (truthy(&v_t_38)) { v_t_38.clone() } else { member_lit(&v_intent, "edgeY")? });
                }
                if (truthy(&v_t_39)) {
                    return Ok(V::Undef);
                } else {
                    let _ = put(&v_scope_4, &crate::lit!("dk"), v_toDataKeys.clone()).map(|_| V::Null)?;
                    if ((strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("down"))) && truthy(&compare("ge", &arith("sub", &member_lit(&v_toDataKeys, "size")?, &member_lit(&v_fromDataKeys, "size")?)?, &n(1.0_f64))?)) {
                        v_t_40 = member_lit(&v_intentKeys, "isParent")?;
                        if ((truthy(&v_t_40)) || (truthy(&member_lit(&v_intentKeys, "willBeParent")?))) {
                            return Ok(V::Undef);
                        } else if (truthy(&member_lit(&v_intentKeys, "wasBeforeRelative")?)) {
                            v_port_41 = adapters::lib_method("immutable.update", &[member_lit(&v_scope_4, "dk")?, member_lit(&v_fromDataKeys, "size")?, proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_354, vec![], "")], "dk.update")?;
                            let _ = put(&v_scope_4, &crate::lit!("dk"), v_port_41.clone()).map(|_| V::Null)?;
                        }
                    }
                    v_port_43 = adapters::port("immutable.List", &[arr(vec![])], "List")?;
                    v_field_44 = proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_355, vec![v_fromDataKeys.clone(), v_fromIndex.clone(), v_toIndex.clone(), v_scope_4.clone()], "updater");
                    v_called_42 = call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_port_43.clone()), ("scopes", arr(vec![crate::lit!("value"), crate::lit!("internal")])), ("type", crate::lit!("update")), ("updater", v_field_44.clone())])], "onChange")?;
                    v_called_45 = call_text(&v_done, &[member_lit(&v_scope_4, "dk")?, v_toIndex.clone()], "done")?;
                    return Ok(V::Undef);
                }
            } else if truthy(&{ let t = V::Bool(truthy(&v_toIsDroppable)); if truthy(&t) { { let t = { let t = { let t = V::Bool(strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("down"))); if truthy(&t) { t } else { V::Bool(strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("up"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("same"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("switch"))) } } } else { t } }) {
                v_t_47 = member_lit(&v_intentKeys, "isParent")?;
                v_t_49 = (if (truthy(&v_t_47)) { V::Bool(!strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("up"))) } else { v_t_47.clone() });
                if !(truthy(&v_t_49)) {
                    v_t_48 = V::Bool(!strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("up")));
                    v_t_49 = (if truthy(&v_t_48) { member_lit(&v_intent, "edgeY")? } else { v_t_48.clone() });
                }
                v_t_52 = v_t_49.clone();
                if !(truthy(&v_t_52)) {
                    v_t_50 = not(&V::Bool(truthy(&v_fromIsDroppable)));
                    v_t_51 = (if truthy(&v_t_50) { member_lit(&v_intent, "edgeX")? } else { v_t_50.clone() });
                    v_t_52 = (if (truthy(&v_t_51)) { V::Bool(!strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("up"))) } else { v_t_51.clone() });
                }
                if (truthy(&v_t_52)) {
                    return Ok(V::Undef);
                } else {
                    v_setter = proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356, vec![v_onChange.clone(), v_toDataKeys.clone(), v_toIndex.clone(), v_intent.clone(), v_intentKeys.clone(), v_fromDataKeys.clone(), v_toListKey.clone(), v_debug.clone(), v_fromIndex.clone(), v_done.clone(), v_scope_4.clone()], "setter");
                    v_doMerge_46 = V::Undef;
                    if (truthy(&(V::Bool(strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("up"))))) && (truthy(&member_lit(&v_intentKeys, "isParent")?))) {
                        if (!(truthy(&member_lit(&v_intent, "edgeY")?)) && !(truthy(&member_lit(&v_intent, "edgeX")?))) {
                            return Ok(V::Undef);
                        } else {
                            if (truthy(&member_lit(&v_intent, "edgeX")?)) {
                                if (strict_eq(&member_lit(&v_intent, "edgeX")?, &crate::lit!("right"))) {
                                    v_doMerge_46 = crate::lit!("next");
                                } else if (strict_eq(&member_lit(&v_intent, "edgeX")?, &crate::lit!("left"))) {
                                    v_doMerge_46 = crate::lit!("prev");
                                }
                            } else if (truthy(&member_lit(&v_intent, "edgeY")?)) {
                                if (strict_eq(&member_lit(&v_intent, "edgeY")?, &crate::lit!("bottom"))) {
                                    v_doMerge_46 = crate::lit!("next");
                                } else if (strict_eq(&member_lit(&v_intent, "edgeY")?, &crate::lit!("top"))) {
                                    v_doMerge_46 = crate::lit!("prev");
                                }
                            }
                            if !(truthy(&v_doMerge_46)) {
                                return Ok(V::Undef);
                            } else if (truthy(&v_doMerge_46)) {
                                v_ts = (method_call(&format_time(&(time_now()?), &crate::lit!("iso"))?, &crate::lit!("getTime"), &[], false, false, "")?);
                                if ((!strict_eq(&member_lit(&member_lit(&v_lastMergeTag, "current")?, "merge")?, &v_doMerge_46)) || (!strict_eq(&member_lit(&member_lit(&v_lastMergeTag, "current")?, "id")?, &v_toId))) {
                                    v_called_57 = method_call(&(adapters::port("js.global.window", &[], "")?), &crate::lit!("clearTimeout"), &[member_lit(&member_lit(&v_lastMergeTag, "current")?, "timer")?], false, false, "window.clearTimeout")?;
                                    v_obj_58 = member_lit(&v_lastMergeTag, "current")?;
                                    let _ = put(&v_obj_58, &crate::lit!("time"), v_ts.clone()).map(|_| V::Null)?;
                                    v_obj_59 = member_lit(&v_lastMergeTag, "current")?;
                                    let _ = put(&v_obj_59, &crate::lit!("merge"), v_doMerge_46.clone()).map(|_| V::Null)?;
                                    v_obj_60 = member_lit(&v_lastMergeTag, "current")?;
                                    let _ = put(&v_obj_60, &crate::lit!("id"), v_toId.clone()).map(|_| V::Null)?;
                                    return Ok(V::Undef);
                                } else {
                                    v_sinceLastMerge = arith("sub", &v_ts, &member_lit(&member_lit(&v_lastMergeTag, "current")?, "time")?)?;
                                    if (match (&v_sinceLastMerge,) { (V::Num(scalar_0),) => ((*scalar_0) > 450.0_f64), _ => truthy(&compare("gt", &v_sinceLastMerge, &n(450.0_f64))?) }) {
                                        v_called_62 = method_call(&(adapters::port("js.global.window", &[], "")?), &crate::lit!("clearTimeout"), &[member_lit(&member_lit(&v_lastMergeTag, "current")?, "timer")?], false, false, "window.clearTimeout")?;
                                        v_obj_63 = member_lit(&v_lastMergeTag, "current")?;
                                        let _ = put(&v_obj_63, &crate::lit!("time"), n(0.0_f64)).map(|_| V::Null)?;
                                        v_called_64 = call_text(&v_setter, &[v_doMerge_46.clone()], "setter")?;
                                        return Ok(V::Undef);
                                    } else if !(truthy(&member_lit(&member_lit(&v_lastMergeTag, "current")?, "timer")?)) {
                                        v_obj_65 = member_lit(&v_lastMergeTag, "current")?;
                                        v_called_67 = method_call(&(adapters::port("js.global.window", &[], "")?), &crate::lit!("setTimeout"), &[proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_357, vec![v_setter.clone(), v_doMerge_46.clone()], ""), n(450.0_f64)], false, false, "window.setTimeout")?;
                                        let _ = put(&v_obj_65, &crate::lit!("timer"), v_called_67.clone()).map(|_| V::Null)?;
                                        return Ok(V::Undef);
                                    } else {
                                        return Ok(V::Undef);
                                    }
                                }
                            } else {
                                return Ok(V::Undef);
                            }
                        }
                    } else {
                        v_called_68 = call_text(&v_setter, &[V::Undef], "setter")?;
                        return Ok(V::Undef);
                    }
                }
            } else {
                return Ok(V::Undef);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}


#[inline]
fn native_p_DragDropArea_DragDropAreaBase_lambda_180_lambda_289(a0: bool) -> bool {
    (!a0)
}
/// DragDropArea_DragDropAreaBase_lambda_180_lambda_289 (packages/material-dnd/src/Widgets/DragDropArea/DragDropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:76#DragDropArea_DragDropAreaBase_lambda_180_lambda_289
pub fn p_DragDropArea_DragDropAreaBase_lambda_180_lambda_289(bound: &[V], args: &[V]) -> R {
    if bound.is_empty() {
        if let Some(out) = (|| -> Option<bool> {
        let a0: bool = match args.get(0)? { V::Bool(v) => *v, _ => return None };
        Some(native_p_DragDropArea_DragDropAreaBase_lambda_180_lambda_289(a0))
        })() { return Ok(V::Bool(out)); }
    }
    let v_o = args.get(0).unwrap_or(&V::Undef);
    return Ok(not(&V::Bool(truthy(v_o))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}


#[inline]
fn native_p_DropArea_DropAreaBase_lambda_183_lambda_290(a0: bool) -> bool {
    (!a0)
}
/// DropArea_DropAreaBase_lambda_183_lambda_290 (packages/material-dnd/src/Widgets/DropArea/DropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:71#DropArea_DropAreaBase_lambda_183_lambda_290
pub fn p_DropArea_DropAreaBase_lambda_183_lambda_290(bound: &[V], args: &[V]) -> R {
    if bound.is_empty() {
        if let Some(out) = (|| -> Option<bool> {
        let a0: bool = match args.get(0)? { V::Bool(v) => *v, _ => return None };
        Some(native_p_DropArea_DropAreaBase_lambda_183_lambda_290(a0))
        })() { return Ok(V::Bool(out)); }
    }
    let v_o = args.get(0).unwrap_or(&V::Undef);
    return Ok(not(&V::Bool(truthy(v_o))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_354 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:108#useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_354
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_354(bound: &[V], args: &[V]) -> R {
    let v_toIndexRelativeFirst = args.get(0).unwrap_or(&V::Undef);
    return Ok((if (type_is(v_toIndexRelativeFirst, "number")) { (match (v_toIndexRelativeFirst,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", v_toIndexRelativeFirst, &n(1.0_f64))? }) } else { (*v_toIndexRelativeFirst).clone() }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_355 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:122#useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_355
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_355(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_fromDataKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_fromIndex = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_toIndex = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_scope_4 = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_check_1: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_internal: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_value = (member_lit(&v_arg_0, "value")?);
    v_part_3 = member_lit(&v_arg_0, "internal")?;
    if matches!(v_part_3, V::Undef) {
        v_part_3 = (adapters::port("immutable.Map", &[], "Map")?);
    }
    v_internal = v_part_3.clone();
    v_value = (p_moveDraggedValue_moveDraggedValue(&[], &[v_value.clone(), v_fromDataKeys.clone(), v_fromIndex.clone(), member_lit(&v_scope_4, "dk")?, v_toIndex.clone()])?);
    v_port_7 = adapters::lib_method("immutable.splice", &[(p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), v_fromDataKeys.clone()])?), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?;
    v_port_9 = adapters::lib_method("immutable.splice", &[(p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), member_lit(&v_scope_4, "dk")?])?), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?;
    v_internal = (p_moveDraggedValue_moveDraggedValue(&[], &[v_internal.clone(), v_port_7.clone(), v_fromIndex.clone(), v_port_9.clone(), v_toIndex.clone()])?);
    return Ok(obj_lit(vec![("value", v_value.clone()), ("internal", v_internal.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:163#useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_doMerge: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_toDataKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_toIndex = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_intent = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_intentKeys = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_fromDataKeys = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 5) };
    let mut v_toListKey = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 6) };
    let mut v_debug = if bound.is_empty() { arg(args, 8) } else { bound_arg(bound, 7) };
    let mut v_fromIndex = if bound.is_empty() { arg(args, 9) } else { bound_arg(bound, 8) };
    let mut v_done = if bound.is_empty() { arg(args, 10) } else { bound_arg(bound, 9) };
    let mut v_scope_4 = if bound.is_empty() { arg(args, 11) } else { bound_arg(bound, 10) };
    let mut v_port_2: V = V::Undef;
    let mut v_field_3: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_port_2 = adapters::port("immutable.List", &[arr(vec![])], "List")?;
    v_field_3 = proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382, vec![v_toDataKeys.clone(), v_toIndex.clone(), v_intent.clone(), v_intentKeys.clone(), v_fromDataKeys.clone(), v_doMerge.clone(), v_toListKey.clone(), v_debug.clone(), v_fromIndex.clone(), v_done.clone(), v_scope_4.clone()], "updater");
    v_called_1 = call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_port_2.clone()), ("scopes", arr(vec![crate::lit!("value"), crate::lit!("internal")])), ("type", crate::lit!("update")), ("updater", v_field_3.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_357 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:274#useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_357
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_357(bound: &[V], args: &[V]) -> R {
    let mut v_setter = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_doMerge = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setter, &[v_doMerge.clone()], "setter")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:170#useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_toDataKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_toIndex = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_intent = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_intentKeys = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_fromDataKeys = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_doMerge = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 5) };
    let mut v_toListKey = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 6) };
    let mut v_debug = if bound.is_empty() { arg(args, 8) } else { bound_arg(bound, 7) };
    let mut v_fromIndex = if bound.is_empty() { arg(args, 9) } else { bound_arg(bound, 8) };
    let mut v_done = if bound.is_empty() { arg(args, 10) } else { bound_arg(bound, 9) };
    let mut v_scope_4 = if bound.is_empty() { arg(args, 11) } else { bound_arg(bound, 10) };
    let mut v_check_1: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_internal: V = V::Undef;
    let mut v_dk_5: V = V::Undef;
    let mut v_orgTks: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_ti: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_called_29: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_value = (member_lit(&v_arg_0, "value")?);
    v_part_3 = member_lit(&v_arg_0, "internal")?;
    if matches!(v_part_3, V::Undef) {
        v_part_3 = (adapters::port("immutable.Map", &[], "Map")?);
    }
    v_internal = v_part_3.clone();
    v_dk_5 = v_toDataKeys.clone();
    v_orgTks = (p_addNestKey_addNestKey(&[], &[crate::lit!("list"), (adapters::lib_method("immutable.push", &[v_toDataKeys.clone(), v_toIndex.clone()], "toDataKeys.push")?)])?);
    if ((strict_eq(&member_lit(&v_intent, "posQuarter")?, &crate::lit!("top-left"))) || (strict_eq(&member_lit(&v_intent, "posQuarter")?, &crate::lit!("top-right")))) {
        v_t_10 = n(0.0_f64);
    } else {
        v_port_8 = adapters::lib_method("immutable.getIn", &[v_value.clone(), v_orgTks.clone()], "value.getIn")?;
        v_t_9 = (if ((strict_eq(&v_port_8, &V::Null)) || matches!(v_port_8, V::Undef)) { V::Undef } else { member_lit(&v_port_8, "size")? });
        v_t_10 = (if (truthy(&v_t_9)) { v_t_9.clone() } else { n(0.0_f64) });
    }
    v_ti = v_t_10.clone();
    if (truthy(&({ let t = V::Bool(strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("same"))); if truthy(&t) { V::Bool(strict_eq(&member_lit(&v_intentKeys, "container")?, &crate::lit!("down"))) } else { t } })) && (truthy(&member_lit(&v_intentKeys, "wasBeforeRelative")?))) {
        v_t_12 = (match (&v_toIndex,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_toIndex, &n(1.0_f64))? });
        v_dk_5 = (adapters::lib_method("immutable.push", &[v_dk_5.clone(), (if (truthy(&v_t_12)) { v_t_12.clone() } else { n(0.0_f64) })], "dk.push")?);
    } else {
        if (truthy(&({ let t = V::Bool(strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("down"))); if truthy(&t) { t } else { V::Bool(strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("switch"))) } })) && (truthy(&member_lit(&v_intentKeys, "wasBeforeRelative")?))) {
            v_dk_5 = (adapters::lib_method("immutable.update", &[v_dk_5.clone(), member_lit(&v_fromDataKeys, "size")?, proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382_lambda_400, vec![], "")], "dk.update")?);
            v_dk_5 = (adapters::lib_method("immutable.push", &[v_dk_5.clone(), v_toIndex.clone()], "dk.push")?);
        } else if (truthy(&v_doMerge)) {
            if (strict_eq(&v_doMerge, &crate::lit!("next"))) {
                v_ti = add(&v_toIndex, &n(1.0_f64))?;
            } else if (strict_eq(&v_doMerge, &crate::lit!("prev"))) {
                v_ti = v_toIndex.clone();
            } else {
                return Err((adapters::port("js.new.Error", &[add(&crate::lit!("merge not implemented: "), &(adapters::port("js.JSON.stringify", &[v_doMerge.clone()], "JSON.stringify")?))?], "")?));
            }
        } else {
            v_dk_5 = (adapters::lib_method("immutable.push", &[v_dk_5.clone(), v_toIndex.clone()], "dk.push")?);
        }
    }
    if !(truthy(&v_doMerge)) {
        if (truthy(&v_toListKey)) {
            v_dk_5 = (adapters::lib_method("immutable.push", &[v_dk_5.clone(), v_toListKey.clone()], "dk.push")?);
        }
    }
    if (truthy(&v_debug)) {
        v_port_21 = adapters::lib_method("immutable.toJS", &[v_dk_5.clone()], "dk.toJS")?;
        v_port_22 = adapters::port("js.console.log", &[crate::lit!("doMerge,dk,ti,toIndex"), v_doMerge.clone(), v_port_21.clone(), v_ti.clone(), v_toIndex.clone()], "console.log")?;
    }
    v_value = (p_moveDraggedValue_moveDraggedValue(&[], &[v_value.clone(), v_fromDataKeys.clone(), v_fromIndex.clone(), v_dk_5.clone(), v_ti.clone()])?);
    v_port_25 = adapters::lib_method("immutable.splice", &[(p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), v_fromDataKeys.clone()])?), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?;
    v_port_27 = adapters::lib_method("immutable.splice", &[(p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), v_dk_5.clone()])?), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?;
    v_internal = (p_moveDraggedValue_moveDraggedValue(&[], &[v_internal.clone(), v_port_25.clone(), v_fromIndex.clone(), v_port_27.clone(), v_ti.clone()])?);
    v_called_29 = call_text(&v_done, &[v_dk_5.clone(), v_ti.clone()], "done")?;
    return Ok(obj_lit(vec![("value", v_value.clone()), ("internal", v_internal.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}


#[inline]
fn native_p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382_lambda_400(a0: f64) -> f64 {
    (a0 - 1.0_f64)
}
/// useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382_lambda_400 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:183#useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382_lambda_400
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382_lambda_400(bound: &[V], args: &[V]) -> R {
    if bound.is_empty() {
        if let Some(out) = (|| -> Option<f64> {
        let a0: f64 = match args.get(0)? { V::Num(v) => *v, _ => return None };
        Some(native_p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382_lambda_400(a0))
        })() { return Ok(V::Num(out)); }
    }
    let v_toIndexRelativeFirst = args.get(0).unwrap_or(&V::Undef);
    return Ok((match (v_toIndexRelativeFirst,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", v_toIndexRelativeFirst, &n(1.0_f64))? }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "DndBlocksRenderer_DndBlocksRendererBase" => Some((p_DndBlocksRenderer_DndBlocksRendererBase as ProcFn, &["arg_0"])),
        "DndBlocksRenderer_DndBlocksRenderer_value" => Some((p_DndBlocksRenderer_DndBlocksRenderer_value as ProcFn, &[])),
        "matchBlock_matchBlock" => Some((p_matchBlock_matchBlock as ProcFn, &["blocks", "val"])),
        "DndListRenderer_DndListRendererBase" => Some((p_DndListRenderer_DndListRendererBase as ProcFn, &["arg_0"])),
        "DndListRenderer_DndListRenderer_value" => Some((p_DndListRenderer_DndListRenderer_value as ProcFn, &[])),
        "DragDropBlockProvider_DragDropBlockContext_value" => Some((p_DragDropBlockProvider_DragDropBlockContext_value as ProcFn, &[])),
        "DragDropBlockProvider_useBlocks" => Some((p_DragDropBlockProvider_useBlocks as ProcFn, &[])),
        "DragDropBlockProvider_DragDropBlockProvider" => Some((p_DragDropBlockProvider_DragDropBlockProvider as ProcFn, &["arg_0"])),
        "DragDropBlockSelector_DragDropBlockSelector" => Some((p_DragDropBlockSelector_DragDropBlockSelector as ProcFn, &["arg_0"])),
        "handleMouseMoveInDraggable_handleMouseMoveInDraggable" => Some((p_handleMouseMoveInDraggable_handleMouseMoveInDraggable as ProcFn, &["noDragOnNodes", "canDrag", "setDisableDrag"])),
        "injectBlock_injectBlock" => Some((p_injectBlock_injectBlock as ProcFn, &["Component"])),
        "useOnDirectedMove_useOnDirectedMove" => Some((p_useOnDirectedMove_useOnDirectedMove as ProcFn, &["onIntent", "onChange", "debug"])),
        "DragDropArea_DragDropAreaBase" => Some((p_DragDropArea_DragDropAreaBase as ProcFn, &["arg_0"])),
        "DragDropArea_DragDropArea_value" => Some((p_DragDropArea_DragDropArea_value as ProcFn, &[])),
        "DropArea_DropAreaBase" => Some((p_DropArea_DropAreaBase as ProcFn, &["arg_0"])),
        "DropArea_DropArea_value" => Some((p_DropArea_DropArea_value as ProcFn, &[])),
        "SortableList_SortableListBase" => Some((p_SortableList_SortableListBase as ProcFn, &["arg_0"])),
        "SortableList_SortableList_value" => Some((p_SortableList_SortableList_value as ProcFn, &[])),
        "AreaRenderer_AreaRendererBase" => Some((p_AreaRenderer_AreaRendererBase as ProcFn, &["arg_0"])),
        "AreaRenderer_AreaRenderer_value" => Some((p_AreaRenderer_AreaRenderer_value as ProcFn, &[])),
        "SortableListItem_SortableListItemBase" => Some((p_SortableListItem_SortableListItemBase as ProcFn, &["arg_0"])),
        "SortableListItem_SortableListItem_value" => Some((p_SortableListItem_SortableListItem_value as ProcFn, &[])),
        "DndBlocksRenderer_DndBlocksRendererBase_lambda_171" => Some((p_DndBlocksRenderer_DndBlocksRendererBase_lambda_171 as ProcFn, &["value", "storeKeys", "blocks"])),
        "DndListRenderer_DndListRendererBase_lambda_172" => Some((p_DndListRenderer_DndListRendererBase_lambda_172 as ProcFn, &["val", "j", "storeKeys", "value", "idKey", "Item", "scoped", "itemType", "itemsSchema", "parentSchema", "onChange", "required"])),
        "DragDropBlockProvider_DragDropBlockProvider_lambda_173" => Some((p_DragDropBlockProvider_DragDropBlockProvider_lambda_173 as ProcFn, &["blocks"])),
        "DragDropBlockSelector_DragDropBlockSelector_lambda_174" => Some((p_DragDropBlockSelector_DragDropBlockSelector_lambda_174 as ProcFn, &["onSelect", "blocks", "blockId"])),
        "handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_175" => Some((p_handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_175 as ProcFn, &["e", "noDragOnNodes", "canDrag", "setDisableDrag"])),
        "injectBlock_injectBlock_lambda_176" => Some((p_injectBlock_injectBlock_lambda_176 as ProcFn, &["p", "Component"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_177" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_177 as ProcFn, &["onIntent", "lastMergeTag", "debug", "onChange"])),
        "DragDropArea_DragDropAreaBase_lambda_178" => Some((p_DragDropArea_DragDropAreaBase_lambda_178 as ProcFn, &["setShowSelector"])),
        "DragDropArea_DragDropAreaBase_lambda_179" => Some((p_DragDropArea_DragDropAreaBase_lambda_179 as ProcFn, &["block", "onChange", "storeKeysList"])),
        "DragDropArea_DragDropAreaBase_lambda_180" => Some((p_DragDropArea_DragDropAreaBase_lambda_180 as ProcFn, &["setShowSelector"])),
        "DropArea_DropAreaBase_lambda_181" => Some((p_DropArea_DropAreaBase_lambda_181 as ProcFn, &["setShowSelector"])),
        "DropArea_DropAreaBase_lambda_182" => Some((p_DropArea_DropAreaBase_lambda_182 as ProcFn, &["block", "onChange", "storeKeys"])),
        "DropArea_DropAreaBase_lambda_183" => Some((p_DropArea_DropAreaBase_lambda_183 as ProcFn, &["setShowSelector"])),
        "SortableList_SortableListBase_lambda_184" => Some((p_SortableList_SortableListBase_lambda_184 as ProcFn, &["onChange", "storeKeys", "idKey"])),
        "AreaRenderer_AreaRendererBase_lambda_185" => Some((p_AreaRenderer_AreaRendererBase_lambda_185 as ProcFn, &["type", "id", "storeKeys", "listKey", "isDroppable", "index"])),
        "AreaRenderer_AreaRendererBase_lambda_186" => Some((p_AreaRenderer_AreaRendererBase_lambda_186 as ProcFn, &["e", "setDisableDrag"])),
        "AreaRenderer_AreaRendererBase_lambda_187" => Some((p_AreaRenderer_AreaRendererBase_lambda_187 as ProcFn, &["onChange", "storeKeys", "schema", "required"])),
        "SortableListItem_SortableListItemBase_lambda_188" => Some((p_SortableListItem_SortableListItemBase_lambda_188 as ProcFn, &["itemType", "id", "dataKeys", "index"])),
        "SortableListItem_SortableListItemBase_lambda_189" => Some((p_SortableListItem_SortableListItemBase_lambda_189 as ProcFn, &["e", "setDisableDrag"])),
        "SortableListItem_SortableListItemBase_lambda_190" => Some((p_SortableListItem_SortableListItemBase_lambda_190 as ProcFn, &["onChange", "storeKeys", "schema", "required"])),
        "DndBlocksRenderer_DndBlocksRendererBase_lambda_171_lambda_285" => Some((p_DndBlocksRenderer_DndBlocksRendererBase_lambda_171_lambda_285 as ProcFn, &["val", "storeKeys", "blocks"])),
        "DragDropBlockProvider_DragDropBlockProvider_lambda_173_lambda_286" => Some((p_DragDropBlockProvider_DragDropBlockProvider_lambda_173_lambda_286 as ProcFn, &["allBlocks", "block"])),
        "injectBlock_injectBlock_lambda_176_lambda_287" => Some((p_injectBlock_injectBlock_lambda_176_lambda_287 as ProcFn, &["val", "storeKeys", "blocks"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288 as ProcFn, &["arg_0", "intent", "rawIntentKeys", "done", "lastMergeTag", "debug", "onChange"])),
        "DragDropArea_DragDropAreaBase_lambda_180_lambda_289" => Some((p_DragDropArea_DragDropAreaBase_lambda_180_lambda_289 as ProcFn, &["o"])),
        "DropArea_DropAreaBase_lambda_183_lambda_290" => Some((p_DropArea_DropAreaBase_lambda_183_lambda_290 as ProcFn, &["o"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_354" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_354 as ProcFn, &["toIndexRelativeFirst"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_355" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_355 as ProcFn, &["arg_0", "fromDataKeys", "fromIndex", "toIndex", "scope_4"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356 as ProcFn, &["doMerge", "onChange", "toDataKeys", "toIndex", "intent", "intentKeys", "fromDataKeys", "toListKey", "debug", "fromIndex", "done", "scope_4"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_357" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_357 as ProcFn, &["setter", "doMerge"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382 as ProcFn, &["arg_0", "toDataKeys", "toIndex", "intent", "intentKeys", "fromDataKeys", "doMerge", "toListKey", "debug", "fromIndex", "done", "scope_4"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382_lambda_400" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382_lambda_400 as ProcFn, &["toIndexRelativeFirst"])),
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
