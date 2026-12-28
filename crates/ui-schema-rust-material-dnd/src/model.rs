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
    let mut v_part_2: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_internalValue: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_Item: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_listSchema: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_check_10: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_blocks: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_matched: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_acc_15: V = V::Undef;
    let mut v_i_14: V = V::Undef;
    let mut v_info: V = V::Undef;
    let mut v_j: V = V::Undef;
    let mut v_ret_17: V = V::Undef;
    let mut v_check_18: V = V::Undef;
    let mut v_part_19: V = V::Undef;
    let mut v_block: V = V::Undef;
    let mut v_part_20: V = V::Undef;
    let mut v_id: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("internalValue"))?;
    v_internalValue = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("Item"))?;
    v_Item = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("listSchema"))?;
    v_listSchema = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_8.clone();
    v_r_9 = p_DragDropBlockProvider_useBlocks(&[], &[])?;
    v_check_10 = destructure(&v_r_9, &crate::lit!("blocks"), &V::Null)?;
    v_part_11 = member(&v_r_9, &crate::lit!("blocks"))?;
    v_blocks = v_part_11.clone();
    v_port_12 = adapters::port("react.useMemo", &[proc_value(p_DndBlocksRenderer_DndBlocksRendererBase_lambda_171, vec![v_value.clone(), v_storeKeys.clone(), v_blocks.clone()], ""), arr(vec![v_blocks.clone(), v_value.clone(), v_storeKeys.clone()])], "React.useMemo")?;
    v_matched = v_port_12.clone();
    v_port_13 = adapters::port("framework.fragment", &[], "")?;
    if truthy(&{ let t = { let t = not(&V::Bool(strict_eq(&kind_of(&v_matched), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_matched, &crate::lit!("map"))?), &crate::lit!("function")))) } else { t } }; if truthy(&t) { not(&{ let t = V::Bool(strict_eq(&v_matched, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_matched) } }) } else { t } }) {
        v_port_16 = adapters::port("js.new.TypeError", &[crate::lit!("matched?.map is not a function")], "matched?.map")?;
        return Err(v_port_16.clone());
    } else {
        v_acc_15 = (if truthy(&V::Bool(strict_eq(&v_matched, &V::Null))) { V::Null } else { arr(vec![]) });
        v_i_14 = n(1.0_f64);
        while truthy(&compare("le", &v_i_14, &count(&coalesce(&v_matched, &arr(vec![])))?)?) {
            v_info = at(&v_matched, &v_i_14)?;
            v_j = (match (&v_i_14,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_i_14, &n(1.0_f64))? });
            v_ret_17 = V::Null;
            if truthy(&V::Bool(true)) {
                if truthy(&{ let t = not(&V::Bool(truthy(&v_info))); if truthy(&t) { t } else { not(&V::Bool(truthy(&member(&v_info, &crate::lit!("block"))?))) } }) {
                    v_ret_17 = V::Null;
                } else {
                    v_check_18 = destructure(&v_info, &crate::lit!("block"), &crate::lit!("info"))?;
                    v_part_19 = member(&v_info, &crate::lit!("block"))?;
                    v_block = v_part_19.clone();
                    v_part_20 = member(&v_info, &crate::lit!("id"))?;
                    v_id = v_part_20.clone();
                    v_port_21 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_j.clone()], "storeKeys.push")?;
                    v_port_22 = adapters::port("framework.element", &[v_Item.clone(), obj(vec![("key", v_id.clone()), ("id", v_id.clone()), ("index", v_j.clone()), ("isLast", compare("ge", &v_j, &arith("sub", &length_of(&v_matched), &n(1.0_f64))?)?), ("isFirst", V::Bool(strict_eq(&v_j, &n(0.0_f64)))), ("storeKeys", v_port_21.clone()), ("listSchema", v_listSchema.clone()), ("block", v_block.clone()), ("onChange", v_onChange.clone()), ("required", v_required.clone())])], "")?;
                    v_ret_17 = v_port_22.clone();
                }
            }
            v_acc_15 = append(&v_acc_15, &[v_ret_17.clone()])?;
            v_i_14 = add(&v_i_14, &n(1.0_f64))?;
        }
        v_port_23 = adapters::port("framework.element", &[v_port_13.clone(), V::Null, v_acc_15.clone()], "")?;
        return Ok(v_port_23.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndBlocksRenderer (made once)
/// @origin @ui-schema/material-dnd@0.0.0/DndBlocksRenderer/DndBlocksRenderer.tsx:80#DndBlocksRenderer (made once)
pub fn p_DndBlocksRenderer_DndBlocksRenderer_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("DndBlocksRenderer_DndBlocksRenderer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("DndBlocksRenderer_DndBlocksRenderer_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_DndBlocksRenderer_DndBlocksRendererBase, vec![], "DndBlocksRendererBase"), p_DndBlocksRenderer_DndBlocksRendererBase as ProcFn)])?;
        v_r_2 = p_extractValue_extractValue(&[], &[v_r_1.clone()])?;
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
    let mut v_part_5: V = V::Undef;
    let mut v_idKey: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_typeKey: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    v_block = V::Undef;
    v_keys_1 = keys_in(v_blocks)?;
    v_i_2 = n(1.0_f64);
    while truthy(&compare("le", &v_i_2, &count(&v_keys_1)?)?) {
        v_blockId = at(&v_keys_1, &v_i_2)?;
        v_obj_3 = member(v_blocks, &v_blockId)?;
        v_check_4 = destructure(&v_obj_3, &crate::lit!("idKey"), &crate::lit!("blocks[blockId]"))?;
        v_part_5 = member(&v_obj_3, &crate::lit!("idKey"))?;
        v_idKey = v_part_5.clone();
        v_part_6 = member(&v_obj_3, &crate::lit!("typeKey"))?;
        v_typeKey = v_part_6.clone();
        v_port_7 = adapters::port("immutable.has", &[(*v_val).clone(), v_typeKey.clone()], "val.has")?;
        v_t_9 = v_port_7.clone();
        if truthy(&V::Bool(truthy(&v_t_9))) {
            v_port_8 = adapters::port("immutable.has", &[(*v_val).clone(), v_idKey.clone()], "val.has")?;
            v_t_9 = v_port_8.clone();
        }
        v_t_11 = v_t_9.clone();
        if truthy(&V::Bool(truthy(&v_t_11))) {
            v_port_10 = adapters::port("immutable.get", &[(*v_val).clone(), v_typeKey.clone()], "val.get")?;
            v_t_11 = V::Bool(strict_eq(&v_port_10, &v_blockId));
        }
        if truthy(&V::Bool(truthy(&v_t_11))) {
            v_block = member(v_blocks, &v_blockId)?;
        } else {
            v_i_2 = add(&v_i_2, &n(1.0_f64))?;
            continue;
        }
        break;
    }
    if truthy(&not(&V::Bool(truthy(&v_block)))) {
        return Ok(V::Undef);
    } else {
        v_port_12 = adapters::port("immutable.get", &[(*v_val).clone(), member(&v_block, &crate::lit!("idKey"))?], "val.get")?;
        return Ok(obj(vec![("block", v_block.clone()), ("id", v_port_12.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndListRendererBase (packages/material-dnd/src/DndListRenderer/DndListRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DndListRenderer/DndListRenderer.tsx:42#DndListRendererBase
pub fn p_DndListRenderer_DndListRendererBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_idKey: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_scoped: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_internalValue: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_Item: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_parentSchema: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_itemsSchema: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_itemType: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_opt_15: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_opt_17: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("idKey"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("idKey"))?;
    v_idKey = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("scoped"))?;
    v_scoped = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("internalValue"))?;
    v_internalValue = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("Item"))?;
    v_Item = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("parentSchema"))?;
    v_parentSchema = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("itemsSchema"))?;
    v_itemsSchema = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("itemType"))?;
    v_itemType = v_part_12.clone();
    v_port_13 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
    if truthy(&not(&V::Bool(truthy(&v_port_13)))) {
        return Ok(V::Null);
    } else {
        if truthy(&{ let t = V::Bool(strict_eq(&v_value, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_value) } }) {
            v_opt_15 = V::Undef;
        } else {
            v_port_14 = adapters::port("immutable.map", &[v_value.clone(), proc_value(p_DndListRenderer_DndListRendererBase_lambda_172, vec![v_storeKeys.clone(), v_value.clone(), v_idKey.clone(), v_Item.clone(), v_scoped.clone(), v_itemType.clone(), v_itemsSchema.clone(), v_parentSchema.clone(), v_onChange.clone(), v_required.clone()], "")], "value?.map")?;
            v_opt_15 = v_port_14.clone();
        }
        if truthy(&{ let t = V::Bool(strict_eq(&v_value, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_value) } }) {
            v_opt_17 = V::Undef;
        } else {
            v_port_16 = adapters::port("immutable.valueSeq", &[v_opt_15.clone()], "")?;
            v_opt_17 = v_port_16.clone();
        }
        return Ok((if truthy(&V::Bool(truthy(&v_opt_17))) { v_opt_17.clone() } else { V::Null }));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndListRenderer (made once)
/// @origin @ui-schema/material-dnd@0.0.0/DndListRenderer/DndListRenderer.tsx:90#DndListRenderer (made once)
pub fn p_DndListRenderer_DndListRenderer_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("DndListRenderer_DndListRenderer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("DndListRenderer_DndListRenderer_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_DndListRenderer_DndListRendererBase, vec![], "DndListRendererBase"), p_DndListRenderer_DndListRendererBase as ProcFn)])?;
        v_r_2 = p_extractValue_extractValue(&[], &[v_r_1.clone()])?;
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
    let mut v_value_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_value_1 = p_DragDropBlockProvider_DragDropBlockContext_value(&[], &[])?;
    v_port_2 = adapters::port("react.useContext", &[v_value_1.clone()], "React.useContext")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropBlockProvider (packages/material-dnd/src/DragDropBlockProvider/DragDropBlockProvider.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockProvider/DragDropBlockProvider.tsx:30#DragDropBlockProvider
pub fn p_DragDropBlockProvider_DragDropBlockProvider(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_blocks: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_ctx: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("blocks"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("blocks"))?;
    v_blocks = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_3.clone();
    v_port_4 = adapters::port("react.useMemo", &[proc_value(p_DragDropBlockProvider_DragDropBlockProvider_lambda_173, vec![v_blocks.clone()], ""), arr(vec![v_blocks.clone()])], "React.useMemo")?;
    v_ctx = v_port_4.clone();
    v_value_5 = p_DragDropBlockProvider_DragDropBlockContext_value(&[], &[])?;
    v_port_6 = adapters::port("framework.element", &[member(&v_value_5, &crate::lit!("Provider"))?, obj(vec![("value", v_ctx.clone())]), v_children.clone()], "")?;
    return Ok(v_port_6.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropBlockSelector (packages/material-dnd/src/DragDropBlockSelector/DragDropBlockSelector.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockSelector/DragDropBlockSelector.tsx:8#DragDropBlockSelector
pub fn p_DragDropBlockSelector_DragDropBlockSelector(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_onSelect: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_check_4: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_blocks: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_list_8: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_acc_10: V = V::Undef;
    let mut v_i_9: V = V::Undef;
    let mut v_blockId: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_prop_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_r_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("onSelect"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("onSelect"))?;
    v_onSelect = v_part_2.clone();
    v_r_3 = p_DragDropBlockProvider_useBlocks(&[], &[])?;
    v_check_4 = destructure(&v_r_3, &crate::lit!("blocks"), &V::Null)?;
    v_part_5 = member(&v_r_3, &crate::lit!("blocks"))?;
    v_blocks = v_part_5.clone();
    v_port_6 = adapters::port("framework.fragment", &[], "")?;
    v_port_7 = adapters::port("@mui/material/List.value.MuiList", &[], "")?;
    v_list_8 = keys_of(&v_blocks)?;
    if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_list_8), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_list_8, &crate::lit!("map"))?), &crate::lit!("function")))) } else { t } }) {
        v_port_11 = adapters::port("js.new.TypeError", &[crate::lit!("Object.keys(blocks).map is not a function")], "")?;
        return Err(v_port_11.clone());
    } else {
        v_acc_10 = arr(vec![]);
        v_i_9 = n(1.0_f64);
        while truthy(&compare("le", &v_i_9, &count(&coalesce(&v_list_8, &arr(vec![])))?)?) {
            v_blockId = at(&v_list_8, &v_i_9)?;
            v_port_12 = adapters::port("@mui/material/ListItemButton.value.ListItemButton", &[], "")?;
            v_prop_13 = proc_value(p_DragDropBlockSelector_DragDropBlockSelector_lambda_174, vec![v_onSelect.clone(), v_blocks.clone(), v_blockId.clone()], "");
            v_port_14 = adapters::port("@mui/material/ListItemText.value.ListItemText", &[], "")?;
            v_r_15 = p_beautify_beautifyKey(&[], &[v_blockId.clone(), V::Undef])?;
            v_port_16 = adapters::port("framework.element", &[v_port_14.clone(), obj(vec![("primary", v_r_15.clone())])], "")?;
            v_port_17 = adapters::port("framework.element", &[v_port_12.clone(), obj(vec![("key", v_blockId.clone()), ("dense", V::Bool(true)), ("onClick", v_prop_13.clone())]), v_port_16.clone()], "")?;
            v_acc_10 = append(&v_acc_10, &[v_port_17.clone()])?;
            v_i_9 = add(&v_i_9, &n(1.0_f64))?;
        }
        v_port_18 = adapters::port("framework.element", &[v_port_7.clone(), V::Null, v_acc_10.clone()], "")?;
        v_port_19 = adapters::port("framework.element", &[v_port_6.clone(), V::Null, v_port_18.clone()], "")?;
        return Ok(v_port_19.clone());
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
    let mut v_port_1: V = V::Undef;
    let mut v_lastMergeTag: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_onMove: V = V::Undef;
    v_port_1 = adapters::port("react.useRef", &[obj(vec![("time", n(0.0_f64)), ("timer", V::Undef), ("merge", V::Undef), ("id", V::Undef)])], "React.useRef")?;
    v_lastMergeTag = v_port_1.clone();
    v_port_2 = adapters::port("react.useMemo", &[proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177, vec![(*v_onIntent).clone(), v_lastMergeTag.clone(), (*v_debug).clone(), (*v_onChange).clone()], ""), arr(vec![(*v_onChange).clone(), (*v_onIntent).clone(), v_lastMergeTag.clone(), (*v_debug).clone()])], "React.useMemo")?;
    v_onMove = v_port_2.clone();
    return Ok(obj(vec![("onMove", v_onMove.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropAreaBase (packages/material-dnd/src/Widgets/DragDropArea/DragDropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:21#DragDropAreaBase
pub fn p_DragDropArea_DragDropAreaBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_block: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_5: V = V::Undef;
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
    let mut v_part_14: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_notAddable: V = V::Undef;
    let mut v_Selector: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_storeKeysList: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_t_29: V = V::Undef;
    let mut v_value_30: V = V::Undef;
    let mut v_value_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_t_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_t_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_t_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("binding"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("block"))?;
    v_block = v_part_3.clone();
    v_port_4 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("binding"), crate::lit!("block")])], "")?;
    v_props = v_port_4.clone();
    v_port_5 = or_not_iterable(adapters::port("react.useState", &[V::Bool(false)], "React.useState"))?;
    v_port_6 = adapters::port("js.iterator", &[v_port_5.clone()], "")?;
    v_done_7 = V::Bool(false);
    v_part_8 = V::Undef;
    if truthy(&not(&v_done_7)) {
        v_port_9 = adapters::port("js.next", &[v_port_6.clone()], "")?;
        if truthy(&member(&v_port_9, &crate::lit!("done"))?) {
            v_done_7 = V::Bool(true);
        } else {
            v_part_8 = member(&v_port_9, &crate::lit!("value"))?;
        }
    }
    v_showSelector = v_part_8.clone();
    v_part_10 = V::Undef;
    if truthy(&not(&v_done_7)) {
        v_port_11 = adapters::port("js.next", &[v_port_6.clone()], "")?;
        if truthy(&member(&v_port_11, &crate::lit!("done"))?) {
            v_done_7 = V::Bool(true);
        } else {
            v_part_10 = member(&v_port_11, &crate::lit!("value"))?;
        }
    }
    v_setShowSelector = v_part_10.clone();
    if truthy(&not(&v_done_7)) {
        v_port_12 = adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?;
    }
    v_check_13 = destructure(&v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_14 = member(&v_props, &crate::lit!("schema"))?;
    v_schema = v_part_14.clone();
    v_part_15 = member(&v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_15.clone();
    v_part_16 = member(&v_props, &crate::lit!("onChange"))?;
    v_onChange = v_part_16.clone();
    v_part_17 = member(&v_props, &crate::lit!("required"))?;
    v_required = v_part_17.clone();
    v_port_18 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?;
    v_btnSize = (if truthy(&V::Bool(truthy(&v_port_18))) { v_port_18.clone() } else { crate::lit!("medium") });
    v_port_19 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("notAddable")], "schema.get")?;
    v_notAddable = v_port_19.clone();
    v_Selector = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("DndBlockSelector"))? });
    if truthy(&not(&V::Bool(truthy(&v_block)))) {
        v_port_20 = adapters::port("js.new.Error", &[crate::lit!("Missing `block` in DragDropArea")], "")?;
        return Err(v_port_20.clone());
    } else {
        v_port_21 = adapters::port("immutable.push", &[v_storeKeys.clone(), (if truthy(&{ let t = V::Bool(strict_eq(&v_block, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_block) } }) { V::Undef } else { member(&v_block, &crate::lit!("listKey"))? })], "storeKeys.push")?;
        v_storeKeysList = v_port_21.clone();
        v_port_22 = adapters::port("framework.fragment", &[], "")?;
        v_port_23 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showTitle")])], "schema.getIn")?;
        if truthy(&V::Bool(truthy(&v_port_23))) {
            v_port_24 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
            v_port_25 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?;
            v_port_26 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?;
            v_port_27 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
            v_port_28 = adapters::port("framework.element", &[v_port_24.clone(), obj(vec![("variant", (if truthy(&V::Bool(truthy(&v_port_25))) { v_port_25.clone() } else { crate::lit!("h5") })), ("component", (if truthy(&V::Bool(truthy(&v_port_26))) { v_port_26.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))]), v_port_27.clone()], "")?;
            v_t_29 = v_port_28.clone();
        } else {
            v_t_29 = V::Null;
        }
        v_value_30 = p_DndBlocksRenderer_DndBlocksRenderer_value(&[], &[])?;
        v_value_31 = p_AreaRenderer_AreaRenderer_value(&[], &[])?;
        v_port_32 = adapters::port("framework.element", &[v_value_30.clone(), obj(vec![("listSchema", v_schema.clone()), ("storeKeys", v_storeKeysList.clone()), ("required", v_required.clone()), ("Item", v_value_31.clone())])], "")?;
        if truthy(&V::Bool(truthy(&v_Selector))) {
            v_port_33 = adapters::port("@mui/material/Dialog.value.Dialog", &[], "")?;
            v_port_34 = adapters::port("framework.element", &[v_Selector.clone(), obj(vec![("onSelect", proc_value(p_DragDropArea_DragDropAreaBase_lambda_179, vec![v_onChange.clone(), v_storeKeysList.clone()], ""))])], "")?;
            v_port_35 = adapters::port("framework.element", &[v_port_33.clone(), obj(vec![("open", v_showSelector.clone()), ("onClose", proc_value(p_DragDropArea_DragDropAreaBase_lambda_178, vec![v_setShowSelector.clone()], ""))]), v_port_34.clone()], "")?;
            v_t_36 = v_port_35.clone();
        } else {
            v_t_36 = V::Null;
        }
        v_port_37 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_port_38 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
        v_t_39 = { let t = not(&V::Bool(truthy(&v_port_38))); if truthy(&t) { not(&V::Bool(truthy(&v_notAddable))) } else { t } };
        if truthy(&V::Bool(truthy(&(if truthy(&v_t_39) { v_Selector.clone() } else { v_t_39.clone() })))) {
            v_port_40 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
            v_port_41 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.add-item"))])], "")?;
            v_port_42 = adapters::port("@mui/icons-material/Add.value.Add", &[], "")?;
            v_port_43 = adapters::port("framework.element", &[v_port_42.clone(), obj(vec![("fontSize", crate::lit!("inherit"))])], "")?;
            v_port_44 = adapters::port("framework.element", &[declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), obj(vec![("title", v_port_41.clone())]), v_port_43.clone()], "")?;
            v_port_45 = adapters::port("framework.element", &[v_port_40.clone(), obj(vec![("onClick", proc_value(p_DragDropArea_DragDropAreaBase_lambda_180, vec![v_setShowSelector.clone()], "")), ("size", v_btnSize.clone())]), v_port_44.clone()], "")?;
            v_t_46 = v_port_45.clone();
        } else {
            v_t_46 = V::Null;
        }
        v_port_47 = adapters::port("framework.element", &[v_port_37.clone(), obj(vec![("mt", n(1.0_f64))]), v_t_46.clone()], "")?;
        v_port_48 = adapters::port("framework.element", &[v_port_22.clone(), V::Null, v_t_29.clone(), v_port_32.clone(), v_t_36.clone(), v_port_47.clone()], "")?;
        return Ok(v_port_48.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropArea (made once)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:86#DragDropArea (made once)
pub fn p_DragDropArea_DragDropArea_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("DragDropArea_DragDropArea_value"))?) {
        return Ok(property(&v_app, &crate::lit!("DragDropArea_DragDropArea_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_DragDropArea_DragDropAreaBase, vec![], "DragDropAreaBase"), p_DragDropArea_DragDropAreaBase as ProcFn)])?;
        v_r_2 = p_injectBlock_injectBlock(&[], &[v_r_1.clone()])?;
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
    let mut v_part_2: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_4: V = V::Undef;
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
    let mut v_part_13: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_notAddable: V = V::Undef;
    let mut v_Selector: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_value_27: V = V::Undef;
    let mut v_value_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_t_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_t_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_t_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("binding"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("binding")])], "")?;
    v_props = v_port_3.clone();
    v_port_4 = or_not_iterable(adapters::port("react.useState", &[V::Bool(false)], "React.useState"))?;
    v_port_5 = adapters::port("js.iterator", &[v_port_4.clone()], "")?;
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
    v_showSelector = v_part_7.clone();
    v_part_9 = V::Undef;
    if truthy(&not(&v_done_6)) {
        v_port_10 = adapters::port("js.next", &[v_port_5.clone()], "")?;
        if truthy(&member(&v_port_10, &crate::lit!("done"))?) {
            v_done_6 = V::Bool(true);
        } else {
            v_part_9 = member(&v_port_10, &crate::lit!("value"))?;
        }
    }
    v_setShowSelector = v_part_9.clone();
    if truthy(&not(&v_done_6)) {
        v_port_11 = adapters::port("js.iteratorClose", &[v_port_5.clone()], "")?;
    }
    v_check_12 = destructure(&v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_13 = member(&v_props, &crate::lit!("schema"))?;
    v_schema = v_part_13.clone();
    v_part_14 = member(&v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_14.clone();
    v_part_15 = member(&v_props, &crate::lit!("onChange"))?;
    v_onChange = v_part_15.clone();
    v_part_16 = member(&v_props, &crate::lit!("required"))?;
    v_required = v_part_16.clone();
    v_port_17 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?;
    v_btnSize = (if truthy(&V::Bool(truthy(&v_port_17))) { v_port_17.clone() } else { crate::lit!("medium") });
    v_port_18 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("notAddable")], "schema.get")?;
    v_notAddable = v_port_18.clone();
    v_Selector = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("DndBlockSelector"))? });
    v_port_19 = adapters::port("framework.fragment", &[], "")?;
    v_port_20 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showTitle")])], "schema.getIn")?;
    if truthy(&V::Bool(truthy(&v_port_20))) {
        v_port_21 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
        v_port_22 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?;
        v_port_23 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?;
        v_port_24 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_25 = adapters::port("framework.element", &[v_port_21.clone(), obj(vec![("variant", (if truthy(&V::Bool(truthy(&v_port_22))) { v_port_22.clone() } else { crate::lit!("h5") })), ("component", (if truthy(&V::Bool(truthy(&v_port_23))) { v_port_23.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))]), v_port_24.clone()], "")?;
        v_t_26 = v_port_25.clone();
    } else {
        v_t_26 = V::Null;
    }
    v_value_27 = p_DndBlocksRenderer_DndBlocksRenderer_value(&[], &[])?;
    v_value_28 = p_AreaRenderer_AreaRenderer_value(&[], &[])?;
    v_port_29 = adapters::port("framework.element", &[v_value_27.clone(), obj(vec![("listSchema", v_schema.clone()), ("storeKeys", v_storeKeys.clone()), ("required", v_required.clone()), ("Item", v_value_28.clone())])], "")?;
    if truthy(&V::Bool(truthy(&v_Selector))) {
        v_port_30 = adapters::port("@mui/material/Dialog.value.Dialog", &[], "")?;
        v_port_31 = adapters::port("framework.element", &[v_Selector.clone(), obj(vec![("onSelect", proc_value(p_DropArea_DropAreaBase_lambda_182, vec![v_onChange.clone(), v_storeKeys.clone()], ""))])], "")?;
        v_port_32 = adapters::port("framework.element", &[v_port_30.clone(), obj(vec![("open", v_showSelector.clone()), ("onClose", proc_value(p_DropArea_DropAreaBase_lambda_181, vec![v_setShowSelector.clone()], ""))]), v_port_31.clone()], "")?;
        v_t_33 = v_port_32.clone();
    } else {
        v_t_33 = V::Null;
    }
    v_port_34 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_port_35 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_t_36 = { let t = not(&V::Bool(truthy(&v_port_35))); if truthy(&t) { not(&V::Bool(truthy(&v_notAddable))) } else { t } };
    if truthy(&V::Bool(truthy(&(if truthy(&v_t_36) { v_Selector.clone() } else { v_t_36.clone() })))) {
        v_port_37 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
        v_port_38 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.add-item"))])], "")?;
        v_port_39 = adapters::port("@mui/icons-material/Add.value.Add", &[], "")?;
        v_port_40 = adapters::port("framework.element", &[v_port_39.clone(), obj(vec![("fontSize", crate::lit!("inherit"))])], "")?;
        v_port_41 = adapters::port("framework.element", &[declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), obj(vec![("title", v_port_38.clone())]), v_port_40.clone()], "")?;
        v_port_42 = adapters::port("framework.element", &[v_port_37.clone(), obj(vec![("onClick", proc_value(p_DropArea_DropAreaBase_lambda_183, vec![v_setShowSelector.clone()], "")), ("size", v_btnSize.clone())]), v_port_41.clone()], "")?;
        v_t_43 = v_port_42.clone();
    } else {
        v_t_43 = V::Null;
    }
    v_port_44 = adapters::port("framework.element", &[v_port_34.clone(), obj(vec![("mt", n(1.0_f64))]), v_t_43.clone()], "")?;
    v_port_45 = adapters::port("framework.element", &[v_port_19.clone(), V::Null, v_t_26.clone(), v_port_29.clone(), v_t_33.clone(), v_port_44.clone()], "")?;
    return Ok(v_port_45.clone());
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
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_check_5: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_notAddable: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_itemsSchema: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_value_20: V = V::Undef;
    let mut v_value_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_t_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("idKey"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("idKey"))?;
    if truthy(&is_undefined(&v_part_2)) {
        v_part_2 = crate::lit!("_bid");
    }
    v_idKey = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("idKey")])], "")?;
    v_props = v_port_3.clone();
    v_port_4 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_4.clone();
    v_check_5 = destructure(&v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_6 = member(&v_props, &crate::lit!("schema"))?;
    v_schema = v_part_6.clone();
    v_part_7 = member(&v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_7.clone();
    v_part_8 = member(&v_props, &crate::lit!("onChange"))?;
    v_onChange = v_part_8.clone();
    v_port_9 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?;
    v_btnSize = (if truthy(&V::Bool(truthy(&v_port_9))) { v_port_9.clone() } else { crate::lit!("medium") });
    v_port_10 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("notAddable")], "schema.get")?;
    v_notAddable = v_port_10.clone();
    v_port_11 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?;
    v_itemsSchema = v_port_11.clone();
    v_port_12 = adapters::port("framework.fragment", &[], "")?;
    v_port_13 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], "schema.getIn")?;
    if truthy(&V::Bool(truthy(&v_port_13))) {
        v_t_19 = V::Null;
    } else {
        v_port_14 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
        v_port_15 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?;
        v_port_16 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?;
        v_port_17 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_18 = adapters::port("framework.element", &[v_port_14.clone(), obj(vec![("variant", (if truthy(&V::Bool(truthy(&v_port_15))) { v_port_15.clone() } else { crate::lit!("h5") })), ("component", (if truthy(&V::Bool(truthy(&v_port_16))) { v_port_16.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))]), v_port_17.clone()], "")?;
        v_t_19 = v_port_18.clone();
    }
    v_value_20 = p_DndListRenderer_DndListRenderer_value(&[], &[])?;
    v_value_21 = p_SortableListItem_SortableListItem_value(&[], &[])?;
    v_port_22 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("widget")], "schema.get")?;
    v_port_23 = adapters::port("framework.element", &[v_value_20.clone(), merge_maps(&arr(vec![v_props.clone(), obj(vec![("Item", v_value_21.clone()), ("idKey", v_idKey.clone()), ("scoped", add(&crate::lit!("#"), &v_uid)?), ("itemsSchema", v_itemsSchema.clone()), ("parentSchema", v_schema.clone()), ("itemType", v_port_22.clone())])]))?], "")?;
    v_port_24 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_port_25 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    if truthy(&{ let t = not(&V::Bool(truthy(&v_port_25))); if truthy(&t) { not(&V::Bool(truthy(&v_notAddable))) } else { t } }) {
        v_port_26 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
        v_port_27 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.add-item"))])], "")?;
        v_port_28 = adapters::port("@mui/icons-material/Add.value.Add", &[], "")?;
        v_port_29 = adapters::port("framework.element", &[v_port_28.clone(), obj(vec![("fontSize", crate::lit!("inherit"))])], "")?;
        v_port_30 = adapters::port("framework.element", &[declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), obj(vec![("title", v_port_27.clone())]), v_port_29.clone()], "")?;
        v_port_31 = adapters::port("framework.element", &[v_port_26.clone(), obj(vec![("onClick", proc_value(p_SortableList_SortableListBase_lambda_184, vec![v_onChange.clone(), v_storeKeys.clone(), v_idKey.clone()], "")), ("size", v_btnSize.clone())]), v_port_30.clone()], "")?;
        v_t_32 = v_port_31.clone();
    } else {
        v_t_32 = V::Null;
    }
    v_port_33 = adapters::port("framework.element", &[v_port_24.clone(), obj(vec![("mt", n(1.0_f64))]), v_t_32.clone()], "")?;
    v_port_34 = adapters::port("framework.element", &[v_port_12.clone(), V::Null, v_t_19.clone(), v_port_23.clone(), v_port_33.clone()], "")?;
    return Ok(v_port_34.clone());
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
    let mut v_part_2: V = V::Undef;
    let mut v_id: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_index: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_listSchema: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_block: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_noDragOnNodes: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_refRoot: V = V::Undef;
    let mut v_check_11: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_listKey: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_isDroppable: V = V::Undef;
    let mut v_opt_17: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_allowedTypesList: V = V::Undef;
    let mut v_opt_19: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_allowedTypesBlock: V = V::Undef;
    let mut v_opt_21: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_allowedTypes: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_item: V = V::Undef;
    let mut v_r_24: V = V::Undef;
    let mut v_check_25: V = V::Undef;
    let mut v_part_26: V = V::Undef;
    let mut v_drop: V = V::Undef;
    let mut v_part_27: V = V::Undef;
    let mut v_preview: V = V::Undef;
    let mut v_part_28: V = V::Undef;
    let mut v_drag: V = V::Undef;
    let mut v_part_29: V = V::Undef;
    let mut v_isDragging: V = V::Undef;
    let mut v_part_30: V = V::Undef;
    let mut v_setDisableDrag: V = V::Undef;
    let mut v_part_31: V = V::Undef;
    let mut v_canDrag: V = V::Undef;
    let mut v_called_33: V = V::Undef;
    let mut v_called_32: V = V::Undef;
    let mut v_called_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_prop_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_r_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_prop_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_port_51: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("id"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("id"))?;
    v_id = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("index"))?;
    v_index = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("listSchema"))?;
    v_listSchema = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("block"))?;
    v_block = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("noDragOnNodes"))?;
    if truthy(&is_undefined(&v_part_9)) {
        v_part_9 = arr(vec![crate::lit!("INPUT")]);
    }
    v_noDragOnNodes = v_part_9.clone();
    v_port_10 = adapters::port("react.useRef", &[V::Null], "React.useRef")?;
    v_refRoot = v_port_10.clone();
    v_check_11 = destructure(&v_block, &crate::lit!("schema"), &crate::lit!("block"))?;
    v_part_12 = member(&v_block, &crate::lit!("schema"))?;
    v_schema = v_part_12.clone();
    v_part_13 = member(&v_block, &crate::lit!("type"))?;
    v_type = v_part_13.clone();
    v_part_14 = member(&v_block, &crate::lit!("listKey"))?;
    v_listKey = v_part_14.clone();
    v_part_15 = member(&v_block, &crate::lit!("isDroppable"))?;
    v_isDroppable = v_part_15.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_listSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_listSchema) } }) {
        v_opt_17 = V::Undef;
    } else {
        v_port_16 = adapters::port("immutable.getIn", &[v_listSchema.clone(), arr(vec![crate::lit!("dragDrop"), crate::lit!("allowed")])], "listSchema?.getIn")?;
        v_opt_17 = v_port_16.clone();
    }
    v_allowedTypesList = v_opt_17.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_19 = V::Undef;
    } else {
        v_port_18 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("dragDrop"), crate::lit!("allowed")])], "schema?.getIn")?;
        v_opt_19 = v_port_18.clone();
    }
    v_allowedTypesBlock = v_opt_19.clone();
    if truthy(&V::Bool(truthy(&v_allowedTypesList))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_allowedTypesBlock, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_allowedTypesBlock) } }) {
            v_opt_21 = V::Undef;
        } else {
            v_port_20 = adapters::port("immutable.concat", &[v_allowedTypesBlock.clone(), v_allowedTypesList.clone()], "allowedTypesBlock?.concat")?;
            v_opt_21 = v_port_20.clone();
        }
        v_t_22 = (if truthy(&V::Bool(truthy(&v_opt_21))) { v_opt_21.clone() } else { v_allowedTypesList.clone() });
    } else {
        v_t_22 = v_allowedTypesBlock.clone();
    }
    v_allowedTypes = v_t_22.clone();
    v_port_23 = adapters::port("react.useMemo", &[proc_value(p_AreaRenderer_AreaRendererBase_lambda_185, vec![v_type.clone(), v_id.clone(), v_storeKeys.clone(), v_listKey.clone(), v_isDroppable.clone(), v_index.clone()], ""), arr(vec![v_type.clone(), v_listKey.clone(), v_id.clone(), v_index.clone(), v_storeKeys.clone(), v_isDroppable.clone()])], "React.useMemo")?;
    v_item = v_port_23.clone();
    v_r_24 = p_useDraggable_useDraggable(&[], &[obj(vec![("item", v_item.clone()), ("allowedTypes", v_allowedTypes.clone()), ("refRoot", v_refRoot.clone())])])?;
    v_check_25 = destructure(&v_r_24, &crate::lit!("drop"), &V::Null)?;
    v_part_26 = member(&v_r_24, &crate::lit!("drop"))?;
    v_drop = v_part_26.clone();
    v_part_27 = member(&v_r_24, &crate::lit!("preview"))?;
    v_preview = v_part_27.clone();
    v_part_28 = member(&v_r_24, &crate::lit!("drag"))?;
    v_drag = v_part_28.clone();
    v_part_29 = member(&v_r_24, &crate::lit!("isDragging"))?;
    v_isDragging = v_part_29.clone();
    v_part_30 = member(&v_r_24, &crate::lit!("setDisableDrag"))?;
    v_setDisableDrag = v_part_30.clone();
    v_part_31 = member(&v_r_24, &crate::lit!("canDrag"))?;
    v_canDrag = v_part_31.clone();
    v_called_33 = call_text(&v_preview, &[v_refRoot.clone()], "preview")?;
    v_called_32 = call_text(&v_drop, &[v_called_33.clone()], "drop")?;
    v_called_34 = call_text(&v_drag, &[v_refRoot.clone()], "drag")?;
    v_port_35 = adapters::port("@mui/material/Paper.value.Paper", &[], "")?;
    v_prop_36 = obj(vec![("padding", n(6.0_f64)), ("display", crate::lit!("flex")), ("alignItems", crate::lit!("center")), ("opacity", (if truthy(&V::Bool(truthy(&v_isDragging))) { n(0.4_f64) } else { n(1.0_f64) })), ("flexGrow", n(1.0_f64)), ("transition", crate::lit!("opacity 0.25s ease-out"))]);
    v_port_37 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
    v_port_38 = adapters::port("@mui/icons-material/DragHandle.value.IcDrag", &[], "")?;
    v_port_39 = adapters::port("framework.element", &[v_port_38.clone(), V::Null], "")?;
    v_port_40 = adapters::port("framework.element", &[v_port_37.clone(), obj(vec![("style", obj(vec![("cursor", crate::lit!("grab")), ("padding", n(6.0_f64))]))]), v_port_39.clone()], "")?;
    v_port_41 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_r_42 = p_handleMouseMoveInDraggable_handleMouseMoveInDraggable(&[], &[v_noDragOnNodes.clone(), v_canDrag.clone(), v_setDisableDrag.clone()])?;
    v_port_43 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("schema", v_schema.clone()), ("parentSchema", v_listSchema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
    v_port_44 = adapters::port("framework.element", &[v_port_41.clone(), obj(vec![("style", obj(vec![("flexGrow", n(1.0_f64))])), ("mx", n(1.0_f64)), ("my", n(2.0_f64)), ("onMouseMoveCapture", v_r_42.clone()), ("onMouseLeave", proc_value(p_AreaRenderer_AreaRendererBase_lambda_186, vec![v_setDisableDrag.clone()], ""))]), v_port_43.clone()], "")?;
    v_port_45 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
    v_prop_46 = proc_value(p_AreaRenderer_AreaRendererBase_lambda_187, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_47 = adapters::port("@mui/icons-material/Delete.value.IcDelete", &[], "")?;
    v_port_48 = adapters::port("framework.element", &[v_port_47.clone(), V::Null], "")?;
    v_port_49 = adapters::port("framework.element", &[v_port_45.clone(), obj(vec![("style", obj(vec![("padding", n(6.0_f64))])), ("onClick", v_prop_46.clone())]), v_port_48.clone()], "")?;
    v_port_50 = adapters::port("framework.element", &[v_port_35.clone(), obj(vec![("variant", crate::lit!("outlined")), ("style", v_prop_36.clone())]), v_port_40.clone(), v_port_44.clone(), v_port_49.clone()], "")?;
    v_port_51 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("ref", v_called_34.clone()), ("data-item-id", v_id.clone()), ("draggable", v_canDrag.clone()), ("style", obj(vec![("flexBasis", crate::lit!("100%")), ("padding", n(3.0_f64)), ("margin", n(0.0_f64)), ("display", crate::lit!("flex"))]))]), v_port_50.clone()], "")?;
    return Ok(v_port_51.clone());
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
    let mut v_part_2: V = V::Undef;
    let mut v_id: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_index: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_fullDrag: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_itemType: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_dataKeys: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_scope: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_parentSchema: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_noDragOnNodes: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_refRoot: V = V::Undef;
    let mut v_opt_16: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_allowedTypes: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_item: V = V::Undef;
    let mut v_r_18: V = V::Undef;
    let mut v_check_19: V = V::Undef;
    let mut v_part_20: V = V::Undef;
    let mut v_drop: V = V::Undef;
    let mut v_part_21: V = V::Undef;
    let mut v_preview: V = V::Undef;
    let mut v_part_22: V = V::Undef;
    let mut v_drag: V = V::Undef;
    let mut v_part_23: V = V::Undef;
    let mut v_isDragging: V = V::Undef;
    let mut v_part_24: V = V::Undef;
    let mut v_setDisableDrag: V = V::Undef;
    let mut v_part_25: V = V::Undef;
    let mut v_canDrag: V = V::Undef;
    let mut v_called_27: V = V::Undef;
    let mut v_called_26: V = V::Undef;
    let mut v_called_28: V = V::Undef;
    let mut v_t_29: V = V::Undef;
    let mut v_rr: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_prop_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_r_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_t_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_prop_48: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_port_51: V = V::Undef;
    let mut v_port_52: V = V::Undef;
    let mut v_port_53: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("id"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("id"))?;
    v_id = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("index"))?;
    v_index = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("fullDrag"))?;
    v_fullDrag = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("itemType"))?;
    v_itemType = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("dataKeys"))?;
    v_dataKeys = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("scope"))?;
    v_scope = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("parentSchema"))?;
    v_parentSchema = v_part_12.clone();
    v_part_13 = member(v_arg_0, &crate::lit!("noDragOnNodes"))?;
    if truthy(&is_undefined(&v_part_13)) {
        v_part_13 = arr(vec![crate::lit!("INPUT")]);
    }
    v_noDragOnNodes = v_part_13.clone();
    v_port_14 = adapters::port("react.useRef", &[V::Null], "React.useRef")?;
    v_refRoot = v_port_14.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_16 = V::Undef;
    } else {
        v_port_15 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("dragDrop"), crate::lit!("allowed")])], "schema?.getIn")?;
        v_opt_16 = v_port_15.clone();
    }
    v_allowedTypes = v_opt_16.clone();
    v_port_17 = adapters::port("react.useMemo", &[proc_value(p_SortableListItem_SortableListItemBase_lambda_188, vec![v_itemType.clone(), v_id.clone(), v_dataKeys.clone(), v_index.clone()], ""), arr(vec![v_itemType.clone(), v_id.clone(), v_dataKeys.clone(), v_index.clone()])], "React.useMemo")?;
    v_item = v_port_17.clone();
    v_r_18 = p_useDraggable_useDraggable(&[], &[obj(vec![("item", v_item.clone()), ("allowedTypes", v_allowedTypes.clone()), ("scope", v_scope.clone()), ("refRoot", v_refRoot.clone())])])?;
    v_check_19 = destructure(&v_r_18, &crate::lit!("drop"), &V::Null)?;
    v_part_20 = member(&v_r_18, &crate::lit!("drop"))?;
    v_drop = v_part_20.clone();
    v_part_21 = member(&v_r_18, &crate::lit!("preview"))?;
    v_preview = v_part_21.clone();
    v_part_22 = member(&v_r_18, &crate::lit!("drag"))?;
    v_drag = v_part_22.clone();
    v_part_23 = member(&v_r_18, &crate::lit!("isDragging"))?;
    v_isDragging = v_part_23.clone();
    v_part_24 = member(&v_r_18, &crate::lit!("setDisableDrag"))?;
    v_setDisableDrag = v_part_24.clone();
    v_part_25 = member(&v_r_18, &crate::lit!("canDrag"))?;
    v_canDrag = v_part_25.clone();
    v_called_27 = call_text(&v_preview, &[v_refRoot.clone()], "preview")?;
    v_called_26 = call_text(&v_drop, &[v_called_27.clone()], "drop")?;
    if truthy(&V::Bool(truthy(&v_fullDrag))) {
        v_called_28 = call_text(&v_drag, &[v_refRoot.clone()], "drag")?;
        v_t_29 = v_called_28.clone();
    } else {
        v_t_29 = v_refRoot.clone();
    }
    v_rr = v_t_29.clone();
    v_port_30 = adapters::port("@mui/material/Paper.value.Paper", &[], "")?;
    v_prop_31 = obj(vec![("padding", n(6.0_f64)), ("display", crate::lit!("flex")), ("alignItems", crate::lit!("center")), ("opacity", (if truthy(&V::Bool(truthy(&v_isDragging))) { n(0.4_f64) } else { n(1.0_f64) })), ("flexGrow", n(1.0_f64)), ("transition", crate::lit!("opacity 0.25s ease-out, background 0.16s ease-in"))]);
    v_port_32 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
    v_port_33 = adapters::port("@mui/icons-material/DragHandle.value.IcDrag", &[], "")?;
    v_port_34 = adapters::port("framework.element", &[v_port_33.clone(), V::Null], "")?;
    v_port_35 = adapters::port("framework.element", &[v_port_32.clone(), obj(vec![("ref", (if truthy(&V::Bool(truthy(&v_fullDrag))) { V::Undef } else { v_drag.clone() })), ("style", obj(vec![("cursor", crate::lit!("grab")), ("padding", n(6.0_f64))]))]), v_port_34.clone()], "")?;
    v_port_36 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_r_37 = p_handleMouseMoveInDraggable_handleMouseMoveInDraggable(&[], &[v_noDragOnNodes.clone(), v_canDrag.clone(), v_setDisableDrag.clone()])?;
    v_port_38 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showTitle")])], "schema.getIn")?;
    if truthy(&V::Bool(truthy(&v_port_38))) {
        v_port_39 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
        v_port_40 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?;
        v_port_41 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?;
        v_port_42 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_43 = adapters::port("framework.element", &[v_port_39.clone(), obj(vec![("variant", (if truthy(&V::Bool(truthy(&v_port_40))) { v_port_40.clone() } else { crate::lit!("subtitle1") })), ("component", (if truthy(&V::Bool(truthy(&v_port_41))) { v_port_41.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))]), v_port_42.clone()], "")?;
        v_t_44 = v_port_43.clone();
    } else {
        v_t_44 = V::Null;
    }
    v_port_45 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("schema", v_schema.clone()), ("parentSchema", v_parentSchema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
    v_port_46 = adapters::port("framework.element", &[v_port_36.clone(), obj(vec![("style", obj(vec![("flexGrow", n(1.0_f64))])), ("mx", n(1.0_f64)), ("my", n(2.0_f64)), ("onMouseMoveCapture", v_r_37.clone()), ("onMouseLeave", proc_value(p_SortableListItem_SortableListItemBase_lambda_189, vec![v_setDisableDrag.clone()], ""))]), v_t_44.clone(), v_port_45.clone()], "")?;
    v_port_47 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
    v_prop_48 = proc_value(p_SortableListItem_SortableListItemBase_lambda_190, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_49 = adapters::port("@mui/icons-material/Delete.value.IcDelete", &[], "")?;
    v_port_50 = adapters::port("framework.element", &[v_port_49.clone(), V::Null], "")?;
    v_port_51 = adapters::port("framework.element", &[v_port_47.clone(), obj(vec![("style", obj(vec![("padding", n(6.0_f64))])), ("onClick", v_prop_48.clone())]), v_port_50.clone()], "")?;
    v_port_52 = adapters::port("framework.element", &[v_port_30.clone(), obj(vec![("variant", crate::lit!("outlined")), ("style", v_prop_31.clone())]), v_port_35.clone(), v_port_46.clone(), v_port_51.clone()], "")?;
    v_port_53 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("ref", v_rr.clone()), ("data-item-id", v_id.clone()), ("style", obj(vec![("flexBasis", crate::lit!("100%")), ("padding", n(3.0_f64)), ("margin", n(0.0_f64)), ("display", crate::lit!("flex"))]))]), v_port_52.clone()], "")?;
    return Ok(v_port_53.clone());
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
    let mut v_port_1: V = V::Undef;
    let mut v_opt_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        return Ok(arr(vec![]));
    } else {
        if truthy(&{ let t = V::Bool(strict_eq(&v_value, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_value) } }) {
            v_opt_3 = V::Undef;
        } else {
            v_port_2 = adapters::port("immutable.map", &[v_value.clone(), proc_value(p_DndBlocksRenderer_DndBlocksRendererBase_lambda_171_lambda_285, vec![v_storeKeys.clone(), v_blocks.clone()], "")], "value?.map")?;
            v_opt_3 = v_port_2.clone();
        }
        if truthy(&{ let t = V::Bool(strict_eq(&v_value, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_value) } }) {
            v_opt_5 = V::Undef;
        } else {
            v_port_4 = adapters::port("immutable.toArray", &[v_opt_3.clone()], "")?;
            v_opt_5 = v_port_4.clone();
        }
        return Ok(v_opt_5.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndListRenderer_DndListRendererBase_lambda_172 (packages/material-dnd/src/DndListRenderer/DndListRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DndListRenderer/DndListRenderer.tsx:59#DndListRenderer_DndListRendererBase_lambda_172
pub fn p_DndListRenderer_DndListRendererBase_lambda_172(bound: &[V], args: &[V]) -> R {
    let mut v_val = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_j = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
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
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_itemCount: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_blockId: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    v_port_1 = adapters::port("immutable.OrderedMap.isOrderedMap", &[v_val.clone()], "OrderedMap.isOrderedMap")?;
    v_t_3 = not(&V::Bool(truthy(&v_port_1)));
    if truthy(&v_t_3) {
        v_port_2 = adapters::port("immutable.Map.isMap", &[v_val.clone()], "Map.isMap")?;
        v_t_3 = not(&V::Bool(truthy(&v_port_2)));
    }
    if truthy(&V::Bool(truthy(&v_t_3))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_storeKeys, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_storeKeys) } }) {
            v_opt_5 = V::Undef;
        } else {
            v_port_4 = adapters::port("immutable.toJS", &[v_storeKeys.clone()], "storeKeys?.toJS")?;
            v_opt_5 = v_port_4.clone();
        }
        v_port_6 = adapters::port("js.console.error", &[crate::lit!("Detected non-object in DndListRenderer, atm. only objects are supported as list elements."), v_opt_5.clone()], "console.error")?;
        return Ok(V::Null);
    } else {
        v_port_7 = adapters::port("immutable.size", &[v_value.clone()], "")?;
        v_itemCount = v_port_7.clone();
        v_port_8 = adapters::port("immutable.get", &[v_val.clone(), v_idKey.clone()], "val.get")?;
        v_blockId = v_port_8.clone();
        v_port_9 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_j.clone()], "storeKeys.push")?;
        v_port_10 = adapters::port("framework.element", &[v_Item.clone(), obj(vec![("key", v_blockId.clone()), ("id", v_blockId.clone()), ("isLast", (match (&v_j, &v_itemCount,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) >= ((*scalar_1) - 1.0_f64))), _ => compare("ge", &v_j, &arith("sub", &v_itemCount, &n(1.0_f64))?)? })), ("isFirst", (match (&v_j,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == 0.0_f64)), _ => V::Bool(strict_eq(&v_j, &n(0.0_f64))) })), ("index", v_j.clone()), ("dataKeys", v_storeKeys.clone()), ("scope", v_scoped.clone()), ("itemType", v_itemType.clone()), ("storeKeys", v_port_9.clone()), ("schema", v_itemsSchema.clone()), ("parentSchema", v_parentSchema.clone()), ("onChange", v_onChange.clone()), ("required", v_required.clone())])], "")?;
        return Ok(v_port_10.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropBlockProvider_DragDropBlockProvider_lambda_173 (packages/material-dnd/src/DragDropBlockProvider/DragDropBlockProvider.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockProvider/DragDropBlockProvider.tsx:36#DragDropBlockProvider_DragDropBlockProvider_lambda_173
pub fn p_DragDropBlockProvider_DragDropBlockProvider_lambda_173(bound: &[V], args: &[V]) -> R {
    let mut v_blocks = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_blocks, &crate::lit!("reduce"), &[proc_value(p_DragDropBlockProvider_DragDropBlockProvider_lambda_173_lambda_286, vec![], ""), obj(vec![])], false, false, "blocks.reduce")?;
    return Ok(obj(vec![("blocks", v_called_1.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropBlockSelector_DragDropBlockSelector_lambda_174 (packages/material-dnd/src/DragDropBlockSelector/DragDropBlockSelector.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockSelector/DragDropBlockSelector.tsx:16#DragDropBlockSelector_DragDropBlockSelector_lambda_174
pub fn p_DragDropBlockSelector_DragDropBlockSelector_lambda_174(bound: &[V], args: &[V]) -> R {
    let mut v_onSelect = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_blocks = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_blockId = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onSelect, &[member(&v_blocks, &v_blockId)?], "onSelect")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_175 (packages/material-dnd/src/handleMouseMoveInDraggable/handleMouseMoveInDraggable.ts)
/// @origin @ui-schema/material-dnd@0.0.0/handleMouseMoveInDraggable/handleMouseMoveInDraggable.ts:8#handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_175
pub fn p_handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_175(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_noDragOnNodes = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_canDrag = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_setDisableDrag = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_called_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if truthy(&{ let t = not(&V::Bool(truthy(&v_noDragOnNodes))); if truthy(&t) { t } else { V::Bool(strict_eq(&member(&v_noDragOnNodes, &crate::lit!("length"))?, &n(0.0_f64))) } }) {
        return Ok(V::Undef);
    } else {
        v_called_1 = method_call(&v_noDragOnNodes, &crate::lit!("indexOf"), &[member(&member(&v_e, &crate::lit!("target"))?, &crate::lit!("nodeName"))?], false, false, "noDragOnNodes.indexOf")?;
        if truthy(&V::Bool(strict_eq(&v_called_1, &n(-1.0_f64)))) {
            if truthy(&not(&V::Bool(truthy(&v_canDrag)))) {
                v_called_2 = call_text(&v_setDisableDrag, &[V::Bool(false)], "setDisableDrag")?;
            }
            return Ok(V::Undef);
        } else {
            v_called_3 = method_call(&v_e, &crate::lit!("stopPropagation"), &[], false, false, "e.stopPropagation")?;
            if truthy(&V::Bool(truthy(&v_canDrag))) {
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
    let mut v_p = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_Component = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_blocks: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_check_5: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_store: V = V::Undef;
    let mut v_opt_8: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_val: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_block: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    v_r_1 = p_DragDropBlockProvider_useBlocks(&[], &[])?;
    v_check_2 = destructure(&v_r_1, &crate::lit!("blocks"), &V::Null)?;
    v_part_3 = member(&v_r_1, &crate::lit!("blocks"))?;
    v_blocks = v_part_3.clone();
    v_r_4 = p_UIStoreProvider_useUIStore(&[], &[])?;
    v_check_5 = destructure(&v_r_4, &crate::lit!("store"), &V::Null)?;
    v_part_6 = member(&v_r_4, &crate::lit!("store"))?;
    v_store = v_part_6.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_store, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_store) } }) {
        v_opt_8 = V::Undef;
    } else {
        v_called_7 = method_call(&v_store, &crate::lit!("extractValues"), &[member(&v_p, &crate::lit!("storeKeys"))?], true, false, "store?.extractValues")?;
        v_opt_8 = v_called_7.clone();
    }
    v_val = v_opt_8.clone();
    v_storeKeys = member(&v_p, &crate::lit!("storeKeys"))?;
    v_port_9 = adapters::port("react.useMemo", &[proc_value(p_injectBlock_injectBlock_lambda_176_lambda_287, vec![v_val.clone(), v_storeKeys.clone(), v_blocks.clone()], ""), arr(vec![v_val.clone(), v_blocks.clone(), v_storeKeys.clone()])], "React.useMemo")?;
    v_block = v_port_9.clone();
    if truthy(&V::Bool(truthy(&v_store))) {
        v_port_10 = adapters::port("framework.element", &[v_Component.clone(), merge_maps(&arr(vec![v_p.clone(), obj(vec![("block", (if truthy(&{ let t = V::Bool(strict_eq(&v_block, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_block) } }) { V::Undef } else { member(&v_block, &crate::lit!("block"))? })), ("blockId", (if truthy(&{ let t = V::Bool(strict_eq(&v_block, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_block) } }) { V::Undef } else { member(&v_block, &crate::lit!("id"))? }))])]))?], "")?;
        v_t_11 = v_port_10.clone();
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
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onIntent, &[proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288, vec![v_lastMergeTag.clone(), v_debug.clone(), v_onChange.clone()], "")], "onIntent")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropArea_DragDropAreaBase_lambda_178 (packages/material-dnd/src/Widgets/DragDropArea/DragDropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:59#DragDropArea_DragDropAreaBase_lambda_178
pub fn p_DragDropArea_DragDropAreaBase_lambda_178(bound: &[V], args: &[V]) -> R {
    let mut v_setShowSelector = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setShowSelector, &[V::Bool(false)], "setShowSelector")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropArea_DragDropAreaBase_lambda_179 (packages/material-dnd/src/Widgets/DragDropArea/DragDropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:62#DragDropArea_DragDropAreaBase_lambda_179
pub fn p_DragDropArea_DragDropAreaBase_lambda_179(bound: &[V], args: &[V]) -> R {
    let mut v_block = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeysList = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_key_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_map_4: V = V::Undef;
    let mut v_key_5: V = V::Undef;
    let mut v_field_6: V = V::Undef;
    let mut v_map_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_key_2 = property_key(&member(&v_block, &crate::lit!("idKey"))?)?;
    v_r_3 = p_genId_genId(&[], &[V::Undef, V::Undef])?;
    v_map_4 = obj(vec![]);
    let _ = put(&v_map_4, &v_key_2, v_r_3.clone()).map(|_| V::Null)?;
    v_key_5 = property_key(&member(&v_block, &crate::lit!("typeKey"))?)?;
    v_field_6 = member(&v_block, &crate::lit!("type"))?;
    v_map_7 = obj(vec![]);
    let _ = put(&v_map_7, &v_key_5, v_field_6.clone()).map(|_| V::Null)?;
    v_port_8 = adapters::port("immutable.OrderedMap", &[merge_maps(&arr(vec![v_map_4.clone(), v_map_7.clone()]))?], "OrderedMap")?;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeysList.clone()), ("type", crate::lit!("list-item-add")), ("itemValue", v_port_8.clone())])], "onChange")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropArea_DragDropAreaBase_lambda_180 (packages/material-dnd/src/Widgets/DragDropArea/DragDropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:76#DragDropArea_DragDropAreaBase_lambda_180
pub fn p_DragDropArea_DragDropAreaBase_lambda_180(bound: &[V], args: &[V]) -> R {
    let mut v_setShowSelector = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setShowSelector, &[proc_value(p_DragDropArea_DragDropAreaBase_lambda_180_lambda_289, vec![], "")], "setShowSelector")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DropArea_DropAreaBase_lambda_181 (packages/material-dnd/src/Widgets/DropArea/DropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:54#DropArea_DropAreaBase_lambda_181
pub fn p_DropArea_DropAreaBase_lambda_181(bound: &[V], args: &[V]) -> R {
    let mut v_setShowSelector = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setShowSelector, &[V::Bool(false)], "setShowSelector")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DropArea_DropAreaBase_lambda_182 (packages/material-dnd/src/Widgets/DropArea/DropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:57#DropArea_DropAreaBase_lambda_182
pub fn p_DropArea_DropAreaBase_lambda_182(bound: &[V], args: &[V]) -> R {
    let mut v_block = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_key_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_map_4: V = V::Undef;
    let mut v_key_5: V = V::Undef;
    let mut v_field_6: V = V::Undef;
    let mut v_map_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_key_2 = property_key(&member(&v_block, &crate::lit!("idKey"))?)?;
    v_r_3 = p_genId_genId(&[], &[V::Undef, V::Undef])?;
    v_map_4 = obj(vec![]);
    let _ = put(&v_map_4, &v_key_2, v_r_3.clone()).map(|_| V::Null)?;
    v_key_5 = property_key(&member(&v_block, &crate::lit!("typeKey"))?)?;
    v_field_6 = member(&v_block, &crate::lit!("type"))?;
    v_map_7 = obj(vec![]);
    let _ = put(&v_map_7, &v_key_5, v_field_6.clone()).map(|_| V::Null)?;
    v_port_8 = adapters::port("immutable.OrderedMap", &[merge_maps(&arr(vec![v_map_4.clone(), v_map_7.clone()]))?], "OrderedMap")?;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-add")), ("itemValue", v_port_8.clone())])], "onChange")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DropArea_DropAreaBase_lambda_183 (packages/material-dnd/src/Widgets/DropArea/DropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:71#DropArea_DropAreaBase_lambda_183
pub fn p_DropArea_DropAreaBase_lambda_183(bound: &[V], args: &[V]) -> R {
    let mut v_setShowSelector = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setShowSelector, &[proc_value(p_DropArea_DropAreaBase_lambda_183_lambda_290, vec![], "")], "setShowSelector")?;
    return Ok(v_called_1.clone());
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
    v_port_5 = adapters::port("immutable.OrderedMap", &[merge_maps(&arr(vec![v_map_4.clone()]))?], "OrderedMap")?;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-add")), ("itemValue", v_port_5.clone())])], "onChange")?;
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
    v_port_1 = adapters::port("immutable.splice", &[v_storeKeys.clone(), n(-1.0_f64), n(1.0_f64)], "storeKeys.splice")?;
    return Ok(obj(vec![("type", v_type.clone()), ("id", v_id.clone()), ("dataKeys", v_port_1.clone()), ("listKey", v_listKey.clone()), ("isDroppable", v_isDroppable.clone()), ("index", v_index.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// AreaRenderer_AreaRendererBase_lambda_186 (packages/material-dnd/src/WidgetsBase/AreaRenderer/AreaRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/AreaRenderer/AreaRenderer.tsx:104#AreaRenderer_AreaRendererBase_lambda_186
pub fn p_AreaRenderer_AreaRendererBase_lambda_186(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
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
    let mut v_called_1: V = V::Undef;
    v_port_2 = adapters::port("immutable.splice", &[v_storeKeys.clone(), n(-1.0_f64), n(1.0_f64)], "storeKeys.splice")?;
    v_port_3 = adapters::port("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_port_2.clone()), ("type", crate::lit!("list-item-delete")), ("index", v_port_3.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(v_called_1.clone());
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
    return Ok(obj(vec![("type", v_itemType.clone()), ("id", v_id.clone()), ("dataKeys", v_dataKeys.clone()), ("index", v_index.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortableListItem_SortableListItemBase_lambda_189 (packages/material-dnd/src/WidgetsBase/SortableListItem/SortableListItem.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/SortableListItem/SortableListItem.tsx:100#SortableListItem_SortableListItemBase_lambda_189
pub fn p_SortableListItem_SortableListItemBase_lambda_189(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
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
    let mut v_called_1: V = V::Undef;
    v_port_2 = adapters::port("immutable.splice", &[v_storeKeys.clone(), n(-1.0_f64), n(1.0_f64)], "storeKeys.splice")?;
    v_port_3 = adapters::port("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_port_2.clone()), ("type", crate::lit!("list-item-delete")), ("index", v_port_3.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndBlocksRenderer_DndBlocksRendererBase_lambda_171_lambda_285 (packages/material-dnd/src/DndBlocksRenderer/DndBlocksRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DndBlocksRenderer/DndBlocksRenderer.tsx:48#DndBlocksRenderer_DndBlocksRendererBase_lambda_171_lambda_285
pub fn p_DndBlocksRenderer_DndBlocksRendererBase_lambda_171_lambda_285(bound: &[V], args: &[V]) -> R {
    let mut v_val = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_blocks = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    v_port_1 = adapters::port("immutable.OrderedMap.isOrderedMap", &[v_val.clone()], "OrderedMap.isOrderedMap")?;
    v_t_3 = not(&V::Bool(truthy(&v_port_1)));
    if truthy(&v_t_3) {
        v_port_2 = adapters::port("immutable.Map.isMap", &[v_val.clone()], "Map.isMap")?;
        v_t_3 = not(&V::Bool(truthy(&v_port_2)));
    }
    if truthy(&V::Bool(truthy(&v_t_3))) {
        v_port_4 = adapters::port("immutable.toArray", &[v_storeKeys.clone()], "storeKeys.toArray")?;
        v_port_5 = adapters::port("js.new.Error", &[add(&crate::lit!("Detected non-object in DndBlocksRenderer, atm. only objects are supported as list elements at storeKeys:"), &string_join(&v_port_4, &crate::lit!("."))?)?], "")?;
        return Err(v_port_5.clone());
    } else {
        v_r_6 = p_matchBlock_matchBlock(&[], &[v_blocks.clone(), v_val.clone()])?;
        return Ok(v_r_6.clone());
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
    return Ok(merge_maps(&arr(vec![(*v_allBlocks).clone(), v_map_2.clone()]))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// injectBlock_injectBlock_lambda_176_lambda_287 (packages/material-dnd/src/injectBlock/injectBlock.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/injectBlock/injectBlock.tsx:25#injectBlock_injectBlock_lambda_176_lambda_287
pub fn p_injectBlock_injectBlock_lambda_176_lambda_287(bound: &[V], args: &[V]) -> R {
    let mut v_val = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_blocks = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    if truthy(&{ let t = not(&V::Bool(truthy(&v_val))); if truthy(&t) { t } else { not(&V::Bool(truthy(&member(&v_val, &crate::lit!("value"))?))) } }) {
        return Ok(V::Undef);
    } else {
        v_port_1 = adapters::port("immutable.OrderedMap.isOrderedMap", &[member(&v_val, &crate::lit!("value"))?], "OrderedMap.isOrderedMap")?;
        v_t_3 = not(&V::Bool(truthy(&v_port_1)));
        if truthy(&v_t_3) {
            v_port_2 = adapters::port("immutable.Map.isMap", &[member(&v_val, &crate::lit!("value"))?], "Map.isMap")?;
            v_t_3 = not(&V::Bool(truthy(&v_port_2)));
        }
        if truthy(&V::Bool(truthy(&v_t_3))) {
            v_port_4 = adapters::port("immutable.toJS", &[v_storeKeys.clone()], "storeKeys.toJS")?;
            v_port_5 = adapters::port("js.console.log", &[v_port_4.clone(), v_val.clone()], "console.log")?;
            v_port_6 = adapters::port("immutable.toArray", &[v_storeKeys.clone()], "storeKeys.toArray")?;
            v_port_7 = adapters::port("js.new.Error", &[add(&crate::lit!("Detected non-object in injectBlock, atm. only objects are supported as list elements at storeKeys:"), &string_join(&v_port_6, &crate::lit!("."))?)?], "")?;
            return Err(v_port_7.clone());
        } else {
            v_r_8 = p_matchBlock_matchBlock(&[], &[v_blocks.clone(), member(&v_val, &crate::lit!("value"))?])?;
            return Ok(v_r_8.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:23#useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_intent = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_rawIntentKeys = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut v_done = if bound.is_empty() { arg(args, 3) } else { arg(args, 3) };
    let mut v_lastMergeTag = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 0) };
    let mut v_debug = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 1) };
    let mut v_onChange = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 2) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_fromItem: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_toItem: V = V::Undef;
    let mut v_scope_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_check_7: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_fromType: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_fromDataKeys: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_fromIndex: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_fromIsDroppable: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_fromListKey: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_fromId: V = V::Undef;
    let mut v_check_14: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_toType: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_toIndex: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_toDataKeys: V = V::Undef;
    let mut v_part_18: V = V::Undef;
    let mut v_toId: V = V::Undef;
    let mut v_part_19: V = V::Undef;
    let mut v_toIsDroppable: V = V::Undef;
    let mut v_part_20: V = V::Undef;
    let mut v_toListKey: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_value_25: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_t_27: V = V::Undef;
    let mut v_t_29: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_t_30: V = V::Undef;
    let mut v_intentKeys: V = V::Undef;
    let mut v_t_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_opt_35: V = V::Undef;
    let mut v_port_34: V = V::Undef;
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
    let mut v_t_53: V = V::Undef;
    let mut v_now_54: V = V::Undef;
    let mut v_called_55: V = V::Undef;
    let mut v_ts: V = V::Undef;
    let mut v_port_56: V = V::Undef;
    let mut v_called_57: V = V::Undef;
    let mut v_obj_58: V = V::Undef;
    let mut v_obj_59: V = V::Undef;
    let mut v_obj_60: V = V::Undef;
    let mut v_sinceLastMerge: V = V::Undef;
    let mut v_port_61: V = V::Undef;
    let mut v_called_62: V = V::Undef;
    let mut v_obj_63: V = V::Undef;
    let mut v_called_64: V = V::Undef;
    let mut v_obj_65: V = V::Undef;
    let mut v_port_66: V = V::Undef;
    let mut v_called_67: V = V::Undef;
    let mut v_called_68: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("fromItem"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("fromItem"))?;
    v_fromItem = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("toItem"))?;
    v_toItem = v_part_3.clone();
    v_scope_4 = obj(vec![]);
    if truthy(&{ let t = not(&V::Bool(truthy(&v_intent))); if truthy(&t) { t } else { not(&V::Bool(truthy(&v_rawIntentKeys))) } }) {
        return Ok(V::Undef);
    } else {
        if truthy(&V::Bool(truthy(&member(&member(&v_lastMergeTag, &crate::lit!("current"))?, &crate::lit!("timer"))?))) {
            v_port_5 = adapters::port("js.global.window", &[], "")?;
            v_called_6 = method_call(&v_port_5, &crate::lit!("clearTimeout"), &[member(&member(&v_lastMergeTag, &crate::lit!("current"))?, &crate::lit!("timer"))?], false, false, "window.clearTimeout")?;
        }
        v_check_7 = destructure(&v_fromItem, &crate::lit!("type"), &crate::lit!("fromItem"))?;
        v_part_8 = member(&v_fromItem, &crate::lit!("type"))?;
        v_fromType = v_part_8.clone();
        v_part_9 = member(&v_fromItem, &crate::lit!("dataKeys"))?;
        v_fromDataKeys = v_part_9.clone();
        v_part_10 = member(&v_fromItem, &crate::lit!("index"))?;
        v_fromIndex = v_part_10.clone();
        v_part_11 = member(&v_fromItem, &crate::lit!("isDroppable"))?;
        v_fromIsDroppable = v_part_11.clone();
        v_part_12 = member(&v_fromItem, &crate::lit!("listKey"))?;
        v_fromListKey = v_part_12.clone();
        v_part_13 = member(&v_fromItem, &crate::lit!("id"))?;
        v_fromId = v_part_13.clone();
        v_check_14 = destructure(&v_toItem, &crate::lit!("type"), &crate::lit!("toItem"))?;
        v_part_15 = member(&v_toItem, &crate::lit!("type"))?;
        v_toType = v_part_15.clone();
        v_part_16 = member(&v_toItem, &crate::lit!("index"))?;
        v_toIndex = v_part_16.clone();
        v_part_17 = member(&v_toItem, &crate::lit!("dataKeys"))?;
        v_toDataKeys = v_part_17.clone();
        v_part_18 = member(&v_toItem, &crate::lit!("id"))?;
        v_toId = v_part_18.clone();
        v_part_19 = member(&v_toItem, &crate::lit!("isDroppable"))?;
        v_toIsDroppable = v_part_19.clone();
        v_part_20 = member(&v_toItem, &crate::lit!("listKey"))?;
        v_toListKey = v_part_20.clone();
        v_t_23 = member(&v_rawIntentKeys, &crate::lit!("isParent"))?;
        if truthy(&not(&V::Bool(truthy(&v_t_23)))) {
            v_t_21 = member(&v_rawIntentKeys, &crate::lit!("willBeParent"))?;
            v_t_22 = (if truthy(&V::Bool(truthy(&v_t_21))) { v_toListKey.clone() } else { v_t_21.clone() });
            v_t_23 = (if truthy(&V::Bool(truthy(&v_t_22))) { compare("le", &arith("sub", &member(&v_fromDataKeys, &crate::lit!("size"))?, &member(&v_toDataKeys, &crate::lit!("size"))?)?, &n(2.0_f64))? } else { v_t_22.clone() });
        }
        if truthy(&V::Bool(truthy(&v_toListKey))) {
            if truthy(&V::Bool(strict_eq(&member(&v_fromDataKeys, &crate::lit!("size"))?, &member(&v_toDataKeys, &crate::lit!("size"))?))) {
                v_port_24 = adapters::port("immutable.equals", &[v_fromDataKeys.clone(), v_toDataKeys.clone()], "fromDataKeys.equals")?;
                if truthy(&not(&V::Bool(truthy(&v_port_24)))) {
                    v_value_25 = p_KitDnd_DndIntents_value(&[], &[])?;
                    v_t_26 = member(&v_value_25, &crate::lit!("switch"))?;
                } else {
                    v_t_26 = member(&v_rawIntentKeys, &crate::lit!("level"))?;
                }
                v_t_27 = v_t_26.clone();
            } else {
                v_t_27 = member(&v_rawIntentKeys, &crate::lit!("level"))?;
            }
            v_t_29 = V::Bool(strict_eq(&member(&v_fromDataKeys, &crate::lit!("size"))?, &member(&v_toDataKeys, &crate::lit!("size"))?));
            if truthy(&v_t_29) {
                v_port_28 = adapters::port("immutable.equals", &[v_fromDataKeys.clone(), v_toDataKeys.clone()], "fromDataKeys.equals")?;
                v_t_29 = not(&V::Bool(truthy(&v_port_28)));
            }
            v_t_30 = obj(vec![("level", v_t_27.clone()), ("container", (if truthy(&V::Bool(truthy(&v_t_29))) { V::Undef } else { member(&v_rawIntentKeys, &crate::lit!("container"))? }))]);
        } else {
            v_t_30 = obj(vec![]);
        }
        v_intentKeys = merge_maps(&arr(vec![v_rawIntentKeys.clone(), obj(vec![("isParent", V::Bool(truthy(&v_t_23)))]), v_t_30.clone()]))?;
        v_t_31 = (if truthy(&V::Bool(truthy(&v_fromIsDroppable))) { member(&v_intentKeys, &crate::lit!("willBeParent"))? } else { v_fromIsDroppable.clone() });
        if truthy(&{ let t = V::Bool(truthy(&v_t_31)); if truthy(&t) { V::Bool(strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("down"))) } else { t } }) {
            if truthy(&V::Bool(truthy(&v_debug))) {
                v_port_32 = adapters::port("js.console.log", &[add(&add(&add(&crate::lit!(" IGNO from  "), &v_fromType)?, &crate::lit!("  to  "))?, &v_toType)?, v_intent.clone(), v_intentKeys.clone()], "console.log")?;
            }
            return Ok(V::Undef);
        } else {
            if truthy(&V::Bool(truthy(&v_debug))) {
                v_port_33 = adapters::port("js.console.log", &[add(&add(&add(&crate::lit!("  from  "), &v_fromType)?, &crate::lit!("  to  "))?, &v_toType)?, v_fromId.clone(), v_fromIsDroppable.clone(), v_toIsDroppable.clone(), v_intent.clone(), v_intentKeys.clone()], "console.log")?;
                if truthy(&{ let t = V::Bool(strict_eq(&v_fromDataKeys, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_fromDataKeys) } }) {
                    v_opt_35 = V::Undef;
                } else {
                    v_port_34 = adapters::port("immutable.toJS", &[v_fromDataKeys.clone()], "fromDataKeys?.toJS")?;
                    v_opt_35 = v_port_34.clone();
                }
                v_port_36 = adapters::port("immutable.toJS", &[v_toDataKeys.clone()], "toDataKeys.toJS")?;
                v_port_37 = adapters::port("js.console.log", &[add(&add(&add(&crate::lit!("  from  "), &v_fromType)?, &crate::lit!("  to  "))?, &v_toType)?, v_toId.clone(), v_opt_35.clone(), v_fromIndex.clone(), v_fromListKey.clone(), v_port_36.clone(), v_toIndex.clone(), v_toListKey.clone()], "console.log")?;
            }
            if truthy(&not(&V::Bool(truthy(&v_toIsDroppable)))) {
                v_t_39 = { let t = { let t = V::Bool(strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("up"))); if truthy(&t) { t } else { V::Bool(strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("same"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("switch"))) } };
                if truthy(&v_t_39) {
                    v_t_38 = member(&v_intent, &crate::lit!("edgeX"))?;
                    v_t_39 = (if truthy(&V::Bool(truthy(&v_t_38))) { v_t_38.clone() } else { member(&v_intent, &crate::lit!("edgeY"))? });
                }
                if truthy(&V::Bool(truthy(&v_t_39))) {
                    return Ok(V::Undef);
                } else {
                    let _ = put(&v_scope_4, &crate::lit!("dk"), v_toDataKeys.clone()).map(|_| V::Null)?;
                    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("down"))); if truthy(&t) { compare("ge", &arith("sub", &member(&v_toDataKeys, &crate::lit!("size"))?, &member(&v_fromDataKeys, &crate::lit!("size"))?)?, &n(1.0_f64))? } else { t } }) {
                        v_t_40 = member(&v_intentKeys, &crate::lit!("isParent"))?;
                        if truthy(&{ let t = V::Bool(truthy(&v_t_40)); if truthy(&t) { t } else { V::Bool(truthy(&member(&v_intentKeys, &crate::lit!("willBeParent"))?)) } }) {
                            return Ok(V::Undef);
                        } else if truthy(&V::Bool(truthy(&member(&v_intentKeys, &crate::lit!("wasBeforeRelative"))?))) {
                            v_port_41 = adapters::port("immutable.update", &[member(&v_scope_4, &crate::lit!("dk"))?, member(&v_fromDataKeys, &crate::lit!("size"))?, proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_354, vec![], "")], "dk.update")?;
                            let _ = put(&v_scope_4, &crate::lit!("dk"), v_port_41.clone()).map(|_| V::Null)?;
                        }
                    }
                    v_port_43 = adapters::port("immutable.List", &[arr(vec![])], "List")?;
                    v_field_44 = proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_355, vec![v_fromDataKeys.clone(), v_fromIndex.clone(), v_toIndex.clone(), v_scope_4.clone()], "updater");
                    v_called_42 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_port_43.clone()), ("scopes", arr(vec![crate::lit!("value"), crate::lit!("internal")])), ("type", crate::lit!("update")), ("updater", v_field_44.clone())])], "onChange")?;
                    v_called_45 = call_text(&v_done, &[member(&v_scope_4, &crate::lit!("dk"))?, v_toIndex.clone()], "done")?;
                    return Ok(V::Undef);
                }
            } else if truthy(&{ let t = V::Bool(truthy(&v_toIsDroppable)); if truthy(&t) { { let t = { let t = { let t = V::Bool(strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("down"))); if truthy(&t) { t } else { V::Bool(strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("up"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("same"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("switch"))) } } } else { t } }) {
                v_t_47 = member(&v_intentKeys, &crate::lit!("isParent"))?;
                v_t_49 = (if truthy(&V::Bool(truthy(&v_t_47))) { V::Bool(!strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("up"))) } else { v_t_47.clone() });
                if truthy(&not(&V::Bool(truthy(&v_t_49)))) {
                    v_t_48 = V::Bool(!strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("up")));
                    v_t_49 = (if truthy(&v_t_48) { member(&v_intent, &crate::lit!("edgeY"))? } else { v_t_48.clone() });
                }
                v_t_52 = v_t_49.clone();
                if truthy(&not(&V::Bool(truthy(&v_t_52)))) {
                    v_t_50 = not(&V::Bool(truthy(&v_fromIsDroppable)));
                    v_t_51 = (if truthy(&v_t_50) { member(&v_intent, &crate::lit!("edgeX"))? } else { v_t_50.clone() });
                    v_t_52 = (if truthy(&V::Bool(truthy(&v_t_51))) { V::Bool(!strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("up"))) } else { v_t_51.clone() });
                }
                if truthy(&V::Bool(truthy(&v_t_52))) {
                    return Ok(V::Undef);
                } else {
                    v_setter = proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356, vec![v_onChange.clone(), v_toDataKeys.clone(), v_toIndex.clone(), v_intent.clone(), v_intentKeys.clone(), v_fromDataKeys.clone(), v_toListKey.clone(), v_debug.clone(), v_fromIndex.clone(), v_done.clone(), v_scope_4.clone()], "setter");
                    v_doMerge_46 = V::Undef;
                    v_t_53 = V::Bool(strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("up")));
                    if truthy(&{ let t = v_t_53.clone(); if truthy(&t) { V::Bool(truthy(&member(&v_intentKeys, &crate::lit!("isParent"))?)) } else { t } }) {
                        if truthy(&{ let t = not(&V::Bool(truthy(&member(&v_intent, &crate::lit!("edgeY"))?))); if truthy(&t) { not(&V::Bool(truthy(&member(&v_intent, &crate::lit!("edgeX"))?))) } else { t } }) {
                            return Ok(V::Undef);
                        } else {
                            if truthy(&V::Bool(truthy(&member(&v_intent, &crate::lit!("edgeX"))?))) {
                                if truthy(&V::Bool(strict_eq(&member(&v_intent, &crate::lit!("edgeX"))?, &crate::lit!("right")))) {
                                    v_doMerge_46 = crate::lit!("next");
                                } else if truthy(&V::Bool(strict_eq(&member(&v_intent, &crate::lit!("edgeX"))?, &crate::lit!("left")))) {
                                    v_doMerge_46 = crate::lit!("prev");
                                }
                            } else if truthy(&V::Bool(truthy(&member(&v_intent, &crate::lit!("edgeY"))?))) {
                                if truthy(&V::Bool(strict_eq(&member(&v_intent, &crate::lit!("edgeY"))?, &crate::lit!("bottom")))) {
                                    v_doMerge_46 = crate::lit!("next");
                                } else if truthy(&V::Bool(strict_eq(&member(&v_intent, &crate::lit!("edgeY"))?, &crate::lit!("top")))) {
                                    v_doMerge_46 = crate::lit!("prev");
                                }
                            }
                            if truthy(&not(&V::Bool(truthy(&v_doMerge_46)))) {
                                return Ok(V::Undef);
                            } else if truthy(&V::Bool(truthy(&v_doMerge_46))) {
                                v_now_54 = time_now()?;
                                v_called_55 = method_call(&format_time(&v_now_54, &crate::lit!("iso"))?, &crate::lit!("getTime"), &[], false, false, "")?;
                                v_ts = v_called_55.clone();
                                if truthy(&{ let t = V::Bool(!strict_eq(&member(&member(&v_lastMergeTag, &crate::lit!("current"))?, &crate::lit!("merge"))?, &v_doMerge_46)); if truthy(&t) { t } else { V::Bool(!strict_eq(&member(&member(&v_lastMergeTag, &crate::lit!("current"))?, &crate::lit!("id"))?, &v_toId)) } }) {
                                    v_port_56 = adapters::port("js.global.window", &[], "")?;
                                    v_called_57 = method_call(&v_port_56, &crate::lit!("clearTimeout"), &[member(&member(&v_lastMergeTag, &crate::lit!("current"))?, &crate::lit!("timer"))?], false, false, "window.clearTimeout")?;
                                    v_obj_58 = member(&v_lastMergeTag, &crate::lit!("current"))?;
                                    let _ = put(&v_obj_58, &crate::lit!("time"), v_ts.clone()).map(|_| V::Null)?;
                                    v_obj_59 = member(&v_lastMergeTag, &crate::lit!("current"))?;
                                    let _ = put(&v_obj_59, &crate::lit!("merge"), v_doMerge_46.clone()).map(|_| V::Null)?;
                                    v_obj_60 = member(&v_lastMergeTag, &crate::lit!("current"))?;
                                    let _ = put(&v_obj_60, &crate::lit!("id"), v_toId.clone()).map(|_| V::Null)?;
                                    return Ok(V::Undef);
                                } else {
                                    v_sinceLastMerge = arith("sub", &v_ts, &member(&member(&v_lastMergeTag, &crate::lit!("current"))?, &crate::lit!("time"))?)?;
                                    if (match (&v_sinceLastMerge,) { (V::Num(scalar_0),) => ((*scalar_0) > 450.0_f64), _ => truthy(&compare("gt", &v_sinceLastMerge, &n(450.0_f64))?) }) {
                                        v_port_61 = adapters::port("js.global.window", &[], "")?;
                                        v_called_62 = method_call(&v_port_61, &crate::lit!("clearTimeout"), &[member(&member(&v_lastMergeTag, &crate::lit!("current"))?, &crate::lit!("timer"))?], false, false, "window.clearTimeout")?;
                                        v_obj_63 = member(&v_lastMergeTag, &crate::lit!("current"))?;
                                        let _ = put(&v_obj_63, &crate::lit!("time"), n(0.0_f64)).map(|_| V::Null)?;
                                        v_called_64 = call_text(&v_setter, &[v_doMerge_46.clone()], "setter")?;
                                        return Ok(V::Undef);
                                    } else if truthy(&not(&V::Bool(truthy(&member(&member(&v_lastMergeTag, &crate::lit!("current"))?, &crate::lit!("timer"))?)))) {
                                        v_obj_65 = member(&v_lastMergeTag, &crate::lit!("current"))?;
                                        v_port_66 = adapters::port("js.global.window", &[], "")?;
                                        v_called_67 = method_call(&v_port_66, &crate::lit!("setTimeout"), &[proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_357, vec![v_setter.clone(), v_doMerge_46.clone()], ""), n(450.0_f64)], false, false, "window.setTimeout")?;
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
    return Ok((if truthy(&V::Bool(strict_eq(&type_of(v_toIndexRelativeFirst), &crate::lit!("number")))) { (match (v_toIndexRelativeFirst,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", v_toIndexRelativeFirst, &n(1.0_f64))? }) } else { (*v_toIndexRelativeFirst).clone() }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_355 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:122#useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_355
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_355(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_fromDataKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_fromIndex = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_toIndex = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_scope_4 = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_internal: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_r_10: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("internal"))?;
    if truthy(&is_undefined(&v_part_3)) {
        v_port_4 = adapters::port("immutable.Map", &[], "Map")?;
        v_part_3 = v_port_4.clone();
    }
    v_internal = v_part_3.clone();
    v_r_5 = p_moveDraggedValue_moveDraggedValue(&[], &[v_value.clone(), v_fromDataKeys.clone(), v_fromIndex.clone(), member(&v_scope_4, &crate::lit!("dk"))?, v_toIndex.clone()])?;
    v_value = v_r_5.clone();
    v_r_6 = p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), v_fromDataKeys.clone()])?;
    v_port_7 = adapters::port("immutable.splice", &[v_r_6.clone(), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?;
    v_r_8 = p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), member(&v_scope_4, &crate::lit!("dk"))?])?;
    v_port_9 = adapters::port("immutable.splice", &[v_r_8.clone(), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?;
    v_r_10 = p_moveDraggedValue_moveDraggedValue(&[], &[v_internal.clone(), v_port_7.clone(), v_fromIndex.clone(), v_port_9.clone(), v_toIndex.clone()])?;
    v_internal = v_r_10.clone();
    return Ok(obj(vec![("value", v_value.clone()), ("internal", v_internal.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:163#useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356(bound: &[V], args: &[V]) -> R {
    let mut v_doMerge = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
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
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_port_2.clone()), ("scopes", arr(vec![crate::lit!("value"), crate::lit!("internal")])), ("type", crate::lit!("update")), ("updater", v_field_3.clone())])], "onChange")?;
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
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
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
    let mut v_part_2: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_internal: V = V::Undef;
    let mut v_dk_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_orgTks: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_ti: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_r_23: V = V::Undef;
    let mut v_r_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_r_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_r_28: V = V::Undef;
    let mut v_called_29: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("internal"))?;
    if truthy(&is_undefined(&v_part_3)) {
        v_port_4 = adapters::port("immutable.Map", &[], "Map")?;
        v_part_3 = v_port_4.clone();
    }
    v_internal = v_part_3.clone();
    v_dk_5 = v_toDataKeys.clone();
    v_port_6 = adapters::port("immutable.push", &[v_toDataKeys.clone(), v_toIndex.clone()], "toDataKeys.push")?;
    v_r_7 = p_addNestKey_addNestKey(&[], &[crate::lit!("list"), v_port_6.clone()])?;
    v_orgTks = v_r_7.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_intent, &crate::lit!("posQuarter"))?, &crate::lit!("top-left"))); if truthy(&t) { t } else { V::Bool(strict_eq(&member(&v_intent, &crate::lit!("posQuarter"))?, &crate::lit!("top-right"))) } }) {
        v_t_10 = n(0.0_f64);
    } else {
        v_port_8 = adapters::port("immutable.getIn", &[v_value.clone(), v_orgTks.clone()], "value.getIn")?;
        v_t_9 = (if truthy(&{ let t = V::Bool(strict_eq(&v_port_8, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_8) } }) { V::Undef } else { member(&v_port_8, &crate::lit!("size"))? });
        v_t_10 = (if truthy(&V::Bool(truthy(&v_t_9))) { v_t_9.clone() } else { n(0.0_f64) });
    }
    v_ti = v_t_10.clone();
    v_t_11 = { let t = V::Bool(strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("same"))); if truthy(&t) { V::Bool(strict_eq(&member(&v_intentKeys, &crate::lit!("container"))?, &crate::lit!("down"))) } else { t } };
    if truthy(&{ let t = v_t_11.clone(); if truthy(&t) { V::Bool(truthy(&member(&v_intentKeys, &crate::lit!("wasBeforeRelative"))?)) } else { t } }) {
        v_t_12 = (match (&v_toIndex,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_toIndex, &n(1.0_f64))? });
        v_port_13 = adapters::port("immutable.push", &[v_dk_5.clone(), (if truthy(&V::Bool(truthy(&v_t_12))) { v_t_12.clone() } else { n(0.0_f64) })], "dk.push")?;
        v_dk_5 = v_port_13.clone();
    } else {
        v_t_14 = { let t = V::Bool(strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("down"))); if truthy(&t) { t } else { V::Bool(strict_eq(&member(&v_intentKeys, &crate::lit!("level"))?, &crate::lit!("switch"))) } };
        if truthy(&{ let t = v_t_14.clone(); if truthy(&t) { V::Bool(truthy(&member(&v_intentKeys, &crate::lit!("wasBeforeRelative"))?)) } else { t } }) {
            v_port_15 = adapters::port("immutable.update", &[v_dk_5.clone(), member(&v_fromDataKeys, &crate::lit!("size"))?, proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_177_lambda_288_lambda_356_lambda_382_lambda_400, vec![], "")], "dk.update")?;
            v_dk_5 = v_port_15.clone();
            v_port_16 = adapters::port("immutable.push", &[v_dk_5.clone(), v_toIndex.clone()], "dk.push")?;
            v_dk_5 = v_port_16.clone();
        } else if truthy(&V::Bool(truthy(&v_doMerge))) {
            if truthy(&V::Bool(strict_eq(&v_doMerge, &crate::lit!("next")))) {
                v_ti = add(&v_toIndex, &n(1.0_f64))?;
            } else if truthy(&V::Bool(strict_eq(&v_doMerge, &crate::lit!("prev")))) {
                v_ti = v_toIndex.clone();
            } else {
                v_port_17 = adapters::port("js.JSON.stringify", &[v_doMerge.clone()], "JSON.stringify")?;
                v_port_18 = adapters::port("js.new.Error", &[add(&crate::lit!("merge not implemented: "), &v_port_17)?], "")?;
                return Err(v_port_18.clone());
            }
        } else {
            v_port_19 = adapters::port("immutable.push", &[v_dk_5.clone(), v_toIndex.clone()], "dk.push")?;
            v_dk_5 = v_port_19.clone();
        }
    }
    if truthy(&not(&V::Bool(truthy(&v_doMerge)))) {
        if truthy(&V::Bool(truthy(&v_toListKey))) {
            v_port_20 = adapters::port("immutable.push", &[v_dk_5.clone(), v_toListKey.clone()], "dk.push")?;
            v_dk_5 = v_port_20.clone();
        }
    }
    if truthy(&V::Bool(truthy(&v_debug))) {
        v_port_21 = adapters::port("immutable.toJS", &[v_dk_5.clone()], "dk.toJS")?;
        v_port_22 = adapters::port("js.console.log", &[crate::lit!("doMerge,dk,ti,toIndex"), v_doMerge.clone(), v_port_21.clone(), v_ti.clone(), v_toIndex.clone()], "console.log")?;
    }
    v_r_23 = p_moveDraggedValue_moveDraggedValue(&[], &[v_value.clone(), v_fromDataKeys.clone(), v_fromIndex.clone(), v_dk_5.clone(), v_ti.clone()])?;
    v_value = v_r_23.clone();
    v_r_24 = p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), v_fromDataKeys.clone()])?;
    v_port_25 = adapters::port("immutable.splice", &[v_r_24.clone(), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?;
    v_r_26 = p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), v_dk_5.clone()])?;
    v_port_27 = adapters::port("immutable.splice", &[v_r_26.clone(), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?;
    v_r_28 = p_moveDraggedValue_moveDraggedValue(&[], &[v_internal.clone(), v_port_25.clone(), v_fromIndex.clone(), v_port_27.clone(), v_ti.clone()])?;
    v_internal = v_r_28.clone();
    v_called_29 = call_text(&v_done, &[v_dk_5.clone(), v_ti.clone()], "done")?;
    return Ok(obj(vec![("value", v_value.clone()), ("internal", v_internal.clone())]));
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
