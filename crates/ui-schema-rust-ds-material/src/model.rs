// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;

/// GridContainer (packages/ds-material/src/GridContainer/GridContainer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/GridContainer/GridContainer.tsx:6#GridContainer
pub fn p_ds_material_src_GridContainer_GridContainer_GridContainer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_spacing: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("spacing"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("spacing"))?;
    v_spacing = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_5.clone();
    v_port_6 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("spacing"), crate::lit!("children"), crate::lit!("schema"), crate::lit!("storeKeys")])], "")?;
    v_props = v_port_6.clone();
    v_port_7 = adapters::port("@mui/material/Grid.value.Grid", &[], "")?;
    v_port_8 = adapters::port("framework.element", &[v_port_7.clone(), merge_maps(&arr(vec![obj(vec![("container", V::Bool(true)), ("spacing", (if truthy(&V::Bool(truthy(&v_spacing))) { v_spacing.clone() } else { n(0.0_f64) }))]), v_props.clone()]))?, v_children.clone()], "")?;
    return Ok(v_port_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableContext (made once)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableContext.tsx:11#TableContext (made once)
pub fn p_TableContext_TableContext_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("TableContext_TableContext_value"))?) {
        return Ok(property(&v_app, &crate::lit!("TableContext_TableContext_value"))?);
    } else {
        v_port_1 = adapters::port("react.createContext", &[obj(vec![])], "React.createContext")?;
        let _ = put(&v_app, &crate::lit!("TableContext_TableContext_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("TableContext_TableContext_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// withTable (packages/ds-material/src/BaseComponents/Table/TableContext.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableContext.tsx:13#withTable
pub fn p_TableContext_withTable(bound: &[V], args: &[V]) -> R {
    let v_Component = args.get(0).unwrap_or(&V::Undef);
    let mut v_WithTable: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    v_WithTable = proc_value(p_TableContext_withTable_lambda_87, vec![(*v_Component).clone()], "WithTable");
    v_r_1 = p_getDisplayName_getDisplayName(&[], &[(*v_Component).clone()])?;
    let _ = put(&v_WithTable, &crate::lit!("displayName"), add(&add(&crate::lit!("WithTable("), &string_of(&v_r_1)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_WithTable.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useTable (packages/ds-material/src/BaseComponents/Table/TableContext.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableContext.tsx:23#useTable
pub fn p_TableContext_useTable(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_value_1 = p_TableContext_TableContext_value(&[], &[])?;
    v_port_2 = adapters::port("react.useContext", &[v_value_1.clone()], "React.useContext")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableFooterErrorsBase (packages/ds-material/src/BaseComponents/Table/TableFooter.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableFooter.tsx:22#TableFooterErrorsBase
pub fn p_TableFooter_TableFooterErrorsBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_colSize: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("colSize"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("colSize"))?;
    if truthy(&is_undefined(&v_part_2)) {
        v_part_2 = n(0.0_f64);
    }
    v_colSize = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_6.clone();
    v_t_7 = not(&V::Bool(truthy(&v_valid)));
    if truthy(&V::Bool(truthy(&(if truthy(&v_t_7) { v_showValidity.clone() } else { v_t_7.clone() })))) {
        v_port_8 = adapters::port("@mui/material/TableRow.value.TableRow", &[], "")?;
        v_port_9 = adapters::port("@mui/material/TableCell.value.TableCell", &[], "")?;
        v_port_10 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
        v_port_11 = adapters::port("framework.element", &[v_port_9.clone(), obj(vec![("colSpan", add(&v_colSize, &n(1.0_f64))?)]), v_port_10.clone()], "")?;
        v_port_12 = adapters::port("framework.element", &[v_port_8.clone(), V::Null, v_port_11.clone()], "")?;
        v_t_13 = v_port_12.clone();
    } else {
        v_t_13 = V::Null;
    }
    return Ok(v_t_13.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableFooterErrors (made once)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableFooter.tsx:46#TableFooterErrors (made once)
pub fn p_TableFooter_TableFooterErrors_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("TableFooter_TableFooterErrors_value"))?) {
        return Ok(property(&v_app, &crate::lit!("TableFooter_TableFooterErrors_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_TableFooter_TableFooterErrorsBase, vec![], "TableFooterErrorsBase"), p_TableFooter_TableFooterErrorsBase as ProcFn)])?;
        v_r_2 = p_TableContext_withTable(&[], &[v_r_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("TableFooter_TableFooterErrors_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("TableFooter_TableFooterErrors_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableFooterBase (packages/ds-material/src/BaseComponents/Table/TableFooter.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableFooter.tsx:48#TableFooterBase
pub fn p_TableFooter_TableFooterBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_t: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_dense: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_readOnly: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_page: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_setPage: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_setRows: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_listSize: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_listSizeCurrent: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_rows: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_btnStyle: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_btnVariant: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_btnColor: V = V::Undef;
    let mut v_part_18: V = V::Undef;
    let mut v_btnShowLabel: V = V::Undef;
    let mut v_part_19: V = V::Undef;
    let mut v_colSize: V = V::Undef;
    let mut v_part_20: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_21: V = V::Undef;
    let mut v_rowsPerPage: V = V::Undef;
    let mut v_part_22: V = V::Undef;
    let mut v_rowsShowAll: V = V::Undef;
    let mut v_part_23: V = V::Undef;
    let mut v_noFirstPageButton: V = V::Undef;
    let mut v_part_24: V = V::Undef;
    let mut v_noLastPageButton: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_prop_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_t_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_called_37: V = V::Undef;
    let mut v_t_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_t_42: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_called_43: V = V::Undef;
    let mut v_t_44: V = V::Undef;
    let mut v_called_45: V = V::Undef;
    let mut v_t_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_value_49: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_port_51: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("t"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("t"))?;
    v_t = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("dense"))?;
    v_dense = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("readOnly"))?;
    v_readOnly = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("page"))?;
    v_page = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("setPage"))?;
    v_setPage = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("setRows"))?;
    v_setRows = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("listSize"))?;
    v_listSize = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("listSizeCurrent"))?;
    v_listSizeCurrent = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("rows"))?;
    v_rows = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_12.clone();
    v_part_13 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_13.clone();
    v_part_14 = member(v_arg_0, &crate::lit!("btnSize"))?;
    v_btnSize = v_part_14.clone();
    v_part_15 = member(v_arg_0, &crate::lit!("btnStyle"))?;
    v_btnStyle = v_part_15.clone();
    v_part_16 = member(v_arg_0, &crate::lit!("btnVariant"))?;
    v_btnVariant = v_part_16.clone();
    v_part_17 = member(v_arg_0, &crate::lit!("btnColor"))?;
    v_btnColor = v_part_17.clone();
    v_part_18 = member(v_arg_0, &crate::lit!("btnShowLabel"))?;
    v_btnShowLabel = v_part_18.clone();
    v_part_19 = member(v_arg_0, &crate::lit!("colSize"))?;
    v_colSize = v_part_19.clone();
    v_part_20 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_20.clone();
    v_part_21 = member(v_arg_0, &crate::lit!("rowsPerPage"))?;
    v_rowsPerPage = v_part_21.clone();
    v_part_22 = member(v_arg_0, &crate::lit!("rowsShowAll"))?;
    v_rowsShowAll = v_part_22.clone();
    v_part_23 = member(v_arg_0, &crate::lit!("noFirstPageButton"))?;
    v_noFirstPageButton = v_part_23.clone();
    v_part_24 = member(v_arg_0, &crate::lit!("noLastPageButton"))?;
    v_noLastPageButton = v_part_24.clone();
    v_port_25 = adapters::port("@mui/material/TableFooter.value.MuiTableFooter", &[], "")?;
    v_port_26 = adapters::port("@mui/material/TableRow.value.TableRow", &[], "")?;
    v_port_27 = adapters::port("@mui/material/TableCell.value.TableCell", &[], "")?;
    if truthy(&not(&V::Bool(truthy(&v_readOnly)))) {
        v_prop_28 = proc_value(p_TableFooter_TableFooterBase_lambda_88, vec![v_rows.clone(), v_setPage.clone(), v_listSizeCurrent.clone(), v_onChange.clone(), v_storeKeys.clone(), v_schema.clone()], "");
        v_port_29 = adapters::port("@mui/icons-material/Add.value.Add", &[], "")?;
        v_port_30 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("tableActionLabels")], "schema.get")?;
        v_port_31 = adapters::port("immutable.Map", &[obj(vec![("actionLabels", v_port_30.clone())])], "Map")?;
        v_port_32 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.add-row")), ("context", v_port_31.clone())])], "")?;
        v_port_33 = adapters::port("framework.element", &[declared_value(proc_value(p_ListButton_ListButton, vec![], "ListButton"), p_ListButton_ListButton as ProcFn), obj(vec![("onClick", v_prop_28.clone()), ("btnSize", v_btnSize.clone()), ("btnVariant", v_btnVariant.clone()), ("btnColor", v_btnColor.clone()), ("showLabel", v_btnShowLabel.clone()), ("style", v_btnStyle.clone()), ("Icon", v_port_29.clone()), ("title", v_port_32.clone())])], "")?;
        v_t_34 = v_port_33.clone();
    } else {
        v_t_34 = V::Null;
    }
    v_port_35 = adapters::port("framework.element", &[v_port_27.clone(), obj(vec![("size", (if truthy(&V::Bool(truthy(&v_dense))) { crate::lit!("small") } else { crate::lit!("medium") }))]), v_t_34.clone()], "")?;
    v_port_36 = adapters::port("@mui/material/TablePagination.value.TablePagination", &[], "")?;
    if truthy(&V::Bool(truthy(&v_rowsShowAll))) {
        if truthy(&V::Bool(truthy(&v_t))) {
            v_called_37 = call_text(&v_t, &[crate::lit!("pagination.all")], "t")?;
            v_t_38 = v_called_37.clone();
        } else {
            v_t_38 = crate::lit!("all");
        }
        v_port_39 = adapters::port("immutable.push", &[v_rowsPerPage.clone(), obj(vec![("label", v_t_38.clone()), ("value", n(-1.0_f64))])], "rowsPerPage.push")?;
        v_port_40 = adapters::port("immutable.toArray", &[v_port_39.clone()], "")?;
        v_t_42 = v_port_40.clone();
    } else {
        v_port_41 = adapters::port("immutable.toArray", &[v_rowsPerPage.clone()], "rowsPerPage.toArray")?;
        v_t_42 = v_port_41.clone();
    }
    if truthy(&V::Bool(truthy(&v_t))) {
        v_called_43 = call_text(&v_t, &[crate::lit!("pagination.rows-per-page")], "t")?;
        v_t_44 = v_called_43.clone();
    } else {
        v_t_44 = crate::lit!("per Page");
    }
    if truthy(&V::Bool(truthy(&v_t))) {
        v_called_45 = call_text(&v_t, &[crate::lit!("pagination.rows-per-page")], "t")?;
        v_t_46 = add(&v_called_45, &crate::lit!(":"))?;
    } else {
        v_t_46 = V::Undef;
    }
    v_port_47 = adapters::port("framework.element", &[v_port_36.clone(), obj(vec![("rowsPerPageOptions", v_t_42.clone()), ("colSpan", add(&v_colSize, &n(1.0_f64))?), ("count", (if truthy(&V::Bool(truthy(&v_listSize))) { v_listSize.clone() } else { n(0.0_f64) })), ("rowsPerPage", v_rows.clone()), ("page", v_page.clone()), ("sx", obj(vec![("& .MuiToolbar-root", obj(vec![("overflow", crate::lit!("auto")), ("scrollbarWidth", crate::lit!("thin"))]))])), ("SelectProps", obj(vec![("inputProps", obj(vec![("aria-label", v_t_44.clone())]))])), ("onPageChange", proc_value(p_TableFooter_TableFooterBase_lambda_89, vec![v_setPage.clone()], "")), ("onRowsPerPageChange", proc_value(p_TableFooter_TableFooterBase_lambda_90, vec![v_setPage.clone(), v_setRows.clone()], "")), ("backIconButtonProps", obj(vec![("size", v_btnSize.clone()), ("noFirstPageButton", v_noFirstPageButton.clone())])), ("nextIconButtonProps", obj(vec![("size", v_btnSize.clone()), ("style", obj(vec![("padding", (if truthy(&V::Bool(strict_eq(&v_btnSize, &crate::lit!("small")))) { n(2.0_f64) } else { V::Undef }))])), ("noLastPageButton", v_noLastPageButton.clone())])), ("ActionsComponent", declared_value(proc_value(p_TablePaginationActions_TablePaginationActions, vec![], "TablePaginationActions"), p_TablePaginationActions_TablePaginationActions as ProcFn)), ("labelRowsPerPage", v_t_46.clone()), ("labelDisplayedRows", proc_value(p_TableFooter_TableFooterBase_lambda_91, vec![v_t.clone()], ""))])], "")?;
    v_port_48 = adapters::port("framework.element", &[v_port_26.clone(), V::Null, v_port_35.clone(), v_port_47.clone()], "")?;
    v_value_49 = p_TableFooter_TableFooterErrors_value(&[], &[])?;
    v_port_50 = adapters::port("framework.element", &[v_value_49.clone(), obj(vec![("colSize", v_colSize.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_51 = adapters::port("framework.element", &[v_port_25.clone(), V::Null, v_port_48.clone(), v_port_50.clone()], "")?;
    return Ok(v_port_51.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableFooter (made once)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableFooter.tsx:155#TableFooter (made once)
pub fn p_TableFooter_TableFooter_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("TableFooter_TableFooter_value"))?) {
        return Ok(property(&v_app, &crate::lit!("TableFooter_TableFooter_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_TableFooter_TableFooterBase, vec![], "TableFooterBase"), p_TableFooter_TableFooterBase as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("TableFooter_TableFooter_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("TableFooter_TableFooter_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableHeader (packages/ds-material/src/BaseComponents/Table/TableHeader.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableHeader.tsx:13#TableHeader
pub fn p_TableHeader_TableHeader(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_validItemSchema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_itemsSchema: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_readOnly: V = V::Undef;
    let mut v_scope_8: V = V::Undef;
    let mut v_opt_10: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_opt_12: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_t_15: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_r_20: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_t_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_t_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("validItemSchema"))?;
    v_validItemSchema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("uid"))?;
    v_uid = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("itemsSchema"))?;
    v_itemsSchema = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("readOnly"))?;
    v_readOnly = v_part_7.clone();
    v_scope_8 = obj(vec![]);
    if truthy(&{ let t = V::Bool(strict_eq(&v_itemsSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_itemsSchema) } }) {
        v_opt_10 = V::Undef;
    } else {
        v_port_9 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("prefixItems")], "itemsSchema?.get")?;
        v_opt_10 = v_port_9.clone();
    }
    v_t_16 = v_opt_10.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_16)))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_itemsSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_itemsSchema) } }) {
            v_opt_12 = V::Undef;
        } else {
            v_port_11 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("items")], "itemsSchema?.get")?;
            v_opt_12 = v_port_11.clone();
        }
        v_port_13 = adapters::port("immutable.List.isList", &[v_opt_12.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_13))) {
            v_port_14 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("items")], "itemsSchema.get")?;
            v_t_15 = v_port_14.clone();
        } else {
            v_t_15 = V::Undef;
        }
        v_t_16 = v_t_15.clone();
    }
    v_t_18 = v_t_16.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_18)))) {
        v_port_17 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("properties")], "itemsSchema.get")?;
        v_t_18 = v_port_17.clone();
    }
    let _ = put(&v_scope_8, &crate::lit!("cellSchema"), v_t_18.clone()).map(|_| V::Null)?;
    v_port_19 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("type")], "itemsSchema.get")?;
    v_r_20 = p_schemaTypeIs_schemaTypeIs(&[], &[v_port_19.clone(), crate::lit!("object")])?;
    v_t_22 = v_r_20.clone();
    if truthy(&V::Bool(truthy(&v_t_22))) {
        v_port_21 = adapters::port("immutable.getIn", &[v_itemsSchema.clone(), arr(vec![crate::lit!("rowSortOrder")])], "itemsSchema.getIn")?;
        v_t_22 = (if truthy(&{ let t = V::Bool(strict_eq(&v_port_21, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_21) } }) { V::Undef } else { member(&v_port_21, &crate::lit!("size"))? });
    }
    if truthy(&V::Bool(truthy(&v_t_22))) {
        v_port_23 = adapters::port("immutable.getIn", &[v_itemsSchema.clone(), arr(vec![crate::lit!("rowSortOrder")])], "itemsSchema.getIn")?;
        v_port_24 = adapters::port("immutable.map", &[v_port_23.clone(), proc_value(p_TableHeader_TableHeader_lambda_92, vec![v_scope_8.clone()], "")], "")?;
        let _ = put(&v_scope_8, &crate::lit!("cellSchema"), v_port_24.clone()).map(|_| V::Null)?;
    }
    v_port_25 = adapters::port("@mui/material/TableHead.value.TableHead", &[], "")?;
    if truthy(&V::Bool(truthy(&v_validItemSchema))) {
        v_port_26 = adapters::port("@mui/material/TableRow.value.TableRow", &[], "")?;
        v_port_27 = adapters::port("immutable.map", &[member(&v_scope_8, &crate::lit!("cellSchema"))?, proc_value(p_TableHeader_TableHeader_lambda_93, vec![v_uid.clone(), v_storeKeys.clone(), v_schema.clone()], "")], "cellSchema.map")?;
        v_port_28 = adapters::port("immutable.valueSeq", &[v_port_27.clone()], "")?;
        if truthy(&not(&V::Bool(truthy(&v_readOnly)))) {
            v_port_29 = adapters::port("@mui/material/TableCell.value.TableCell", &[], "")?;
            v_port_30 = adapters::port("framework.element", &[v_port_29.clone(), obj(vec![("sx", obj(vec![("width", crate::lit!("1px"))]))])], "")?;
            v_t_31 = v_port_30.clone();
        } else {
            v_t_31 = V::Null;
        }
        v_port_32 = adapters::port("framework.element", &[v_port_26.clone(), V::Null, v_port_28.clone(), v_t_31.clone()], "")?;
        v_t_33 = v_port_32.clone();
    } else {
        v_t_33 = V::Null;
    }
    v_port_34 = adapters::port("framework.element", &[v_port_25.clone(), V::Null, v_t_33.clone()], "")?;
    return Ok(v_port_34.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TablePaginationActions (packages/ds-material/src/BaseComponents/Table/TablePaginationActions.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TablePaginationActions.tsx:12#TablePaginationActions
pub fn p_TablePaginationActions_TablePaginationActions(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_theme: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_count_: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_page: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_rowsPerPage: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_onPageChange: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_backIconButtonPropsTmp: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_nextIconButtonPropsTmp: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_obj_9: V = V::Undef;
    let mut v_check_10: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_noFirstPageButton: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_backIconButtonProps: V = V::Undef;
    let mut v_obj_13: V = V::Undef;
    let mut v_check_14: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_noLastPageButton: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_nextIconButtonProps: V = V::Undef;
    let mut v_handleFirstPageButtonClick: V = V::Undef;
    let mut v_handleBackButtonClick: V = V::Undef;
    let mut v_handleNextButtonClick: V = V::Undef;
    let mut v_handleLastPageButtonClick: V = V::Undef;
    let mut v_iconStyle: V = V::Undef;
    let mut v_called_17: V = V::Undef;
    let mut v_t_27: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_t_34: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_left_39: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_t_45: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_t_59: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_left_50: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_port_51: V = V::Undef;
    let mut v_port_52: V = V::Undef;
    let mut v_port_53: V = V::Undef;
    let mut v_t_56: V = V::Undef;
    let mut v_port_54: V = V::Undef;
    let mut v_port_55: V = V::Undef;
    let mut v_port_57: V = V::Undef;
    let mut v_port_58: V = V::Undef;
    let mut v_port_60: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_theme = v_port_1.clone();
    v_check_2 = destructure(v_props, &crate::lit!("count"), &crate::lit!("props"))?;
    v_part_3 = member(v_props, &crate::lit!("count"))?;
    v_count_ = v_part_3.clone();
    v_part_4 = member(v_props, &crate::lit!("page"))?;
    v_page = v_part_4.clone();
    v_part_5 = member(v_props, &crate::lit!("rowsPerPage"))?;
    v_rowsPerPage = v_part_5.clone();
    v_part_6 = member(v_props, &crate::lit!("onPageChange"))?;
    v_onPageChange = v_part_6.clone();
    v_part_7 = member(v_props, &crate::lit!("backIconButtonProps"))?;
    v_backIconButtonPropsTmp = v_part_7.clone();
    v_part_8 = member(v_props, &crate::lit!("nextIconButtonProps"))?;
    v_nextIconButtonPropsTmp = v_part_8.clone();
    v_btnSize = (if truthy(&{ let t = V::Bool(strict_eq(&v_backIconButtonPropsTmp, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_backIconButtonPropsTmp) } }) { V::Undef } else { member(&v_backIconButtonPropsTmp, &crate::lit!("size"))? });
    v_obj_9 = (if truthy(&V::Bool(truthy(&v_backIconButtonPropsTmp))) { v_backIconButtonPropsTmp.clone() } else { obj(vec![]) });
    v_check_10 = destructure(&v_obj_9, &crate::lit!("noFirstPageButton"), &crate::lit!("backIconButtonPropsTmp || {}"))?;
    v_part_11 = member(&v_obj_9, &crate::lit!("noFirstPageButton"))?;
    v_noFirstPageButton = v_part_11.clone();
    v_port_12 = adapters::port("js.objectRest", &[v_obj_9.clone(), arr(vec![crate::lit!("noFirstPageButton")])], "")?;
    v_backIconButtonProps = v_port_12.clone();
    v_obj_13 = (if truthy(&V::Bool(truthy(&v_nextIconButtonPropsTmp))) { v_nextIconButtonPropsTmp.clone() } else { obj(vec![]) });
    v_check_14 = destructure(&v_obj_13, &crate::lit!("noLastPageButton"), &crate::lit!("nextIconButtonPropsTmp || {}"))?;
    v_part_15 = member(&v_obj_13, &crate::lit!("noLastPageButton"))?;
    v_noLastPageButton = v_part_15.clone();
    v_port_16 = adapters::port("js.objectRest", &[v_obj_13.clone(), arr(vec![crate::lit!("noLastPageButton")])], "")?;
    v_nextIconButtonProps = v_port_16.clone();
    v_handleFirstPageButtonClick = proc_value(p_TablePaginationActions_TablePaginationActions_lambda_94, vec![v_onPageChange.clone()], "handleFirstPageButtonClick");
    v_handleBackButtonClick = proc_value(p_TablePaginationActions_TablePaginationActions_lambda_95, vec![v_onPageChange.clone(), v_page.clone()], "handleBackButtonClick");
    v_handleNextButtonClick = proc_value(p_TablePaginationActions_TablePaginationActions_lambda_96, vec![v_onPageChange.clone(), v_page.clone()], "handleNextButtonClick");
    v_handleLastPageButtonClick = proc_value(p_TablePaginationActions_TablePaginationActions_lambda_97, vec![v_onPageChange.clone(), v_count_.clone(), v_rowsPerPage.clone()], "handleLastPageButtonClick");
    v_iconStyle = obj(vec![("padding", (if truthy(&V::Bool(strict_eq(&v_btnSize, &crate::lit!("small")))) { n(2.0_f64) } else { V::Undef }))]);
    v_called_17 = method_call(&v_theme, &crate::lit!("spacing"), &[n(2.5_f64)], false, false, "theme.spacing")?;
    if truthy(&V::Bool(truthy(&v_noFirstPageButton))) {
        v_t_27 = V::Null;
    } else {
        v_port_18 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
        v_port_19 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("pagination.first-page"))])], "")?;
        if truthy(&V::Bool(strict_eq(&member(&v_theme, &crate::lit!("direction"))?, &crate::lit!("rtl")))) {
            v_port_20 = adapters::port("@mui/icons-material/LastPage.value.LastPageIcon", &[], "")?;
            v_port_21 = adapters::port("framework.element", &[v_port_20.clone(), obj(vec![("style", v_iconStyle.clone())])], "")?;
            v_t_24 = v_port_21.clone();
        } else {
            v_port_22 = adapters::port("@mui/icons-material/FirstPage.value.FirstPageIcon", &[], "")?;
            v_port_23 = adapters::port("framework.element", &[v_port_22.clone(), obj(vec![("style", v_iconStyle.clone())])], "")?;
            v_t_24 = v_port_23.clone();
        }
        v_port_25 = adapters::port("framework.element", &[declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), obj(vec![("title", v_port_19.clone())]), v_t_24.clone()], "")?;
        v_port_26 = adapters::port("framework.element", &[v_port_18.clone(), obj(vec![("onClick", v_handleFirstPageButtonClick.clone()), ("disabled", V::Bool(strict_eq(&v_page, &n(0.0_f64)))), ("size", v_btnSize.clone())]), v_port_25.clone()], "")?;
        v_t_27 = v_port_26.clone();
    }
    v_port_28 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
    v_port_29 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("pagination.prev-page"))])], "")?;
    if truthy(&V::Bool(strict_eq(&member(&v_theme, &crate::lit!("direction"))?, &crate::lit!("rtl")))) {
        v_port_30 = adapters::port("@mui/icons-material/KeyboardArrowRight.value.KeyboardArrowRight", &[], "")?;
        v_port_31 = adapters::port("framework.element", &[v_port_30.clone(), obj(vec![("style", v_iconStyle.clone())])], "")?;
        v_t_34 = v_port_31.clone();
    } else {
        v_port_32 = adapters::port("@mui/icons-material/KeyboardArrowLeft.value.KeyboardArrowLeft", &[], "")?;
        v_port_33 = adapters::port("framework.element", &[v_port_32.clone(), obj(vec![("style", v_iconStyle.clone())])], "")?;
        v_t_34 = v_port_33.clone();
    }
    v_port_35 = adapters::port("framework.element", &[declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), obj(vec![("title", v_port_29.clone())]), v_t_34.clone()], "")?;
    v_port_36 = adapters::port("framework.element", &[v_port_28.clone(), merge_maps(&arr(vec![obj(vec![("onClick", v_handleBackButtonClick.clone()), ("disabled", V::Bool(strict_eq(&v_page, &n(0.0_f64)))), ("size", v_btnSize.clone())]), v_backIconButtonProps.clone()]))?, v_port_35.clone()], "")?;
    v_port_37 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
    v_left_39 = v_page.clone();
    v_port_38 = adapters::port("js.Math.ceil", &[(match (&v_count_, &v_rowsPerPage,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) / (*scalar_1))), _ => arith("div", &v_count_, &v_rowsPerPage)? })], "Math.ceil")?;
    v_port_40 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("pagination.next-page"))])], "")?;
    if truthy(&V::Bool(strict_eq(&member(&v_theme, &crate::lit!("direction"))?, &crate::lit!("rtl")))) {
        v_port_41 = adapters::port("@mui/icons-material/KeyboardArrowLeft.value.KeyboardArrowLeft", &[], "")?;
        v_port_42 = adapters::port("framework.element", &[v_port_41.clone(), obj(vec![("style", v_iconStyle.clone())])], "")?;
        v_t_45 = v_port_42.clone();
    } else {
        v_port_43 = adapters::port("@mui/icons-material/KeyboardArrowRight.value.KeyboardArrowRight", &[], "")?;
        v_port_44 = adapters::port("framework.element", &[v_port_43.clone(), obj(vec![("style", v_iconStyle.clone())])], "")?;
        v_t_45 = v_port_44.clone();
    }
    v_port_46 = adapters::port("framework.element", &[declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), obj(vec![("title", v_port_40.clone())]), v_t_45.clone()], "")?;
    v_port_47 = adapters::port("framework.element", &[v_port_37.clone(), merge_maps(&arr(vec![obj(vec![("onClick", v_handleNextButtonClick.clone()), ("disabled", (match (&v_left_39, &v_port_38,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) >= ((*scalar_1) - 1.0_f64))), _ => compare("ge", &v_left_39, &arith("sub", &v_port_38, &n(1.0_f64))?)? })), ("style", obj(vec![("padding", (if truthy(&V::Bool(strict_eq(&v_btnSize, &crate::lit!("small")))) { n(2.0_f64) } else { V::Undef }))])), ("size", v_btnSize.clone())]), v_nextIconButtonProps.clone()]))?, v_port_46.clone()], "")?;
    if truthy(&V::Bool(truthy(&v_noLastPageButton))) {
        v_t_59 = V::Null;
    } else {
        v_port_48 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
        v_left_50 = v_page.clone();
        v_port_49 = adapters::port("js.Math.ceil", &[(match (&v_count_, &v_rowsPerPage,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) / (*scalar_1))), _ => arith("div", &v_count_, &v_rowsPerPage)? })], "Math.ceil")?;
        v_port_51 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("pagination.last-page"))])], "")?;
        if truthy(&V::Bool(strict_eq(&member(&v_theme, &crate::lit!("direction"))?, &crate::lit!("rtl")))) {
            v_port_52 = adapters::port("@mui/icons-material/FirstPage.value.FirstPageIcon", &[], "")?;
            v_port_53 = adapters::port("framework.element", &[v_port_52.clone(), obj(vec![("style", v_iconStyle.clone())])], "")?;
            v_t_56 = v_port_53.clone();
        } else {
            v_port_54 = adapters::port("@mui/icons-material/LastPage.value.LastPageIcon", &[], "")?;
            v_port_55 = adapters::port("framework.element", &[v_port_54.clone(), obj(vec![("style", v_iconStyle.clone())])], "")?;
            v_t_56 = v_port_55.clone();
        }
        v_port_57 = adapters::port("framework.element", &[declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), obj(vec![("title", v_port_51.clone())]), v_t_56.clone()], "")?;
        v_port_58 = adapters::port("framework.element", &[v_port_48.clone(), obj(vec![("onClick", v_handleLastPageButtonClick.clone()), ("disabled", (match (&v_left_50, &v_port_49,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) >= ((*scalar_1) - 1.0_f64))), _ => compare("ge", &v_left_50, &arith("sub", &v_port_49, &n(1.0_f64))?)? })), ("size", v_btnSize.clone()), ("style", obj(vec![("padding", (if truthy(&V::Bool(strict_eq(&v_btnSize, &crate::lit!("small")))) { n(2.0_f64) } else { V::Undef }))]))]), v_port_57.clone()], "")?;
        v_t_59 = v_port_58.clone();
    }
    v_port_60 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("style", obj(vec![("flexShrink", n(0.0_f64)), ("marginLeft", v_called_17.clone())]))]), v_t_27.clone(), v_port_36.clone(), v_port_47.clone(), v_t_59.clone()], "")?;
    return Ok(v_port_60.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRendererBase (packages/ds-material/src/BaseComponents/Table/TableRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRenderer.tsx:17#TableRendererBase
pub fn p_TableRenderer_TableRendererBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_TableRowRenderer: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_TableFooter: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_TableHeader: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_listSize: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_t: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_noFirstPageButton: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_noLastPageButton: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_btnAddShowLabel: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_btnAddStyle: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_rowsPerPage: V = V::Undef;
    let mut v_part_18: V = V::Undef;
    let mut v_rowsShowAll: V = V::Undef;
    let mut v_part_19: V = V::Undef;
    let mut v_btnSizeProp: V = V::Undef;
    let mut v_part_20: V = V::Undef;
    let mut v_btnVariantProp: V = V::Undef;
    let mut v_part_21: V = V::Undef;
    let mut v_btnColorProp: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_r_23: V = V::Undef;
    let mut v_check_24: V = V::Undef;
    let mut v_part_25: V = V::Undef;
    let mut v_resource: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_done_28: V = V::Undef;
    let mut v_part_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_page: V = V::Undef;
    let mut v_part_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_setPage: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_done_37: V = V::Undef;
    let mut v_part_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_rows: V = V::Undef;
    let mut v_part_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_setRows: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_t_44: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_t_46: V = V::Undef;
    let mut v_btnVariant: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_t_48: V = V::Undef;
    let mut v_btnColor: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_dense: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_itemsSchema: V = V::Undef;
    let mut v_port_51: V = V::Undef;
    let mut v_readOnly: V = V::Undef;
    let mut v_currentRows: V = V::Undef;
    let mut v_currentRowsStartVisible: V = V::Undef;
    let mut v_t_61: V = V::Undef;
    let mut v_opt_53: V = V::Undef;
    let mut v_port_52: V = V::Undef;
    let mut v_t_57: V = V::Undef;
    let mut v_opt_55: V = V::Undef;
    let mut v_port_54: V = V::Undef;
    let mut v_port_56: V = V::Undef;
    let mut v_t_60: V = V::Undef;
    let mut v_opt_59: V = V::Undef;
    let mut v_port_58: V = V::Undef;
    let mut v_validItemSchema: V = V::Undef;
    let mut v_opt_63: V = V::Undef;
    let mut v_port_62: V = V::Undef;
    let mut v_opt_65: V = V::Undef;
    let mut v_port_64: V = V::Undef;
    let mut v_t_73: V = V::Undef;
    let mut v_opt_67: V = V::Undef;
    let mut v_port_66: V = V::Undef;
    let mut v_port_68: V = V::Undef;
    let mut v_port_69: V = V::Undef;
    let mut v_opt_71: V = V::Undef;
    let mut v_port_70: V = V::Undef;
    let mut v_t_72: V = V::Undef;
    let mut v_t_79: V = V::Undef;
    let mut v_port_74: V = V::Undef;
    let mut v_opt_76: V = V::Undef;
    let mut v_port_75: V = V::Undef;
    let mut v_opt_78: V = V::Undef;
    let mut v_port_77: V = V::Undef;
    let mut v_visibleCols: V = V::Undef;
    let mut v_port_80: V = V::Undef;
    let mut v_port_81: V = V::Undef;
    let mut v_port_82: V = V::Undef;
    let mut v_t_83: V = V::Undef;
    let mut v_port_84: V = V::Undef;
    let mut v_port_85: V = V::Undef;
    let mut v_port_86: V = V::Undef;
    let mut v_port_87: V = V::Undef;
    let mut v_port_88: V = V::Undef;
    let mut v_called_89: V = V::Undef;
    let mut v_port_90: V = V::Undef;
    let mut v_t_91: V = V::Undef;
    let mut v_port_92: V = V::Undef;
    let mut v_t_93: V = V::Undef;
    let mut v_port_94: V = V::Undef;
    let mut v_port_95: V = V::Undef;
    let mut v_port_96: V = V::Undef;
    let mut v_port_97: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("TableRowRenderer"))?;
    v_TableRowRenderer = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("TableFooter"))?;
    v_TableFooter = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("TableHeader"))?;
    v_TableHeader = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("listSize"))?;
    v_listSize = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("t"))?;
    v_t = v_part_12.clone();
    v_part_13 = member(v_arg_0, &crate::lit!("noFirstPageButton"))?;
    v_noFirstPageButton = v_part_13.clone();
    v_part_14 = member(v_arg_0, &crate::lit!("noLastPageButton"))?;
    v_noLastPageButton = v_part_14.clone();
    v_part_15 = member(v_arg_0, &crate::lit!("btnAddShowLabel"))?;
    v_btnAddShowLabel = v_part_15.clone();
    v_part_16 = member(v_arg_0, &crate::lit!("btnAddStyle"))?;
    v_btnAddStyle = v_part_16.clone();
    v_part_17 = member(v_arg_0, &crate::lit!("rowsPerPage"))?;
    v_rowsPerPage = v_part_17.clone();
    v_part_18 = member(v_arg_0, &crate::lit!("rowsShowAll"))?;
    v_rowsShowAll = v_part_18.clone();
    v_part_19 = member(v_arg_0, &crate::lit!("btnSize"))?;
    v_btnSizeProp = v_part_19.clone();
    v_part_20 = member(v_arg_0, &crate::lit!("btnVariant"))?;
    v_btnVariantProp = v_part_20.clone();
    v_part_21 = member(v_arg_0, &crate::lit!("btnColor"))?;
    v_btnColorProp = v_part_21.clone();
    v_port_22 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_22.clone();
    v_r_23 = p_SchemaResourceProvider_useSchemaResource(&[], &[])?;
    v_check_24 = destructure(&v_r_23, &crate::lit!("resource"), &V::Null)?;
    v_part_25 = member(&v_r_23, &crate::lit!("resource"))?;
    v_resource = v_part_25.clone();
    v_port_26 = or_not_iterable(adapters::port("react.useState", &[n(0.0_f64)], "React.useState"))?;
    v_port_27 = adapters::port("js.iterator", &[v_port_26.clone()], "")?;
    v_done_28 = V::Bool(false);
    v_part_29 = V::Undef;
    if truthy(&not(&v_done_28)) {
        v_port_30 = adapters::port("js.next", &[v_port_27.clone()], "")?;
        if truthy(&member(&v_port_30, &crate::lit!("done"))?) {
            v_done_28 = V::Bool(true);
        } else {
            v_part_29 = member(&v_port_30, &crate::lit!("value"))?;
        }
    }
    v_page = v_part_29.clone();
    v_part_31 = V::Undef;
    if truthy(&not(&v_done_28)) {
        v_port_32 = adapters::port("js.next", &[v_port_27.clone()], "")?;
        if truthy(&member(&v_port_32, &crate::lit!("done"))?) {
            v_done_28 = V::Bool(true);
        } else {
            v_part_31 = member(&v_port_32, &crate::lit!("value"))?;
        }
    }
    v_setPage = v_part_31.clone();
    if truthy(&not(&v_done_28)) {
        v_port_33 = adapters::port("js.iteratorClose", &[v_port_27.clone()], "")?;
    }
    v_port_34 = adapters::port("immutable.first", &[v_rowsPerPage.clone()], "rowsPerPage.first")?;
    v_port_35 = or_not_iterable(adapters::port("react.useState", &[(if truthy(&V::Bool(truthy(&v_port_34))) { v_port_34.clone() } else { n(5.0_f64) })], "React.useState"))?;
    v_port_36 = adapters::port("js.iterator", &[v_port_35.clone()], "")?;
    v_done_37 = V::Bool(false);
    v_part_38 = V::Undef;
    if truthy(&not(&v_done_37)) {
        v_port_39 = adapters::port("js.next", &[v_port_36.clone()], "")?;
        if truthy(&member(&v_port_39, &crate::lit!("done"))?) {
            v_done_37 = V::Bool(true);
        } else {
            v_part_38 = member(&v_port_39, &crate::lit!("value"))?;
        }
    }
    v_rows = v_part_38.clone();
    v_part_40 = V::Undef;
    if truthy(&not(&v_done_37)) {
        v_port_41 = adapters::port("js.next", &[v_port_36.clone()], "")?;
        if truthy(&member(&v_port_41, &crate::lit!("done"))?) {
            v_done_37 = V::Bool(true);
        } else {
            v_part_40 = member(&v_port_41, &crate::lit!("value"))?;
        }
    }
    v_setRows = v_part_40.clone();
    if truthy(&not(&v_done_37)) {
        v_port_42 = adapters::port("js.iteratorClose", &[v_port_36.clone()], "")?;
    }
    v_port_43 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?;
    v_t_44 = (if truthy(&V::Bool(truthy(&v_port_43))) { v_port_43.clone() } else { v_btnSizeProp.clone() });
    v_btnSize = (if truthy(&V::Bool(truthy(&v_t_44))) { v_t_44.clone() } else { crate::lit!("small") });
    v_port_45 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnVariant")])], "schema.getIn")?;
    v_t_46 = (if truthy(&V::Bool(truthy(&v_port_45))) { v_port_45.clone() } else { v_btnVariantProp.clone() });
    v_btnVariant = (if truthy(&V::Bool(truthy(&v_t_46))) { v_t_46.clone() } else { V::Undef });
    v_port_47 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnColor")])], "schema.getIn")?;
    v_t_48 = (if truthy(&V::Bool(truthy(&v_port_47))) { v_port_47.clone() } else { v_btnColorProp.clone() });
    v_btnColor = (if truthy(&V::Bool(truthy(&v_t_48))) { v_t_48.clone() } else { V::Undef });
    v_port_49 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")])], "schema.getIn")?;
    v_dense = (if truthy(&V::Bool(truthy(&v_port_49))) { v_port_49.clone() } else { V::Bool(false) });
    v_port_50 = adapters::port("react.useMemo", &[proc_value(p_TableRenderer_TableRendererBase_lambda_98, vec![v_schema.clone(), v_resource.clone()], ""), arr(vec![v_schema.clone(), v_resource.clone()])], "React.useMemo")?;
    v_itemsSchema = v_port_50.clone();
    v_port_51 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_readOnly = v_port_51.clone();
    v_currentRows = (if truthy(&V::Bool(strict_eq(&v_rows, &n(-1.0_f64)))) { (if truthy(&V::Bool(truthy(&v_listSize))) { v_listSize.clone() } else { n(0.0_f64) }) } else { v_rows.clone() });
    v_currentRowsStartVisible = (match (&v_page, &v_currentRows,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) * (*scalar_1))), _ => arith("mul", &v_page, &v_currentRows)? });
    v_t_61 = v_itemsSchema.clone();
    if truthy(&V::Bool(truthy(&v_t_61))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_itemsSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_itemsSchema) } }) {
            v_opt_53 = V::Undef;
        } else {
            v_port_52 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("prefixItems")], "itemsSchema?.get")?;
            v_opt_53 = v_port_52.clone();
        }
        v_t_57 = v_opt_53.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_57)))) {
            if truthy(&{ let t = V::Bool(strict_eq(&v_itemsSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_itemsSchema) } }) {
                v_opt_55 = V::Undef;
            } else {
                v_port_54 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("items")], "itemsSchema?.get")?;
                v_opt_55 = v_port_54.clone();
            }
            v_port_56 = adapters::port("immutable.List.isList", &[v_opt_55.clone()], "List.isList")?;
            v_t_57 = v_port_56.clone();
        }
        v_t_60 = v_t_57.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_60)))) {
            if truthy(&{ let t = V::Bool(strict_eq(&v_itemsSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_itemsSchema) } }) {
                v_opt_59 = V::Undef;
            } else {
                v_port_58 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("properties")], "itemsSchema?.get")?;
                v_opt_59 = v_port_58.clone();
            }
            v_t_60 = v_opt_59.clone();
        }
        v_t_61 = v_t_60.clone();
    }
    v_validItemSchema = v_t_61.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_itemsSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_itemsSchema) } }) {
        v_opt_63 = V::Undef;
    } else {
        v_port_62 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("prefixItems")], "itemsSchema?.get")?;
        v_opt_63 = v_port_62.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_opt_63, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_63) } }) {
        v_opt_65 = V::Undef;
    } else {
        v_port_64 = adapters::port("immutable.filter", &[v_opt_63.clone(), proc_value(p_TableRenderer_TableRendererBase_lambda_99, vec![], "")], "")?;
        v_opt_65 = v_port_64.clone();
    }
    v_t_73 = v_opt_65.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_73)))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_itemsSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_itemsSchema) } }) {
            v_opt_67 = V::Undef;
        } else {
            v_port_66 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("items")], "itemsSchema?.get")?;
            v_opt_67 = v_port_66.clone();
        }
        v_port_68 = adapters::port("immutable.List.isList", &[v_opt_67.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_68))) {
            v_port_69 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("items")], "itemsSchema.get")?;
            if truthy(&{ let t = V::Bool(strict_eq(&v_port_69, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_69) } }) {
                v_opt_71 = V::Undef;
            } else {
                v_port_70 = adapters::port("immutable.filter", &[v_port_69.clone(), proc_value(p_TableRenderer_TableRendererBase_lambda_100, vec![], "")], "")?;
                v_opt_71 = v_port_70.clone();
            }
            v_t_72 = v_opt_71.clone();
        } else {
            v_t_72 = V::Undef;
        }
        v_t_73 = v_t_72.clone();
    }
    v_t_79 = v_t_73.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_79)))) {
        v_port_74 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("properties")], "itemsSchema.get")?;
        if truthy(&{ let t = V::Bool(strict_eq(&v_port_74, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_74) } }) {
            v_opt_76 = V::Undef;
        } else {
            v_port_75 = adapters::port("immutable.filter", &[v_port_74.clone(), proc_value(p_TableRenderer_TableRendererBase_lambda_101, vec![], "")], "")?;
            v_opt_76 = v_port_75.clone();
        }
        if truthy(&{ let t = V::Bool(strict_eq(&v_port_74, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_74) } }) {
            v_opt_78 = V::Undef;
        } else {
            v_port_77 = adapters::port("immutable.keySeq", &[v_opt_76.clone()], "")?;
            v_opt_78 = v_port_77.clone();
        }
        v_t_79 = v_opt_78.clone();
    }
    v_visibleCols = v_t_79.clone();
    v_port_80 = adapters::port("framework.fragment", &[], "")?;
    v_port_81 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], "schema.getIn")?;
    if truthy(&not(&V::Bool(truthy(&v_port_81)))) {
        v_port_82 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_t_83 = v_port_82.clone();
    } else {
        v_t_83 = V::Null;
    }
    v_port_84 = adapters::port("@mui/material/TableContainer.value.TableContainer", &[], "")?;
    v_port_85 = adapters::port("@mui/material/Table.value.MuiTable", &[], "")?;
    v_port_86 = adapters::port("framework.element", &[v_TableHeader.clone(), obj(vec![("uid", v_uid.clone()), ("validItemSchema", v_validItemSchema.clone()), ("itemsSchema", v_itemsSchema.clone()), ("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone()), ("dense", v_dense.clone()), ("readOnly", v_readOnly.clone())])], "")?;
    v_port_87 = adapters::port("@mui/material/TableBody.value.TableBody", &[], "")?;
    if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_validItemSchema))) { v_listSize.clone() } else { v_validItemSchema.clone() })))) {
        v_port_88 = adapters::port("js.Array", &[v_listSize.clone()], "Array")?;
        v_called_89 = method_call(&v_port_88, &crate::lit!("fill"), &[V::Null], false, false, "")?;
        v_port_90 = adapters::port("immutable.map", &[v_called_89.clone(), proc_value(p_TableRenderer_TableRendererBase_lambda_102, vec![v_currentRowsStartVisible.clone(), v_currentRows.clone(), v_TableRowRenderer.clone(), v_storeKeys.clone(), v_itemsSchema.clone(), v_schema.clone(), v_binding.clone(), v_setPage.clone(), v_rows.clone(), v_required.clone(), v_uid.clone(), v_dense.clone()], "")], "")?;
        v_t_91 = v_port_90.clone();
    } else {
        v_t_91 = V::Null;
    }
    v_port_92 = adapters::port("framework.element", &[v_port_87.clone(), V::Null, v_t_91.clone()], "")?;
    v_t_93 = (if truthy(&{ let t = V::Bool(strict_eq(&v_visibleCols, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_visibleCols) } }) { V::Undef } else { member(&v_visibleCols, &crate::lit!("size"))? });
    v_port_94 = adapters::port("framework.element", &[v_TableFooter.clone(), obj(vec![("colSize", (if truthy(&V::Bool(truthy(&v_t_93))) { v_t_93.clone() } else { n(0.0_f64) })), ("t", v_t.clone()), ("listSize", v_listSize.clone()), ("listSizeCurrent", v_listSize.clone()), ("btnSize", v_btnSize.clone()), ("btnVariant", v_btnVariant.clone()), ("btnColor", v_btnColor.clone()), ("btnShowLabel", v_btnAddShowLabel.clone()), ("btnStyle", v_btnAddStyle.clone()), ("schema", v_schema.clone()), ("setPage", v_setPage.clone()), ("page", v_page.clone()), ("setRows", v_setRows.clone()), ("rows", v_rows.clone()), ("storeKeys", v_storeKeys.clone()), ("showValidity", v_showValidity.clone()), ("onChange", v_onChange.clone()), ("dense", v_dense.clone()), ("readOnly", v_readOnly.clone()), ("rowsPerPage", v_rowsPerPage.clone()), ("rowsShowAll", v_rowsShowAll.clone()), ("noFirstPageButton", v_noFirstPageButton.clone()), ("noLastPageButton", v_noLastPageButton.clone())])], "")?;
    v_port_95 = adapters::port("framework.element", &[v_port_85.clone(), obj(vec![("size", (if truthy(&V::Bool(truthy(&v_dense))) { crate::lit!("small") } else { crate::lit!("medium") }))]), v_port_86.clone(), v_port_92.clone(), v_port_94.clone()], "")?;
    v_port_96 = adapters::port("framework.element", &[v_port_84.clone(), V::Null, v_port_95.clone()], "")?;
    v_port_97 = adapters::port("framework.element", &[v_port_80.clone(), V::Null, v_t_83.clone(), v_port_96.clone()], "")?;
    return Ok(v_port_97.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRendererBaseMemo (made once)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRenderer.tsx:142#TableRendererBaseMemo (made once)
pub fn p_TableRenderer_TableRendererBaseMemo_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("TableRenderer_TableRendererBaseMemo_value"))?) {
        return Ok(property(&v_app, &crate::lit!("TableRenderer_TableRendererBaseMemo_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_TableRenderer_TableRendererBase, vec![], "TableRendererBase"), p_TableRenderer_TableRendererBase as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("TableRenderer_TableRendererBaseMemo_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("TableRenderer_TableRendererBaseMemo_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRendererExtractor (packages/ds-material/src/BaseComponents/Table/TableRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRenderer.tsx:144#TableRendererExtractor
pub fn p_TableRenderer_TableRendererExtractor(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_internalValue: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_value_7: V = V::Undef;
    let mut v_value_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("internalValue"))?;
    v_internalValue = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_5.clone();
    v_port_6 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("value"), crate::lit!("internalValue"), crate::lit!("errors"), crate::lit!("valid")])], "")?;
    v_props = v_port_6.clone();
    v_value_7 = p_TableContext_TableContext_value(&[], &[])?;
    v_value_8 = p_TableRenderer_TableRendererBaseMemo_value(&[], &[])?;
    v_port_9 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
    if truthy(&V::Bool(truthy(&v_port_9))) {
        v_port_10 = adapters::port("immutable.size", &[v_value.clone()], "")?;
        v_t_11 = v_port_10.clone();
    } else {
        v_t_11 = n(0.0_f64);
    }
    v_port_12 = adapters::port("framework.element", &[v_value_8.clone(), merge_maps(&arr(vec![v_props.clone(), obj(vec![("listSize", v_t_11.clone())])]))?], "")?;
    v_port_13 = adapters::port("framework.element", &[member(&v_value_7, &crate::lit!("Provider"))?, obj(vec![("value", obj(vec![("errors", v_errors.clone()), ("valid", v_valid.clone())]))]), v_port_12.clone()], "")?;
    return Ok(v_port_13.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRendererMemo (made once)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRenderer.tsx:164#TableRendererMemo (made once)
pub fn p_TableRenderer_TableRendererMemo_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("TableRenderer_TableRendererMemo_value"))?) {
        return Ok(property(&v_app, &crate::lit!("TableRenderer_TableRendererMemo_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_TableRenderer_TableRendererExtractor, vec![], "TableRendererExtractor"), p_TableRenderer_TableRendererExtractor as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("TableRenderer_TableRendererMemo_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("TableRenderer_TableRendererMemo_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRenderer (made once)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRenderer.tsx:165#TableRenderer (made once)
pub fn p_TableRenderer_TableRenderer_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("TableRenderer_TableRenderer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("TableRenderer_TableRenderer_value"))?);
    } else {
        v_value_1 = p_TableRenderer_TableRendererMemo_value(&[], &[])?;
        v_r_2 = p_extractValue_extractValue(&[], &[v_value_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("TableRenderer_TableRenderer_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("TableRenderer_TableRenderer_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRowActionDelete (packages/ds-material/src/BaseComponents/Table/TableRowActionDelete.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRowActionDelete.tsx:21#TableRowActionDelete
pub fn p_TableRowActionDelete_TableRowActionDelete(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_showRows: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_setPage: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_index: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_deleteOnEmpty: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_prop_10: V = V::Undef;
    let mut v_opt_12: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("onChange"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("showRows"))?;
    if truthy(&is_undefined(&v_part_4)) {
        v_part_4 = n(0.0_f64);
    }
    v_showRows = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("setPage"))?;
    v_setPage = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("index"))?;
    v_index = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("deleteOnEmpty"))?;
    v_deleteOnEmpty = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_8.clone();
    v_port_9 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
    v_prop_10 = proc_value(p_TableRowActionDelete_TableRowActionDelete_lambda_103, vec![v_onChange.clone(), v_storeKeys.clone(), v_index.clone(), v_showRows.clone(), v_setPage.clone(), v_deleteOnEmpty.clone()], "");
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_12 = V::Undef;
    } else {
        v_port_11 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("tableActionLabels")], "schema?.get")?;
        v_opt_12 = v_port_11.clone();
    }
    v_port_13 = adapters::port("immutable.Map", &[obj(vec![("actionLabels", v_opt_12.clone())])], "Map")?;
    v_port_14 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.remove-row")), ("context", v_port_13.clone())])], "")?;
    v_port_15 = adapters::port("@mui/icons-material/Delete.value.Delete", &[], "")?;
    v_port_16 = adapters::port("framework.element", &[v_port_15.clone(), obj(vec![("fontSize", crate::lit!("inherit")), ("style", obj(vec![("margin", n(2.0_f64))]))])], "")?;
    v_port_17 = adapters::port("framework.element", &[declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), obj(vec![("title", v_port_14.clone())]), v_port_16.clone()], "")?;
    v_port_18 = adapters::port("framework.element", &[v_port_9.clone(), obj(vec![("color", crate::lit!("inherit")), ("onClick", v_prop_10.clone()), ("size", crate::lit!("small"))]), v_port_17.clone()], "")?;
    return Ok(v_port_18.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRowRenderer (packages/ds-material/src/BaseComponents/Table/TableRowRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRowRenderer.tsx:25#TableRowRenderer
pub fn p_TableRowRenderer_TableRowRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_parentSchema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_dense: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_setPage: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_showRows: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_requiredList: V = V::Undef;
    let mut v_scope_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_theme: V = V::Undef;
    let mut v_r_15: V = V::Undef;
    let mut v_styles: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_opt_18: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_opt_26: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_readOnly: V = V::Undef;
    let mut v_opt_28: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_deleteOnEmpty: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_r_30: V = V::Undef;
    let mut v_t_32: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_t_37: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_GroupRenderer: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_t_45: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("parentSchema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("parentSchema"))?;
    v_parentSchema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("uid"))?;
    v_uid = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("dense"))?;
    v_dense = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("setPage"))?;
    v_setPage = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("showRows"))?;
    v_showRows = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("requiredList"))?;
    v_requiredList = v_part_12.clone();
    v_scope_13 = obj(vec![]);
    v_port_14 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_theme = v_port_14.clone();
    v_r_15 = p_TableRowRenderer_useStyles(&[], &[v_theme.clone(), obj(vec![("dense", v_dense.clone())])])?;
    v_styles = v_r_15.clone();
    v_port_16 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("prefixItems")], "schema.get")?;
    v_t_22 = v_port_16.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_22)))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_18 = V::Undef;
        } else {
            v_port_17 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema?.get")?;
            v_opt_18 = v_port_17.clone();
        }
        v_port_19 = adapters::port("immutable.List.isList", &[v_opt_18.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_19))) {
            v_port_20 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?;
            v_t_21 = v_port_20.clone();
        } else {
            v_t_21 = V::Undef;
        }
        v_t_22 = v_t_21.clone();
    }
    v_t_24 = v_t_22.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_24)))) {
        v_port_23 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("properties")], "schema.get")?;
        v_t_24 = v_port_23.clone();
    }
    let _ = put(&v_scope_13, &crate::lit!("cellSchema"), v_t_24.clone()).map(|_| V::Null)?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_parentSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_parentSchema) } }) {
        v_opt_26 = V::Undef;
    } else {
        v_port_25 = adapters::port("immutable.get", &[v_parentSchema.clone(), crate::lit!("readOnly")], "parentSchema?.get")?;
        v_opt_26 = v_port_25.clone();
    }
    v_readOnly = V::Bool(truthy(&v_opt_26));
    if truthy(&{ let t = V::Bool(strict_eq(&v_parentSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_parentSchema) } }) {
        v_opt_28 = V::Undef;
    } else {
        v_port_27 = adapters::port("immutable.get", &[v_parentSchema.clone(), crate::lit!("deleteOnEmpty")], "parentSchema?.get")?;
        v_opt_28 = v_port_27.clone();
    }
    v_deleteOnEmpty = (if truthy(&V::Bool(truthy(&v_opt_28))) { v_opt_28.clone() } else { v_requiredList.clone() });
    v_port_29 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("type")], "schema.get")?;
    v_r_30 = p_schemaTypeIs_schemaTypeIs(&[], &[v_port_29.clone(), crate::lit!("object")])?;
    v_t_32 = v_r_30.clone();
    if truthy(&V::Bool(truthy(&v_t_32))) {
        v_port_31 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("rowSortOrder")])], "schema.getIn")?;
        v_t_32 = (if truthy(&{ let t = V::Bool(strict_eq(&v_port_31, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_31) } }) { V::Undef } else { member(&v_port_31, &crate::lit!("size"))? });
    }
    if truthy(&V::Bool(truthy(&v_t_32))) {
        v_port_33 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
        let _ = put(&v_scope_13, &crate::lit!("orderedCellSchema"), v_port_33.clone()).map(|_| V::Null)?;
        v_port_34 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("rowSortOrder")])], "schema.getIn")?;
        v_port_35 = adapters::port("immutable.forEach", &[v_port_34.clone(), proc_value(p_TableRowRenderer_TableRowRenderer_lambda_104, vec![v_scope_13.clone()], "")], "")?;
        let _ = put(&v_scope_13, &crate::lit!("cellSchema"), member(&v_scope_13, &crate::lit!("orderedCellSchema"))?).map(|_| V::Null)?;
    }
    v_t_37 = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("GroupRenderer"))? });
    if truthy(&not(&V::Bool(truthy(&v_t_37)))) {
        v_port_36 = adapters::port("react.value.Fragment", &[], "")?;
        v_t_37 = v_port_36.clone();
    }
    v_GroupRenderer = v_t_37.clone();
    v_port_38 = adapters::port("@mui/material/TableRow.value.TableRow", &[], "")?;
    v_port_39 = adapters::port("immutable.map", &[member(&v_scope_13, &crate::lit!("cellSchema"))?, proc_value(p_TableRowRenderer_TableRowRenderer_lambda_105, vec![v_storeKeys.clone(), v_schema.clone(), v_styles.clone(), v_GroupRenderer.clone(), v_showValidity.clone(), v_readOnly.clone(), v_binding.clone(), v_uid.clone()], "")], "cellSchema.map")?;
    v_port_40 = adapters::port("immutable.valueSeq", &[v_port_39.clone()], "")?;
    if truthy(&not(&V::Bool(truthy(&v_readOnly)))) {
        v_port_41 = adapters::port("@mui/material/TableCell.value.TableCell", &[], "")?;
        v_port_42 = adapters::port("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?;
        v_port_43 = adapters::port("framework.element", &[declared_value(proc_value(p_TableRowActionDelete_TableRowActionDelete, vec![], "TableRowActionDelete"), p_TableRowActionDelete_TableRowActionDelete as ProcFn), obj(vec![("storeKeys", v_storeKeys.clone()), ("onChange", v_onChange.clone()), ("setPage", v_setPage.clone()), ("index", v_port_42.clone()), ("deleteOnEmpty", v_deleteOnEmpty.clone()), ("showRows", v_showRows.clone()), ("schema", v_parentSchema.clone())])], "")?;
        v_port_44 = adapters::port("framework.element", &[v_port_41.clone(), obj(vec![("sx", merge_maps(&arr(vec![v_styles.clone(), obj(vec![("width", crate::lit!("1px"))])]))?)]), v_port_43.clone()], "")?;
        v_t_45 = v_port_44.clone();
    } else {
        v_t_45 = V::Null;
    }
    v_port_46 = adapters::port("framework.element", &[v_port_38.clone(), V::Null, v_port_40.clone(), v_t_45.clone()], "")?;
    return Ok(v_port_46.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GenericListContent (packages/ds-material/src/BaseComponents/GenericList/GenericListContent.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/GenericList/GenericListContent.tsx:25#GenericListContent
pub fn p_GenericListContent_GenericListContent(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_listSize: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_ComponentItemMore: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_ComponentItemPos: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_ComponentItem: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_ComponentFooter: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_btnAddShowLabel: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_btnAddStyle: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_btnSizeProp: V = V::Undef;
    let mut v_part_18: V = V::Undef;
    let mut v_btnVariantProp: V = V::Undef;
    let mut v_part_19: V = V::Undef;
    let mut v_btnColorProp: V = V::Undef;
    let mut v_part_20: V = V::Undef;
    let mut v_listSpacing: V = V::Undef;
    let mut v_called_21: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_called_23: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_deleteBtnSize: V = V::Undef;
    let mut v_called_25: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_btnVariant: V = V::Undef;
    let mut v_called_27: V = V::Undef;
    let mut v_t_28: V = V::Undef;
    let mut v_btnColor: V = V::Undef;
    let mut v_called_29: V = V::Undef;
    let mut v_notSortable: V = V::Undef;
    let mut v_called_30: V = V::Undef;
    let mut v_notAddable: V = V::Undef;
    let mut v_called_31: V = V::Undef;
    let mut v_notDeletable: V = V::Undef;
    let mut v_InfoRenderer: V = V::Undef;
    let mut v_t_34: V = V::Undef;
    let mut v_opt_33: V = V::Undef;
    let mut v_called_32: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_t_36: V = V::Undef;
    let mut v_info: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_t_38: V = V::Undef;
    let mut v_called_39: V = V::Undef;
    let mut v_t_45: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_t_48: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_called_51: V = V::Undef;
    let mut v_called_52: V = V::Undef;
    let mut v_port_53: V = V::Undef;
    let mut v_t_54: V = V::Undef;
    let mut v_port_55: V = V::Undef;
    let mut v_t_56: V = V::Undef;
    let mut v_port_57: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("listSize"))?;
    v_listSize = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("ComponentItemMore"))?;
    v_ComponentItemMore = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("ComponentItemPos"))?;
    v_ComponentItemPos = v_part_12.clone();
    v_part_13 = member(v_arg_0, &crate::lit!("ComponentItem"))?;
    v_ComponentItem = v_part_13.clone();
    v_part_14 = member(v_arg_0, &crate::lit!("ComponentFooter"))?;
    v_ComponentFooter = v_part_14.clone();
    v_part_15 = member(v_arg_0, &crate::lit!("btnAddShowLabel"))?;
    v_btnAddShowLabel = v_part_15.clone();
    v_part_16 = member(v_arg_0, &crate::lit!("btnAddStyle"))?;
    v_btnAddStyle = v_part_16.clone();
    v_part_17 = member(v_arg_0, &crate::lit!("btnSize"))?;
    v_btnSizeProp = v_part_17.clone();
    v_part_18 = member(v_arg_0, &crate::lit!("btnVariant"))?;
    v_btnVariantProp = v_part_18.clone();
    v_part_19 = member(v_arg_0, &crate::lit!("btnColor"))?;
    v_btnColorProp = v_part_19.clone();
    v_part_20 = member(v_arg_0, &crate::lit!("listSpacing"))?;
    if truthy(&is_undefined(&v_part_20)) {
        v_part_20 = n(3.0_f64);
    }
    v_listSpacing = v_part_20.clone();
    v_called_21 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], false, false, "schema.getIn")?;
    v_t_22 = (if truthy(&V::Bool(truthy(&v_called_21))) { v_called_21.clone() } else { v_btnSizeProp.clone() });
    v_btnSize = (if truthy(&V::Bool(truthy(&v_t_22))) { v_t_22.clone() } else { crate::lit!("small") });
    v_called_23 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("deleteBtnSize")])], false, false, "schema.getIn")?;
    v_t_24 = (if truthy(&V::Bool(truthy(&v_called_23))) { v_called_23.clone() } else { v_btnSizeProp.clone() });
    v_deleteBtnSize = (if truthy(&V::Bool(truthy(&v_t_24))) { v_t_24.clone() } else { crate::lit!("small") });
    v_called_25 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("btnVariant")])], false, false, "schema.getIn")?;
    v_t_26 = (if truthy(&V::Bool(truthy(&v_called_25))) { v_called_25.clone() } else { v_btnVariantProp.clone() });
    v_btnVariant = (if truthy(&V::Bool(truthy(&v_t_26))) { v_t_26.clone() } else { V::Undef });
    v_called_27 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("btnColor")])], false, false, "schema.getIn")?;
    v_t_28 = (if truthy(&V::Bool(truthy(&v_called_27))) { v_called_27.clone() } else { v_btnColorProp.clone() });
    v_btnColor = (if truthy(&V::Bool(truthy(&v_t_28))) { v_t_28.clone() } else { V::Undef });
    v_called_29 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("notSortable")], false, false, "schema.get")?;
    v_notSortable = v_called_29.clone();
    v_called_30 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("notAddable")], false, false, "schema.get")?;
    v_notAddable = v_called_30.clone();
    v_called_31 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("notDeletable")], false, false, "schema.get")?;
    v_notDeletable = v_called_31.clone();
    v_InfoRenderer = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("InfoRenderer"))? });
    v_t_34 = v_InfoRenderer.clone();
    if truthy(&V::Bool(truthy(&v_t_34))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_33 = V::Undef;
        } else {
            v_called_32 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("info")], true, false, "schema?.get")?;
            v_opt_33 = v_called_32.clone();
        }
        v_t_34 = v_opt_33.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_34))) {
        v_port_35 = adapters::port("framework.element", &[v_InfoRenderer.clone(), obj(vec![("schema", v_schema.clone()), ("variant", crate::lit!("preview")), ("openAs", crate::lit!("embed")), ("storeKeys", v_storeKeys.clone()), ("valid", v_valid.clone()), ("errors", v_errors.clone())])], "")?;
        v_t_36 = v_port_35.clone();
    } else {
        v_t_36 = V::Null;
    }
    v_info = v_t_36.clone();
    v_port_37 = adapters::port("@mui/material/FormControl.value.FormControl", &[], "")?;
    v_t_38 = not(&V::Bool(truthy(&v_valid)));
    v_called_39 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], false, false, "schema.getIn")?;
    if truthy(&V::Bool(truthy(&v_called_39))) {
        v_t_45 = V::Null;
    } else {
        v_port_40 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_port_41 = adapters::port("@mui/material/FormLabel.value.FormLabel", &[], "")?;
        v_port_42 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_43 = adapters::port("framework.element", &[v_port_41.clone(), obj(vec![("component", crate::lit!("legend"))]), v_port_42.clone()], "")?;
        v_port_44 = adapters::port("framework.element", &[v_port_40.clone(), V::Null, v_port_43.clone()], "")?;
        v_t_45 = v_port_44.clone();
    }
    if truthy(&V::Bool(truthy(&v_info))) {
        v_port_46 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_port_47 = adapters::port("framework.element", &[v_port_46.clone(), V::Null, v_info.clone()], "")?;
        v_t_48 = v_port_47.clone();
    } else {
        v_t_48 = V::Null;
    }
    if truthy(&V::Bool(truthy(&v_listSize))) {
        v_port_49 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_port_50 = adapters::port("js.Array", &[v_listSize.clone()], "Array")?;
        v_called_51 = method_call(&v_port_50, &crate::lit!("fill"), &[V::Null], false, false, "")?;
        v_called_52 = method_call(&v_called_51, &crate::lit!("map"), &[proc_value(p_GenericListContent_GenericListContent_lambda_106, vec![v_ComponentItem.clone(), v_listSize.clone(), v_storeKeys.clone(), v_schema.clone(), v_onChange.clone(), v_required.clone(), v_deleteBtnSize.clone(), v_notSortable.clone(), v_notDeletable.clone(), v_showValidity.clone(), v_ComponentItemPos.clone(), v_ComponentItemMore.clone()], "")], false, false, "")?;
        v_port_53 = adapters::port("framework.element", &[v_port_49.clone(), obj(vec![("display", crate::lit!("flex")), ("flexDirection", crate::lit!("column")), ("rowGap", v_listSpacing.clone())]), v_called_52.clone()], "")?;
        v_t_54 = v_port_53.clone();
    } else {
        v_t_54 = V::Null;
    }
    if truthy(&V::Bool(truthy(&v_ComponentFooter))) {
        v_port_55 = adapters::port("framework.element", &[v_ComponentFooter.clone(), obj(vec![("schema", v_schema.clone()), ("required", v_required.clone()), ("storeKeys", v_storeKeys.clone()), ("onChange", v_onChange.clone()), ("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("btnSize", v_btnSize.clone()), ("btnAddShowLabel", v_btnAddShowLabel.clone()), ("btnAddStyle", v_btnAddStyle.clone()), ("btnColor", v_btnColor.clone()), ("btnVariant", v_btnVariant.clone()), ("notAddable", v_notAddable.clone()), ("notSortable", v_notSortable.clone()), ("notDeletable", v_notDeletable.clone())])], "")?;
        v_t_56 = v_port_55.clone();
    } else {
        v_t_56 = V::Null;
    }
    v_port_57 = adapters::port("framework.element", &[v_port_37.clone(), obj(vec![("required", v_required.clone()), ("error", (if truthy(&v_t_38) { v_showValidity.clone() } else { v_t_38.clone() })), ("component", crate::lit!("fieldset")), ("sx", obj(vec![("width", crate::lit!("100%")), ("display", crate::lit!("flex")), ("flexDirection", crate::lit!("column")), ("rowGap", n(1.0_f64))]))]), v_t_45.clone(), v_t_48.clone(), v_t_54.clone(), v_t_56.clone()], "")?;
    return Ok(v_port_57.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GenericListFooter (packages/ds-material/src/BaseComponents/GenericList/GenericListFooter.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/GenericList/GenericListFooter.tsx:26#GenericListFooter
pub fn p_GenericListFooter_GenericListFooter(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_notAddable: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_btnColor: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_btnVariant: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_btnAddShowLabel: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_btnAddStyle: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_canAdd: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_prop_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("notAddable"))?;
    v_notAddable = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("btnColor"))?;
    v_btnColor = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("btnVariant"))?;
    v_btnVariant = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("btnSize"))?;
    v_btnSize = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("btnAddShowLabel"))?;
    v_btnAddShowLabel = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("btnAddStyle"))?;
    v_btnAddStyle = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_12.clone();
    v_part_13 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_13.clone();
    v_port_14 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_canAdd = { let t = not(&V::Bool(truthy(&v_port_14))); if truthy(&t) { not(&V::Bool(truthy(&v_notAddable))) } else { t } };
    if truthy(&{ let t = not(&V::Bool(truthy(&v_canAdd))); if truthy(&t) { not(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? })))) } else { t } }) {
        return Ok(V::Null);
    } else {
        v_port_15 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        if truthy(&V::Bool(truthy(&v_canAdd))) {
            v_prop_16 = proc_value(p_GenericListFooter_GenericListFooter_lambda_107, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
            v_port_17 = adapters::port("@mui/icons-material/Add.value.Add", &[], "")?;
            v_port_18 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("listActionLabels")], "schema.get")?;
            v_port_19 = adapters::port("immutable.Map", &[obj(vec![("actionLabels", v_port_18.clone())])], "Map")?;
            v_port_20 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.add-item")), ("context", v_port_19.clone())])], "")?;
            v_port_21 = adapters::port("framework.element", &[declared_value(proc_value(p_ListButton_ListButton, vec![], "ListButton"), p_ListButton_ListButton as ProcFn), obj(vec![("onClick", v_prop_16.clone()), ("btnSize", v_btnSize.clone()), ("btnVariant", v_btnVariant.clone()), ("btnColor", v_btnColor.clone()), ("showLabel", v_btnAddShowLabel.clone()), ("style", v_btnAddStyle.clone()), ("Icon", v_port_17.clone()), ("title", v_port_20.clone())])], "")?;
            v_t_22 = v_port_21.clone();
        } else {
            v_t_22 = V::Null;
        }
        v_port_23 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
        v_port_24 = adapters::port("framework.element", &[v_port_15.clone(), V::Null, v_t_22.clone(), v_port_23.clone()], "")?;
        return Ok(v_port_24.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GenericListItemBase (packages/ds-material/src/BaseComponents/GenericList/GenericListItem.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/GenericList/GenericListItem.tsx:34#GenericListItemBase
pub fn p_GenericListItem_GenericListItemBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_ComponentPos: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_ComponentMore: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_spacing: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_check_7: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_index: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_listSize: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_ownKeys: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_itemsSchema: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_t_40: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_r_24: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_opt_31: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_opt_33: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_t_39: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_t_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_t_51: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("ComponentPos"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("ComponentPos"))?;
    v_ComponentPos = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("ComponentMore"))?;
    v_ComponentMore = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("spacing"))?;
    if truthy(&is_undefined(&v_part_4)) {
        v_part_4 = n(2.0_f64);
    }
    v_spacing = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("btnSize"))?;
    v_btnSize = v_part_5.clone();
    v_port_6 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("ComponentPos"), crate::lit!("ComponentMore"), crate::lit!("spacing"), crate::lit!("btnSize")])], "")?;
    v_props = v_port_6.clone();
    v_check_7 = destructure(&v_props, &crate::lit!("index"), &crate::lit!("props"))?;
    v_part_8 = member(&v_props, &crate::lit!("index"))?;
    v_index = v_part_8.clone();
    v_part_9 = member(&v_props, &crate::lit!("listSize"))?;
    v_listSize = v_part_9.clone();
    v_part_10 = member(&v_props, &crate::lit!("schema"))?;
    v_schema = v_part_10.clone();
    v_part_11 = member(&v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_11.clone();
    v_part_12 = member(&v_props, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_12.clone();
    v_port_13 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_index.clone()], "storeKeys.push")?;
    v_ownKeys = v_port_13.clone();
    v_port_14 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?;
    v_itemsSchema = v_port_14.clone();
    v_port_15 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_port_16 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    if truthy(&V::Bool(truthy(&v_ComponentPos))) {
        v_port_17 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_port_18 = adapters::port("framework.element", &[v_ComponentPos.clone(), merge_maps(&arr(vec![v_props.clone()]))?], "")?;
        v_port_19 = adapters::port("framework.element", &[v_port_17.clone(), obj(vec![("style", obj(vec![("display", crate::lit!("flex")), ("flexDirection", crate::lit!("column")), ("flexShrink", n(0.0_f64))]))]), v_port_18.clone()], "")?;
        v_t_20 = v_port_19.clone();
    } else {
        v_t_20 = V::Null;
    }
    v_t_22 = v_itemsSchema.clone();
    if truthy(&V::Bool(truthy(&v_t_22))) {
        v_port_21 = adapters::port("immutable.List.isList", &[v_itemsSchema.clone()], "List.isList")?;
        v_t_22 = v_port_21.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_22))) {
        v_t_40 = V::Null;
    } else {
        v_port_23 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("type")], "itemsSchema.get")?;
        v_r_24 = p_schemaTypeIs_schemaTypeIs(&[], &[v_port_23.clone(), crate::lit!("array")])?;
        v_t_26 = v_r_24.clone();
        if truthy(&V::Bool(truthy(&v_t_26))) {
            v_port_25 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("items")], "itemsSchema.get")?;
            v_t_26 = v_port_25.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_26))) {
            v_port_27 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
            v_port_28 = adapters::port("@mui/material/Grid.value.Grid", &[], "")?;
            v_port_29 = adapters::port("immutable.get", &[v_itemsSchema.clone(), crate::lit!("items")], "itemsSchema.get")?;
            if truthy(&{ let t = V::Bool(strict_eq(&v_port_29, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_29) } }) {
                v_opt_31 = V::Undef;
            } else {
                v_port_30 = adapters::port("immutable.map", &[v_port_29.clone(), proc_value(p_GenericListItem_GenericListItemBase_lambda_108, vec![v_showValidity.clone(), v_ownKeys.clone(), v_schema.clone()], "")], "")?;
                v_opt_31 = v_port_30.clone();
            }
            if truthy(&{ let t = V::Bool(strict_eq(&v_port_29, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_29) } }) {
                v_opt_33 = V::Undef;
            } else {
                v_port_32 = adapters::port("immutable.valueSeq", &[v_opt_31.clone()], "")?;
                v_opt_33 = v_port_32.clone();
            }
            v_port_34 = adapters::port("framework.element", &[v_port_28.clone(), obj(vec![("container", V::Bool(true)), ("spacing", n(2.0_f64))]), v_opt_33.clone()], "")?;
            v_port_35 = adapters::port("framework.element", &[v_port_27.clone(), obj(vec![("flexGrow", n(1.0_f64))]), v_port_34.clone()], "")?;
            v_t_39 = v_port_35.clone();
        } else {
            v_port_36 = adapters::port("@mui/material/Grid.value.Grid", &[], "")?;
            v_port_37 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("showValidity", v_showValidity.clone()), ("schema", v_itemsSchema.clone()), ("parentSchema", v_schema.clone()), ("storeKeys", v_ownKeys.clone())])], "")?;
            v_port_38 = adapters::port("framework.element", &[v_port_36.clone(), obj(vec![("container", V::Bool(true)), ("spacing", n(2.0_f64)), ("flexGrow", n(1.0_f64))]), v_port_37.clone()], "")?;
            v_t_39 = v_port_38.clone();
        }
        v_t_40 = v_t_39.clone();
    }
    if truthy(&V::Bool(truthy(&v_ComponentMore))) {
        v_port_41 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_port_42 = adapters::port("framework.element", &[v_ComponentMore.clone(), merge_maps(&arr(vec![v_props.clone(), obj(vec![("btnSize", v_btnSize.clone())])]))?], "")?;
        v_port_43 = adapters::port("framework.element", &[v_port_41.clone(), obj(vec![("style", obj(vec![("display", crate::lit!("flex")), ("flexShrink", n(0.0_f64))]))]), v_port_42.clone()], "")?;
        v_t_44 = v_port_43.clone();
    } else {
        v_t_44 = V::Null;
    }
    v_port_45 = adapters::port("framework.element", &[v_port_16.clone(), obj(vec![("display", crate::lit!("flex")), ("gap", v_spacing.clone())]), v_t_20.clone(), v_t_40.clone(), v_t_44.clone()], "")?;
    v_port_46 = adapters::port("framework.element", &[v_port_15.clone(), obj(vec![("key", crate::lit!("a"))]), v_port_45.clone()], "")?;
    if (match (&v_index, &v_listSize,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < ((*scalar_1) - 1.0_f64)), _ => truthy(&compare("lt", &v_index, &arith("sub", &v_listSize, &n(1.0_f64))?)?) }) {
        v_port_47 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_port_48 = adapters::port("@mui/material/Divider.value.Divider", &[], "")?;
        v_port_49 = adapters::port("framework.element", &[v_port_48.clone(), obj(vec![("style", obj(vec![("width", crate::lit!("100%"))]))])], "")?;
        v_port_50 = adapters::port("framework.element", &[v_port_47.clone(), obj(vec![("key", crate::lit!("b")), ("display", crate::lit!("flex"))]), v_port_49.clone()], "")?;
        v_t_51 = v_port_50.clone();
    } else {
        v_t_51 = V::Null;
    }
    return Ok(arr(vec![v_port_46.clone(), v_t_51.clone()]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GenericListItem (made once)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/GenericList/GenericListItem.tsx:98#GenericListItem (made once)
pub fn p_GenericListItem_GenericListItem_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("GenericListItem_GenericListItem_value"))?) {
        return Ok(property(&v_app, &crate::lit!("GenericListItem_GenericListItem_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_GenericListItem_GenericListItemBase, vec![], "GenericListItemBase"), p_GenericListItem_GenericListItemBase as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("GenericListItem_GenericListItem_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("GenericListItem_GenericListItem_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GenericListItemMore (packages/ds-material/src/BaseComponents/GenericList/GenericListItemMore.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/GenericList/GenericListItemMore.tsx:9#GenericListItemMore
pub fn p_GenericListItemMore_GenericListItemMore(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_index: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_listRequired: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_notDeletable: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_readOnly: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_prop_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("index"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("index"))?;
    v_index = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("listRequired"))?;
    v_listRequired = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("notDeletable"))?;
    v_notDeletable = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("btnSize"))?;
    if truthy(&is_undefined(&v_part_8)) {
        v_part_8 = crate::lit!("small");
    }
    v_btnSize = v_part_8.clone();
    v_port_9 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_readOnly = v_port_9.clone();
    v_port_10 = adapters::port("react.value.Fragment", &[], "")?;
    if truthy(&{ let t = not(&V::Bool(truthy(&v_readOnly))); if truthy(&t) { not(&V::Bool(truthy(&v_notDeletable))) } else { t } }) {
        v_port_11 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
        v_prop_12 = proc_value(p_GenericListItemMore_GenericListItemMore_lambda_109, vec![v_onChange.clone(), v_storeKeys.clone(), v_index.clone(), v_schema.clone(), v_listRequired.clone()], "");
        v_port_13 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("listActionLabels")], "schema.get")?;
        v_port_14 = adapters::port("immutable.Map", &[obj(vec![("actionLabels", v_port_13.clone())])], "Map")?;
        v_port_15 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.remove-item")), ("context", v_port_14.clone())])], "")?;
        v_port_16 = adapters::port("@mui/icons-material/Delete.value.Delete", &[], "")?;
        v_port_17 = adapters::port("framework.element", &[v_port_16.clone(), obj(vec![("fontSize", crate::lit!("inherit")), ("style", obj(vec![("margin", (if truthy(&V::Bool(strict_eq(&v_btnSize, &crate::lit!("small")))) { n(2.0_f64) } else { V::Undef }))]))])], "")?;
        v_port_18 = adapters::port("framework.element", &[declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), obj(vec![("title", v_port_15.clone())]), v_port_17.clone()], "")?;
        v_port_19 = adapters::port("framework.element", &[v_port_11.clone(), obj(vec![("onClick", v_prop_12.clone()), ("size", v_btnSize.clone()), ("style", obj(vec![("margin", crate::lit!("0 0 auto 0"))]))]), v_port_18.clone()], "")?;
        v_t_20 = v_port_19.clone();
    } else {
        v_t_20 = V::Null;
    }
    v_port_21 = adapters::port("framework.element", &[v_port_10.clone(), V::Null, v_t_20.clone()], "")?;
    return Ok(v_port_21.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GenericListItemPos (packages/ds-material/src/BaseComponents/GenericList/GenericListItemPos.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/GenericList/GenericListItemPos.tsx:12#GenericListItemPos
pub fn p_GenericListItemPos_GenericListItemPos(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_index: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_listSize: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_listRequired: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_notSortable: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_readOnly: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_prop_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_prop_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_t_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("index"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("index"))?;
    v_index = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("listSize"))?;
    v_listSize = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("listRequired"))?;
    v_listRequired = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("notSortable"))?;
    v_notSortable = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("btnSize"))?;
    if truthy(&is_undefined(&v_part_9)) {
        v_part_9 = crate::lit!("small");
    }
    v_btnSize = v_part_9.clone();
    v_port_10 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_readOnly = v_port_10.clone();
    v_port_11 = adapters::port("react.value.Fragment", &[], "")?;
    if truthy(&{ let t = { let t = not(&V::Bool(truthy(&v_readOnly))); if truthy(&t) { not(&V::Bool(truthy(&v_notSortable))) } else { t } }; if truthy(&t) { (match (&v_index,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) > 0.0_f64)), _ => compare("gt", &v_index, &n(0.0_f64))? }) } else { t } }) {
        v_port_12 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
        v_prop_13 = proc_value(p_GenericListItemPos_GenericListItemPos_lambda_110, vec![v_onChange.clone(), v_storeKeys.clone(), v_index.clone(), v_schema.clone(), v_listRequired.clone()], "");
        v_port_14 = adapters::port("immutable.Map", &[obj(vec![("nextIndex", (match (&v_index,) { (V::Num(scalar_0),) => V::Num((((*scalar_0) + 1.0_f64) - 1.0_f64)), _ => arith("sub", &add(&v_index, &n(1.0_f64))?, &n(1.0_f64))? }))])], "Map")?;
        v_port_15 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.move-to-position")), ("context", v_port_14.clone())])], "")?;
        v_port_16 = adapters::port("@mui/icons-material/KeyboardArrowUp.value.KeyboardArrowUp", &[], "")?;
        v_port_17 = adapters::port("framework.element", &[v_port_16.clone(), obj(vec![("fontSize", crate::lit!("inherit")), ("style", obj(vec![("margin", (if truthy(&V::Bool(strict_eq(&v_btnSize, &crate::lit!("small")))) { n(2.0_f64) } else { V::Undef }))]))])], "")?;
        v_port_18 = adapters::port("framework.element", &[declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), obj(vec![("title", v_port_15.clone())]), v_port_17.clone()], "")?;
        v_port_19 = adapters::port("framework.element", &[v_port_12.clone(), obj(vec![("size", v_btnSize.clone()), ("style", obj(vec![("margin", crate::lit!("0 auto"))])), ("onClick", v_prop_13.clone())]), v_port_18.clone()], "")?;
        v_t_20 = v_port_19.clone();
    } else {
        v_t_20 = V::Null;
    }
    v_port_21 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
    v_port_22 = adapters::port("@mui/utils.value.visuallyHidden", &[], "")?;
    v_port_23 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.entry"))])], "")?;
    v_port_24 = adapters::port("framework.element", &[crate::lit!("span"), obj(vec![("style", v_port_22.clone())]), v_port_23.clone()], "")?;
    v_port_25 = adapters::port("framework.element", &[v_port_21.clone(), obj(vec![("component", crate::lit!("p")), ("variant", crate::lit!("caption")), ("align", crate::lit!("center")), ("style", obj(vec![("margin", crate::lit!("6px 0")), ("minWidth", crate::lit!("2rem"))]))]), add(&v_index, &n(1.0_f64))?, crate::lit!("."), v_port_24.clone()], "")?;
    if truthy(&{ let t = { let t = not(&V::Bool(truthy(&v_readOnly))); if truthy(&t) { not(&V::Bool(truthy(&v_notSortable))) } else { t } }; if truthy(&t) { (match (&v_index, &v_listSize,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < ((*scalar_1) - 1.0_f64))), _ => compare("lt", &v_index, &arith("sub", &v_listSize, &n(1.0_f64))?)? }) } else { t } }) {
        v_port_26 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
        v_prop_27 = proc_value(p_GenericListItemPos_GenericListItemPos_lambda_111, vec![v_onChange.clone(), v_storeKeys.clone(), v_index.clone(), v_schema.clone(), v_listRequired.clone()], "");
        v_port_28 = adapters::port("immutable.Map", &[obj(vec![("nextIndex", add(&add(&v_index, &n(1.0_f64))?, &n(1.0_f64))?)])], "Map")?;
        v_port_29 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.move-to-position")), ("context", v_port_28.clone())])], "")?;
        v_port_30 = adapters::port("@mui/icons-material/KeyboardArrowDown.value.KeyboardArrowDown", &[], "")?;
        v_port_31 = adapters::port("framework.element", &[v_port_30.clone(), obj(vec![("fontSize", crate::lit!("inherit")), ("style", obj(vec![("margin", (if truthy(&V::Bool(strict_eq(&v_btnSize, &crate::lit!("small")))) { n(2.0_f64) } else { V::Undef }))]))])], "")?;
        v_port_32 = adapters::port("framework.element", &[declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), obj(vec![("title", v_port_29.clone())]), v_port_31.clone()], "")?;
        v_port_33 = adapters::port("framework.element", &[v_port_26.clone(), obj(vec![("size", v_btnSize.clone()), ("style", obj(vec![("margin", crate::lit!("0 auto"))])), ("onClick", v_prop_27.clone())]), v_port_32.clone()], "")?;
        v_t_34 = v_port_33.clone();
    } else {
        v_t_34 = V::Null;
    }
    v_port_35 = adapters::port("framework.element", &[v_port_11.clone(), V::Null, v_t_20.clone(), v_port_25.clone(), v_t_34.clone()], "")?;
    return Ok(v_port_35.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// bindingComponents (made once)
/// @origin @ui-schema/ds-material@0.0.0/Binding/Components/Components.ts:10#bindingComponents (made once)
pub fn p_ds_material_src_Binding_Components_Components_bindingComponents_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_material_src_Binding_Components_Components_bindingComponents_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Binding_Components_Components_bindingComponents_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ds_material_src_Binding_Components_Components_bindingComponents_value"), obj(vec![("WidgetRenderer", declared_value(proc_value(p_WidgetRenderer_WidgetRenderer, vec![], "WidgetRenderer"), p_WidgetRenderer_WidgetRenderer as ProcFn)), ("ErrorFallback", declared_value(proc_value(p_ErrorFallback_ErrorFallback, vec![], "ErrorFallback"), p_ErrorFallback_ErrorFallback as ProcFn)), ("GroupRenderer", declared_value(proc_value(p_GroupRenderer_GroupRenderer, vec![], "GroupRenderer"), p_GroupRenderer_GroupRenderer as ProcFn)), ("VirtualRenderer", declared_value(proc_value(p_VirtualWidgetRenderer_VirtualWidgetRenderer, vec![], "VirtualWidgetRenderer"), p_VirtualWidgetRenderer_VirtualWidgetRenderer as ProcFn)), ("NoWidget", declared_value(proc_value(p_NoWidget_NoWidget, vec![], "NoWidget"), p_NoWidget_NoWidget as ProcFn))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Binding_Components_Components_bindingComponents_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// widgetsDefault (made once)
/// @origin @ui-schema/ds-material@0.0.0/Binding/WidgetsDefault/WidgetsDefault.ts:6#widgetsDefault (made once)
pub fn p_ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value"), obj(vec![("string", declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_material_src_Widgets_TextField_TextField_StringRenderer as ProcFn)), ("boolean", declared_value(proc_value(p_ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer, vec![], "BoolRenderer"), p_ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer as ProcFn)), ("number", declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), p_ds_material_src_Widgets_TextField_TextField_NumberRenderer as ProcFn)), ("integer", declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), p_ds_material_src_Widgets_TextField_TextField_NumberRenderer as ProcFn)), ("integer+number", declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), p_ds_material_src_Widgets_TextField_TextField_NumberRenderer as ProcFn)), ("object", declared_value(proc_value(p_ObjectRenderer_ObjectRendererBase, vec![], "ObjectRendererBase"), p_ObjectRenderer_ObjectRendererBase as ProcFn))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// widgetsExtended (made once)
/// @origin @ui-schema/ds-material@0.0.0/Binding/WidgetsExtended/WidgetsExtended.ts:15#widgetsExtended (made once)
pub fn p_ds_material_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_fields_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_material_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value"))?);
    } else {
        v_value_1 = p_Accordions_AccordionsRenderer_value(&[], &[])?;
        v_fields_2 = obj(vec![("Accordions", v_value_1.clone()), ("Text", declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_TextRenderer, vec![], "TextRenderer"), p_ds_material_src_Widgets_TextField_TextField_TextRenderer as ProcFn)), ("StringIcon", declared_value(proc_value(p_TextFieldIcon_StringIconRenderer, vec![], "StringIconRenderer"), p_TextFieldIcon_StringIconRenderer as ProcFn)), ("TextIcon", declared_value(proc_value(p_TextFieldIcon_TextIconRenderer, vec![], "TextIconRenderer"), p_TextFieldIcon_TextIconRenderer as ProcFn)), ("NumberIcon", declared_value(proc_value(p_TextFieldIcon_NumberIconRenderer, vec![], "NumberIconRenderer"), p_TextFieldIcon_NumberIconRenderer as ProcFn)), ("NumberSlider", declared_value(proc_value(p_NumberSlider_NumberSlider, vec![], "NumberSlider"), p_NumberSlider_NumberSlider as ProcFn)), ("SimpleList", declared_value(proc_value(p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListWrapper, vec![], "SimpleListWrapper"), p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListWrapper as ProcFn)), ("GenericList", declared_value(proc_value(p_GenericList_GenericList, vec![], "GenericList"), p_GenericList_GenericList as ProcFn)), ("OptionsCheck", declared_value(proc_value(p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck, vec![], "OptionsCheck"), p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck as ProcFn)), ("OptionsRadio", declared_value(proc_value(p_ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio, vec![], "OptionsRadio"), p_ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio as ProcFn)), ("Select", declared_value(proc_value(p_ds_material_src_Widgets_Select_Select_Select, vec![], "Select"), p_ds_material_src_Widgets_Select_Select_Select as ProcFn)), ("SelectMulti", declared_value(proc_value(p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase, vec![], "SelectMultiBase"), p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase as ProcFn))]);
        let _ = put(&v_app, &crate::lit!("ds_material_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value"), merge_maps(&arr(vec![v_fields_2.clone(), obj(vec![("Card", declared_value(proc_value(p_Card_CardRenderer, vec![], "CardRenderer"), p_Card_CardRenderer as ProcFn)), ("LabelBox", declared_value(proc_value(p_LabelBox_LabelBox, vec![], "LabelBox"), p_LabelBox_LabelBox as ProcFn)), ("FormGroup", declared_value(proc_value(p_FormGroup_FormGroupBase, vec![], "FormGroupBase"), p_FormGroup_FormGroupBase as ProcFn))])]))?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// InfoRenderer (packages/ds-material/src/Component/InfoRenderer/InfoRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Component/InfoRenderer/InfoRenderer.tsx:30#InfoRenderer
pub fn p_InfoRenderer_InfoRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_variant: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_openAs: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_align: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_dense: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_done_9: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_open: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_setOpen: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_content: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_t_33: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_t_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("variant"))?;
    v_variant = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("openAs"))?;
    v_openAs = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("align"))?;
    v_align = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("dense"))?;
    v_dense = v_part_6.clone();
    v_port_7 = or_not_iterable(adapters::port("react.useState", &[V::Bool(false)], "React.useState"))?;
    v_port_8 = adapters::port("js.iterator", &[v_port_7.clone()], "")?;
    v_done_9 = V::Bool(false);
    v_part_10 = V::Undef;
    if truthy(&not(&v_done_9)) {
        v_port_11 = adapters::port("js.next", &[v_port_8.clone()], "")?;
        if truthy(&member(&v_port_11, &crate::lit!("done"))?) {
            v_done_9 = V::Bool(true);
        } else {
            v_part_10 = member(&v_port_11, &crate::lit!("value"))?;
        }
    }
    v_open = v_part_10.clone();
    v_part_12 = V::Undef;
    if truthy(&not(&v_done_9)) {
        v_port_13 = adapters::port("js.next", &[v_port_8.clone()], "")?;
        if truthy(&member(&v_port_13, &crate::lit!("done"))?) {
            v_done_9 = V::Bool(true);
        } else {
            v_part_12 = member(&v_port_13, &crate::lit!("value"))?;
        }
    }
    v_setOpen = v_part_12.clone();
    if truthy(&not(&v_done_9)) {
        v_port_14 = adapters::port("js.iteratorClose", &[v_port_8.clone()], "")?;
    }
    v_port_15 = adapters::port("framework.fragment", &[], "")?;
    v_port_16 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("info")], "schema.get")?;
    v_port_17 = adapters::port("immutable.List.isList", &[v_port_16.clone()], "List.isList")?;
    if truthy(&V::Bool(truthy(&v_port_17))) {
        v_port_18 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("info")], "schema.get")?;
        v_port_19 = adapters::port("immutable.map", &[v_port_18.clone(), proc_value(p_InfoRenderer_InfoRenderer_lambda_112, vec![], "")], "")?;
        v_port_20 = adapters::port("immutable.valueSeq", &[v_port_19.clone()], "")?;
        v_t_24 = v_port_20.clone();
    } else {
        v_port_21 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("info")], "schema.get")?;
        if truthy(&V::Bool(strict_eq(&type_of(&v_port_21), &crate::lit!("string")))) {
            v_port_22 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("info")], "schema.get")?;
            v_t_23 = v_port_22.clone();
        } else {
            v_t_23 = V::Null;
        }
        v_t_24 = v_t_23.clone();
    }
    v_port_25 = adapters::port("framework.element", &[v_port_15.clone(), V::Null, v_t_24.clone()], "")?;
    v_content = v_port_25.clone();
    v_port_26 = adapters::port("framework.fragment", &[], "")?;
    if truthy(&V::Bool(strict_eq(&v_variant, &crate::lit!("icon")))) {
        v_port_27 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
        v_port_28 = adapters::port("@mui/icons-material/Info.value.IcInfo", &[], "")?;
        v_port_29 = adapters::port("framework.element", &[v_port_28.clone(), V::Null], "")?;
        v_port_30 = adapters::port("framework.element", &[v_port_27.clone(), obj(vec![("onClick", proc_value(p_InfoRenderer_InfoRenderer_lambda_113, vec![v_setOpen.clone()], "")), ("size", (if truthy(&V::Bool(truthy(&v_dense))) { crate::lit!("small") } else { crate::lit!("medium") })), ("style", obj(vec![("float", (if truthy(&V::Bool(truthy(&v_align))) { v_align.clone() } else { V::Undef }))]))]), v_port_29.clone()], "")?;
        v_t_33 = v_port_30.clone();
    } else {
        v_port_31 = adapters::port("@mui/material/Button.value.Button", &[], "")?;
        v_port_32 = adapters::port("framework.element", &[v_port_31.clone(), obj(vec![("onClick", proc_value(p_InfoRenderer_InfoRenderer_lambda_114, vec![v_setOpen.clone()], ""))]), crate::lit!("Show Info")], "")?;
        v_t_33 = v_port_32.clone();
    }
    if truthy(&V::Bool(strict_eq(&v_openAs, &crate::lit!("modal")))) {
        v_port_34 = adapters::port("@mui/material/Dialog.value.Dialog", &[], "")?;
        v_port_35 = adapters::port("@mui/material/DialogTitle.value.DialogTitle", &[], "")?;
        v_port_36 = adapters::port("framework.element", &[v_port_35.clone(), V::Null, crate::lit!("Info")], "")?;
        v_port_37 = adapters::port("@mui/material/DialogContent.value.DialogContent", &[], "")?;
        v_port_38 = adapters::port("framework.element", &[v_port_37.clone(), V::Null, v_content.clone()], "")?;
        v_port_39 = adapters::port("@mui/material/DialogActions.value.DialogActions", &[], "")?;
        v_port_40 = adapters::port("@mui/material/Button.value.Button", &[], "")?;
        v_port_41 = adapters::port("framework.element", &[v_port_40.clone(), obj(vec![("onClick", proc_value(p_InfoRenderer_InfoRenderer_lambda_116, vec![v_setOpen.clone()], ""))]), crate::lit!("close")], "")?;
        v_port_42 = adapters::port("framework.element", &[v_port_39.clone(), V::Null, v_port_41.clone()], "")?;
        v_port_43 = adapters::port("framework.element", &[v_port_34.clone(), obj(vec![("open", v_open.clone()), ("onClose", proc_value(p_InfoRenderer_InfoRenderer_lambda_115, vec![v_setOpen.clone()], ""))]), v_port_36.clone(), v_port_38.clone(), v_port_42.clone()], "")?;
        v_t_44 = v_port_43.clone();
    } else {
        v_t_44 = (if truthy(&V::Bool(truthy(&v_open))) { v_content.clone() } else { V::Null });
    }
    v_port_45 = adapters::port("framework.element", &[v_port_26.clone(), V::Null, v_t_33.clone(), v_t_44.clone()], "")?;
    return Ok(v_port_45.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ListButton (packages/ds-material/src/Component/ListButton/ListButton.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Component/ListButton/ListButton.tsx:24#ListButton
pub fn p_ListButton_ListButton(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_onClick: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_Icon: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_title: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_btnVariant: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_btnColor: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_style: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_showLabel: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("onClick"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("onClick"))?;
    v_onClick = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("Icon"))?;
    v_Icon = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("title"))?;
    v_title = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("btnSize"))?;
    v_btnSize = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("btnVariant"))?;
    v_btnVariant = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("btnColor"))?;
    v_btnColor = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("style"))?;
    v_style = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("showLabel"))?;
    v_showLabel = v_part_9.clone();
    v_port_10 = adapters::port("framework.fragment", &[], "")?;
    v_t_11 = not(&V::Bool(truthy(&v_showLabel)));
    if truthy(&V::Bool(truthy(&(if truthy(&v_t_11) { v_Icon.clone() } else { v_t_11.clone() })))) {
        v_port_12 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
        v_port_13 = adapters::port("framework.element", &[v_Icon.clone(), obj(vec![("fontSize", crate::lit!("inherit")), ("style", obj(vec![("margin", (if truthy(&V::Bool(strict_eq(&v_btnSize, &crate::lit!("small")))) { n(2.0_f64) } else { V::Undef }))]))])], "")?;
        v_port_14 = adapters::port("framework.element", &[declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), obj(vec![("title", v_title.clone())]), v_port_13.clone()], "")?;
        v_port_15 = adapters::port("framework.element", &[v_port_12.clone(), obj(vec![("onClick", v_onClick.clone()), ("size", v_btnSize.clone()), ("color", v_btnColor.clone()), ("style", v_style.clone())]), v_port_14.clone()], "")?;
        v_t_20 = v_port_15.clone();
    } else {
        v_port_16 = adapters::port("@mui/material/Button.value.Button", &[], "")?;
        if truthy(&V::Bool(truthy(&v_Icon))) {
            v_port_17 = adapters::port("framework.element", &[v_Icon.clone(), obj(vec![("fontSize", crate::lit!("inherit"))])], "")?;
            v_t_18 = v_port_17.clone();
        } else {
            v_t_18 = V::Undef;
        }
        v_port_19 = adapters::port("framework.element", &[v_port_16.clone(), obj(vec![("onClick", v_onClick.clone()), ("size", v_btnSize.clone()), ("color", v_btnColor.clone()), ("variant", v_btnVariant.clone()), ("style", v_style.clone()), ("startIcon", v_t_18.clone())]), v_title.clone()], "")?;
        v_t_20 = v_port_19.clone();
    }
    v_port_21 = adapters::port("framework.element", &[v_port_10.clone(), V::Null, v_t_20.clone()], "")?;
    return Ok(v_port_21.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// LocaleHelperText (packages/ds-material/src/Component/LocaleHelperText/LocaleHelperText.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Component/LocaleHelperText/LocaleHelperText.tsx:22#LocaleHelperText
pub fn p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_text: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_context: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_error_: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("text"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("text"))?;
    v_text = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("context"))?;
    v_context = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("error"))?;
    if truthy(&is_undefined(&v_part_5)) {
        v_part_5 = V::Bool(false);
    }
    v_error_ = v_part_5.clone();
    v_port_6 = adapters::port("@mui/material/FormHelperText.value.FormHelperText", &[], "")?;
    if truthy(&V::Bool(truthy(&v_context))) {
        v_called_8 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?;
        v_called_7 = method_call(&v_context, &crate::lit!("set"), &[crate::lit!("type"), v_called_8.clone()], false, false, "context.set")?;
        v_called_10 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("widget")], false, false, "schema.get")?;
        v_called_9 = method_call(&v_called_7, &crate::lit!("set"), &[crate::lit!("widget"), v_called_10.clone()], false, false, "")?;
        v_t_11 = v_called_9.clone();
    } else {
        v_t_11 = V::Undef;
    }
    v_port_12 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", v_text.clone()), ("context", v_t_11.clone())])], "")?;
    v_port_13 = adapters::port("framework.element", &[v_port_6.clone(), obj(vec![("error", v_error_.clone())]), v_port_12.clone()], "")?;
    return Ok(v_port_13.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidityHelperText (packages/ds-material/src/Component/LocaleHelperText/LocaleHelperText.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Component/LocaleHelperText/LocaleHelperText.tsx:35#ValidityHelperText
pub fn p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_browserError: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("showValidity"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("browserError"))?;
    v_browserError = v_part_5.clone();
    v_called_6 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("tBy")], false, false, "schema.get")?;
    v_t_7 = V::Bool(strict_eq(&v_called_6, &crate::lit!("browser")));
    if truthy(&V::Bool(truthy(&(if truthy(&v_t_7) { v_browserError.clone() } else { v_t_7.clone() })))) {
        v_port_8 = adapters::port("@mui/material/FormHelperText.value.FormHelperText", &[], "")?;
        v_port_9 = adapters::port("framework.element", &[v_port_8.clone(), obj(vec![("error", V::Bool(true))]), v_browserError.clone()], "")?;
        v_t_13 = v_port_9.clone();
    } else {
        if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_showValidity))) { (if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? }) } else { v_showValidity.clone() })))) {
            v_called_10 = method_call(&v_errors, &crate::lit!("map"), &[proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_117, vec![v_schema.clone()], "")], false, false, "errors.map")?;
            v_called_11 = method_call(&v_called_10, &crate::lit!("valueSeq"), &[], false, false, "")?;
            v_t_12 = v_called_11.clone();
        } else {
            v_t_12 = V::Null;
        }
        v_t_13 = v_t_12.clone();
    }
    return Ok(v_t_13.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TitleBoxRead (packages/ds-material/src/Component/TitleBoxRead/TitleBoxRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Component/TitleBoxRead/TitleBoxRead.tsx:20#TitleBoxRead
pub fn p_TitleBoxRead_TitleBoxRead(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_hideTitle: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_hasInfo: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_InfoRenderer: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_opt_16: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("hideTitle"))?;
    v_hideTitle = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("hasInfo"))?;
    v_hasInfo = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("InfoRenderer"))?;
    v_InfoRenderer = v_part_8.clone();
    v_port_9 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    if truthy(&V::Bool(truthy(&v_hideTitle))) {
        v_t_13 = V::Null;
    } else {
        v_port_10 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
        v_port_11 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_12 = adapters::port("framework.element", &[v_port_10.clone(), obj(vec![("variant", crate::lit!("caption")), ("color", (if truthy(&not(&V::Bool(truthy(&v_valid)))) { crate::lit!("error") } else { crate::lit!("textSecondary") }))]), v_port_11.clone()], "")?;
        v_t_13 = v_port_12.clone();
    }
    if truthy(&V::Bool(truthy(&v_hasInfo))) {
        v_port_14 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_t_17 = v_InfoRenderer.clone();
        if truthy(&V::Bool(truthy(&v_t_17))) {
            if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
                v_opt_16 = V::Undef;
            } else {
                v_called_15 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("info")], true, false, "schema?.get")?;
                v_opt_16 = v_called_15.clone();
            }
            v_t_17 = v_opt_16.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_17))) {
            v_port_18 = adapters::port("framework.element", &[v_InfoRenderer.clone(), obj(vec![("schema", v_schema.clone()), ("variant", crate::lit!("icon")), ("openAs", crate::lit!("modal")), ("storeKeys", v_storeKeys.clone()), ("valid", v_valid.clone()), ("errors", v_errors.clone())])], "")?;
            v_t_19 = v_port_18.clone();
        } else {
            v_t_19 = V::Null;
        }
        v_port_20 = adapters::port("framework.element", &[v_port_14.clone(), V::Null, v_t_19.clone()], "")?;
        v_t_21 = v_port_20.clone();
    } else {
        v_t_21 = V::Null;
    }
    v_port_22 = adapters::port("framework.element", &[v_port_9.clone(), obj(vec![("style", obj(vec![("display", crate::lit!("flex")), ("opacity", n(0.75_f64))]))]), v_t_13.clone(), v_t_21.clone()], "")?;
    return Ok(v_port_22.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// AccessTooltipIcon (packages/ds-material/src/Component/Tooltip/Tooltip.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Component/Tooltip/Tooltip.tsx:11#AccessTooltipIcon
pub fn p_Tooltip_AccessTooltipIcon(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_title: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("title"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("title"))?;
    v_title = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_3.clone();
    v_port_4 = adapters::port("react.value.Fragment", &[], "")?;
    v_port_5 = adapters::port("@mui/material/Tooltip.value.Tooltip", &[], "")?;
    v_port_6 = adapters::port("framework.element", &[v_port_5.clone(), obj(vec![("title", v_title.clone())]), v_children.clone()], "")?;
    v_port_7 = adapters::port("@mui/utils.value.visuallyHidden", &[], "")?;
    v_port_8 = adapters::port("framework.element", &[crate::lit!("span"), obj(vec![("style", v_port_7.clone())]), v_title.clone()], "")?;
    v_port_9 = adapters::port("framework.element", &[v_port_4.clone(), V::Null, v_port_6.clone(), v_port_8.clone()], "")?;
    return Ok(v_port_9.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ErrorFallback (packages/ds-material/src/ErrorFallback/ErrorFallback.tsx)
/// @origin @ui-schema/ds-material@0.0.0/ErrorFallback/ErrorFallback.tsx:7#ErrorFallback
pub fn p_ErrorFallback_ErrorFallback(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_widget: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_opt_21: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("type"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("type"))?;
    v_type = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("widget"))?;
    v_widget = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_4.clone();
    v_port_5 = adapters::port("@mui/material/Alert.value.Alert", &[], "")?;
    v_port_6 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
    v_port_7 = adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("System Error in Widget!")], "")?;
    v_port_8 = adapters::port("framework.element", &[v_port_6.clone(), obj(vec![("color", crate::lit!("error"))]), v_port_7.clone()], "")?;
    v_port_9 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
    v_port_10 = adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("Type:")], "")?;
    v_port_11 = adapters::port("immutable.List.isList", &[v_type.clone()], "List.isList")?;
    if truthy(&V::Bool(truthy(&v_port_11))) {
        v_port_12 = adapters::port("immutable.join", &[v_type.clone(), crate::lit!(", ")], "type.join")?;
        v_t_13 = v_port_12.clone();
    } else {
        v_t_13 = (if truthy(&V::Bool(truthy(&v_type))) { v_type.clone() } else { crate::lit!("-") });
    }
    v_port_14 = adapters::port("framework.element", &[v_port_9.clone(), V::Null, v_port_10.clone(), crate::lit!(" "), v_t_13.clone()], "")?;
    v_port_15 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
    v_port_16 = adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("Widget:")], "")?;
    v_port_17 = adapters::port("framework.element", &[v_port_15.clone(), V::Null, v_port_16.clone(), crate::lit!(" "), (if truthy(&V::Bool(truthy(&v_widget))) { v_widget.clone() } else { crate::lit!("-") })], "")?;
    v_port_18 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
    v_port_19 = adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("Keys:")], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_storeKeys, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_storeKeys) } }) {
        v_opt_21 = V::Undef;
    } else {
        v_port_20 = adapters::port("immutable.toJS", &[v_storeKeys.clone()], "storeKeys?.toJS")?;
        v_opt_21 = v_port_20.clone();
    }
    v_port_22 = adapters::port("js.JSON.stringify", &[v_opt_21.clone()], "JSON.stringify")?;
    v_port_23 = adapters::port("framework.element", &[crate::lit!("code"), V::Null, v_port_22.clone()], "")?;
    v_port_24 = adapters::port("framework.element", &[v_port_18.clone(), obj(vec![("variant", crate::lit!("caption"))]), v_port_19.clone(), crate::lit!(" "), v_port_23.clone()], "")?;
    v_port_25 = adapters::port("framework.element", &[v_port_5.clone(), obj(vec![("severity", crate::lit!("error"))]), v_port_8.clone(), v_port_14.clone(), v_port_17.clone(), v_port_24.clone()], "")?;
    return Ok(v_port_25.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaGridItemLegacy (packages/ds-material/src/Grid/Grid.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Grid/Grid.tsx:21#SchemaGridItemLegacy
pub fn p_ds_material_src_Grid_Grid_SchemaGridItemLegacy(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_defaultMd: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_style: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_className: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_classes: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_onContextMenu: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_view: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_viewXs: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_viewSm: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_viewMd: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_viewLg: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_viewXl: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("defaultMd"))?;
    v_defaultMd = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("style"))?;
    v_style = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("className"))?;
    v_className = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("classes"))?;
    v_classes = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("onContextMenu"))?;
    v_onContextMenu = v_part_8.clone();
    if truthy(&V::Bool(truthy(&v_schema))) {
        v_port_9 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("view")], "schema.get")?;
        v_t_10 = v_port_9.clone();
    } else {
        v_t_10 = V::Undef;
    }
    v_view = v_t_10.clone();
    if truthy(&V::Bool(truthy(&v_view))) {
        v_port_11 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeXs")], "view.get")?;
        v_t_12 = (if truthy(&V::Bool(truthy(&v_port_11))) { v_port_11.clone() } else { n(12.0_f64) });
    } else {
        v_t_12 = n(12.0_f64);
    }
    v_viewXs = v_t_12.clone();
    if truthy(&V::Bool(truthy(&v_view))) {
        v_port_13 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeSm")], "view.get")?;
        v_t_14 = v_port_13.clone();
    } else {
        v_t_14 = V::Undef;
    }
    v_viewSm = v_t_14.clone();
    if truthy(&V::Bool(truthy(&v_view))) {
        v_port_15 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeMd")], "view.get")?;
        v_t_16 = v_port_15.clone();
    } else {
        v_t_16 = v_defaultMd.clone();
    }
    v_viewMd = v_t_16.clone();
    if truthy(&V::Bool(truthy(&v_view))) {
        v_port_17 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeLg")], "view.get")?;
        v_t_18 = v_port_17.clone();
    } else {
        v_t_18 = V::Undef;
    }
    v_viewLg = v_t_18.clone();
    if truthy(&V::Bool(truthy(&v_view))) {
        v_port_19 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeXl")], "view.get")?;
        v_t_20 = v_port_19.clone();
    } else {
        v_t_20 = V::Undef;
    }
    v_viewXl = v_t_20.clone();
    v_port_21 = adapters::port("@mui/material/Grid.value.Grid", &[], "")?;
    v_port_22 = adapters::port("framework.element", &[v_port_21.clone(), obj(vec![("item", V::Bool(true)), ("xs", v_viewXs.clone()), ("sm", v_viewSm.clone()), ("md", v_viewMd.clone()), ("lg", v_viewLg.clone()), ("xl", v_viewXl.clone()), ("style", v_style.clone()), ("className", v_className.clone()), ("classes", v_classes.clone()), ("onContextMenu", v_onContextMenu.clone())]), v_children.clone()], "")?;
    return Ok(v_port_22.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaGridHandler (packages/ds-material/src/Grid/Grid.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Grid/Grid.tsx:61#SchemaGridHandler
pub fn p_ds_material_src_Grid_Grid_SchemaGridHandler(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_noGridProp: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_isVirtual: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_align: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_style: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_noGrid: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_nestedNext: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    v_check_1 = destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("noGrid"))?;
    v_noGridProp = v_part_3.clone();
    v_part_4 = member(v_props, &crate::lit!("isVirtual"))?;
    v_isVirtual = v_part_4.clone();
    v_part_5 = member(v_props, &crate::lit!("Next"))?;
    v_Next = v_part_5.clone();
    v_port_6 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("align")])], "schema.getIn")?;
    v_align = v_port_6.clone();
    v_port_7 = adapters::port("react.useMemo", &[proc_value(p_ds_material_src_Grid_Grid_SchemaGridHandler_lambda_118, vec![v_align.clone()], ""), arr(vec![v_align.clone()])], "React.useMemo")?;
    v_style = v_port_7.clone();
    v_t_9 = (if truthy(&V::Bool(truthy(&v_noGridProp))) { v_noGridProp.clone() } else { v_isVirtual.clone() });
    if truthy(&not(&V::Bool(truthy(&v_t_9)))) {
        v_port_8 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("noGrid")])], "schema.getIn")?;
        v_t_9 = v_port_8.clone();
    }
    v_noGrid = v_t_9.clone();
    v_port_10 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![(*v_props).clone()]))?], "")?;
    v_nestedNext = v_port_10.clone();
    if truthy(&V::Bool(truthy(&v_noGrid))) {
        v_t_12 = v_nestedNext.clone();
    } else {
        v_port_11 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Grid_Grid_SchemaGridItemLegacy, vec![], "SchemaGridItemLegacy"), p_ds_material_src_Grid_Grid_SchemaGridItemLegacy as ProcFn), obj(vec![("schema", v_schema.clone()), ("style", v_style.clone())]), v_nestedNext.clone()], "")?;
        v_t_12 = v_port_11.clone();
    }
    return Ok(v_t_12.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.ts)
/// @origin @ui-schema/ds-material@0.0.0/Utils/convertStringToNumber/convertStringToNumber.ts:6#convertStringToNumber
pub fn p_convertStringToNumber_convertStringToNumber(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_type = args.get(1).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_r_1 = p_schemaTypeIs_schemaTypeIsNumeric(&[], &[(*v_type).clone()])?;
    if truthy(&V::Bool(truthy(&v_r_1))) {
        v_port_2 = adapters::port("js.isNaN", &[(match (v_value,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) * 1.0_f64)), _ => arith("mul", v_value, &n(1.0_f64))? })], "isNaN")?;
        if truthy(&V::Bool(truthy(&v_port_2))) {
            v_port_3 = adapters::port("js.console.error", &[crate::lit!("Invalid Type: input not a number in")], "console.error")?;
            return Ok(V::Undef);
        } else {
            return Ok((if truthy(&V::Bool(strict_eq(v_value, &crate::lit!("")))) { crate::lit!("") } else { (match (v_value,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) * 1.0_f64)), _ => arith("mul", v_value, &n(1.0_f64))? }) }));
        }
    } else {
        return Ok((*v_value).clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// forbidInvalidNumber (packages/ds-material/src/Utils/forbidInvalidNumber/forbidInvalidNumber.ts)
/// @origin @ui-schema/ds-material@0.0.0/Utils/forbidInvalidNumber/forbidInvalidNumber.ts:19#forbidInvalidNumber
pub fn p_forbidInvalidNumber_forbidInvalidNumber(bound: &[V], args: &[V]) -> R {
    let v_e = args.get(0).unwrap_or(&V::Undef);
    let v_type = args.get(1).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_value_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    v_r_1 = p_schemaTypeIs_schemaTypeIsNumeric(&[], &[(*v_type).clone()])?;
    v_t_2 = (if truthy(&V::Bool(truthy(&v_r_1))) { not(&V::Bool(truthy(&member(v_e, &crate::lit!("altKey"))?))) } else { v_r_1.clone() });
    v_t_3 = (if truthy(&V::Bool(truthy(&v_t_2))) { not(&V::Bool(truthy(&member(v_e, &crate::lit!("ctrlKey"))?))) } else { v_t_2.clone() });
    v_t_6 = (if truthy(&V::Bool(truthy(&v_t_3))) { not(&V::Bool(truthy(&member(v_e, &crate::lit!("metaKey"))?))) } else { v_t_3.clone() });
    if truthy(&V::Bool(truthy(&v_t_6))) {
        v_value_4 = p_forbidInvalidNumber_numberKeys_value(&[], &[])?;
        v_called_5 = method_call(&v_value_4, &crate::lit!("has"), &[member(v_e, &crate::lit!("key"))?], false, false, "numberKeys.has")?;
        v_t_6 = not(&V::Bool(truthy(&v_called_5)));
    }
    if truthy(&V::Bool(truthy(&v_t_6))) {
        v_called_7 = method_call(v_e, &crate::lit!("preventDefault"), &[], false, false, "e.preventDefault")?;
        v_called_8 = method_call(v_e, &crate::lit!("stopPropagation"), &[], false, false, "e.stopPropagation")?;
        return Ok(V::Bool(true));
    } else {
        return Ok(V::Bool(false));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getOptionsFromSchema (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.ts)
/// @origin @ui-schema/ds-material@0.0.0/Utils/useOptionsFromSchema/useOptionsFromSchema.ts:83#getOptionsFromSchema
pub fn p_useOptionsFromSchema_getOptionsFromSchema(bound: &[V], args: &[V]) -> R {
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let v_schema = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_ttEnum: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_enumValues: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_valueSchemas: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_schemasFromApplicators: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_uniqueValueSchemas: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    if truthy(&not(&V::Bool(truthy(v_schema)))) {
        return Ok(obj(vec![("enumValues", V::Undef), ("valueSchemas", V::Undef)]));
    } else {
        v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("ttEnum")], "schema.get")?;
        v_ttEnum = v_port_1.clone();
        v_port_2 = adapters::port("immutable.has", &[(*v_schema).clone(), crate::lit!("enum")], "schema.has")?;
        if truthy(&V::Bool(truthy(&v_port_2))) {
            v_port_3 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("enum")], "schema.get")?;
            v_enumValues = v_port_3.clone();
            v_port_4 = adapters::port("immutable.map", &[v_enumValues.clone(), proc_value(p_useOptionsFromSchema_getOptionsFromSchema_lambda_119, vec![(*v_schema).clone(), (*v_storeKeys).clone(), v_ttEnum.clone()], "")], "enumValues.map")?;
            v_valueSchemas = v_port_4.clone();
            return Ok(obj(vec![("enumValues", v_enumValues.clone()), ("valueSchemas", v_valueSchemas.clone())]));
        } else {
            v_port_5 = adapters::port("immutable.delete", &[(*v_schema).clone(), crate::lit!("const")], "schema.delete")?;
            v_r_6 = p_useOptionsFromSchema_flattenSchemaOptions(&[], &[v_port_5.clone(), v_ttEnum.clone()])?;
            v_schemasFromApplicators = v_r_6.clone();
            v_port_7 = adapters::port("immutable.size", &[v_schemasFromApplicators.clone()], "")?;
            if (match (&v_port_7,) { (V::Num(scalar_0),) => ((*scalar_0) > 0.0_f64), _ => truthy(&compare("gt", &v_port_7, &n(0.0_f64))?) }) {
                v_port_8 = adapters::port("immutable.groupBy", &[v_schemasFromApplicators.clone(), proc_value(p_useOptionsFromSchema_getOptionsFromSchema_lambda_120, vec![], "")], "")?;
                v_port_9 = adapters::port("immutable.map", &[v_port_8.clone(), proc_value(p_useOptionsFromSchema_getOptionsFromSchema_lambda_121, vec![], "")], "")?;
                v_port_10 = adapters::port("immutable.toList", &[v_port_9.clone()], "")?;
                v_uniqueValueSchemas = v_port_10.clone();
                v_port_11 = adapters::port("immutable.map", &[v_uniqueValueSchemas.clone(), proc_value(p_useOptionsFromSchema_getOptionsFromSchema_lambda_122, vec![], "")], "uniqueValueSchemas.map")?;
                v_enumValues = v_port_11.clone();
                return Ok(obj(vec![("enumValues", v_enumValues.clone()), ("valueSchemas", v_uniqueValueSchemas.clone())]));
            } else {
                return Ok(obj(vec![("enumValues", V::Undef), ("valueSchemas", V::Undef)]));
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOptionsFromSchema (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.ts)
/// @origin @ui-schema/ds-material@0.0.0/Utils/useOptionsFromSchema/useOptionsFromSchema.ts:143#useOptionsFromSchema
pub fn p_useOptionsFromSchema_useOptionsFromSchema(bound: &[V], args: &[V]) -> R {
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let v_schema = args.get(1).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_useOptionsFromSchema_getOptionsFromSchema(&[], &[(*v_storeKeys).clone(), (*v_schema).clone()])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// AccordionStack (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Accordions/Accordions.tsx:90#AccordionStack (made once)
pub fn p_Accordions_AccordionStack_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("Accordions_AccordionStack_value"))?) {
        return Ok(property(&v_app, &crate::lit!("Accordions_AccordionStack_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_Accordions_AccordionStackBase, vec![], "AccordionStackBase"), p_Accordions_AccordionStackBase as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("Accordions_AccordionStack_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("Accordions_AccordionStack_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// AccordionsRendererBase (packages/ds-material/src/Widgets/Accordions/Accordions.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Accordions/Accordions.tsx:103#AccordionsRendererBase
pub fn p_Accordions_AccordionsRendererBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_check_8: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_store: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_done_13: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_open: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_setOpen: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_properties: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_opt_22: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_opt_24: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_opt_26: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_5.clone();
    v_port_6 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema"), crate::lit!("storeKeys"), crate::lit!("errors"), crate::lit!("showValidity")])], "")?;
    v_props = v_port_6.clone();
    v_r_7 = p_UIStoreProvider_useUIStore(&[], &[])?;
    v_check_8 = destructure(&v_r_7, &crate::lit!("store"), &V::Null)?;
    v_part_9 = member(&v_r_7, &crate::lit!("store"))?;
    v_store = v_part_9.clone();
    v_port_10 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("defaultExpanded")], "schema.get")?;
    v_port_11 = or_not_iterable(adapters::port("react.useState", &[(if truthy(&V::Bool(truthy(&v_port_10))) { v_port_10.clone() } else { crate::lit!("") })], "React.useState"))?;
    v_port_12 = adapters::port("js.iterator", &[v_port_11.clone()], "")?;
    v_done_13 = V::Bool(false);
    v_part_14 = V::Undef;
    if truthy(&not(&v_done_13)) {
        v_port_15 = adapters::port("js.next", &[v_port_12.clone()], "")?;
        if truthy(&member(&v_port_15, &crate::lit!("done"))?) {
            v_done_13 = V::Bool(true);
        } else {
            v_part_14 = member(&v_port_15, &crate::lit!("value"))?;
        }
    }
    v_open = v_part_14.clone();
    v_part_16 = V::Undef;
    if truthy(&not(&v_done_13)) {
        v_port_17 = adapters::port("js.next", &[v_port_12.clone()], "")?;
        if truthy(&member(&v_port_17, &crate::lit!("done"))?) {
            v_done_13 = V::Bool(true);
        } else {
            v_part_16 = member(&v_port_17, &crate::lit!("value"))?;
        }
    }
    v_setOpen = v_part_16.clone();
    if truthy(&not(&v_done_13)) {
        v_port_18 = adapters::port("js.iteratorClose", &[v_port_12.clone()], "")?;
    }
    v_port_19 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("properties")], "schema.get")?;
    v_properties = v_port_19.clone();
    v_port_20 = adapters::port("framework.fragment", &[], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_properties, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_properties) } }) {
        v_opt_22 = V::Undef;
    } else {
        v_port_21 = adapters::port("immutable.map", &[v_properties.clone(), proc_value(p_Accordions_AccordionsRendererBase_lambda_123, vec![v_props.clone(), v_schema.clone(), v_storeKeys.clone(), v_open.clone(), v_setOpen.clone(), v_showValidity.clone(), v_store.clone()], "")], "properties?.map")?;
        v_opt_22 = v_port_21.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_properties, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_properties) } }) {
        v_opt_24 = V::Undef;
    } else {
        v_port_23 = adapters::port("immutable.valueSeq", &[v_opt_22.clone()], "")?;
        v_opt_24 = v_port_23.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_properties, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_properties) } }) {
        v_opt_26 = V::Undef;
    } else {
        v_port_25 = adapters::port("immutable.toArray", &[v_opt_24.clone()], "")?;
        v_opt_26 = v_port_25.clone();
    }
    v_port_27 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_28 = adapters::port("framework.element", &[v_port_20.clone(), V::Null, v_opt_26.clone(), v_port_27.clone()], "")?;
    return Ok(v_port_28.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// AccordionsRenderer (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Accordions/Accordions.tsx:138#AccordionsRenderer (made once)
pub fn p_Accordions_AccordionsRenderer_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("Accordions_AccordionsRenderer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("Accordions_AccordionsRenderer_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_Accordions_AccordionsRendererBase, vec![], "AccordionsRendererBase"), p_Accordions_AccordionsRendererBase as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("Accordions_AccordionsRenderer_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("Accordions_AccordionsRenderer_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// CardRenderer (packages/ds-material/src/Widgets/Card/Card.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Card/Card.tsx:10#CardRenderer
pub fn p_Card_CardRenderer(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_t_15: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    v_check_1 = destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_port_4 = adapters::port("@mui/material/Card.value.Card", &[], "")?;
    v_called_5 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("ev")])], false, false, "schema.getIn")?;
    v_called_6 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("variant")])], false, false, "schema.getIn")?;
    v_called_7 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("bg")])], false, false, "schema.getIn")?;
    v_port_8 = adapters::port("@mui/material/CardContent.value.CardContent", &[], "")?;
    v_called_9 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], false, false, "schema.getIn")?;
    if truthy(&V::Bool(truthy(&v_called_9))) {
        v_t_15 = V::Null;
    } else {
        v_port_10 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
        v_called_11 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], false, false, "schema.getIn")?;
        v_called_12 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], false, false, "schema.getIn")?;
        v_port_13 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_14 = adapters::port("framework.element", &[v_port_10.clone(), obj(vec![("variant", (if truthy(&V::Bool(truthy(&v_called_11))) { v_called_11.clone() } else { crate::lit!("h5") })), ("component", (if truthy(&V::Bool(truthy(&v_called_12))) { v_called_12.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))]), v_port_13.clone()], "")?;
        v_t_15 = v_port_14.clone();
    }
    v_port_16 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_port_17 = adapters::port("framework.element", &[declared_value(proc_value(p_ObjectRenderer_ObjectRendererBase, vec![], "ObjectRendererBase"), p_ObjectRenderer_ObjectRendererBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone()]))?], "")?;
    v_port_18 = adapters::port("framework.element", &[v_port_16.clone(), obj(vec![("py", n(1.0_f64))]), v_port_17.clone()], "")?;
    v_port_19 = adapters::port("framework.element", &[v_port_8.clone(), V::Null, v_t_15.clone(), v_port_18.clone()], "")?;
    v_port_20 = adapters::port("framework.element", &[v_port_4.clone(), obj(vec![("elevation", v_called_5.clone()), ("variant", v_called_6.clone()), ("style", (if truthy(&V::Bool(strict_eq(&v_called_7, &V::Bool(false)))) { obj(vec![("background", crate::lit!("transparent"))]) } else { V::Undef }))]), v_port_19.clone()], "")?;
    return Ok(v_port_20.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// FormGroupBase (packages/ds-material/src/Widgets/FormGroup/FormGroup.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/FormGroup/FormGroup.tsx:11#FormGroupBase
pub fn p_FormGroup_FormGroupBase(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_check_6: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_spacing: V = V::Undef;
    let mut v_opt_10: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_Widget: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_called_17: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    v_check_1 = destructure(v_props, &crate::lit!("storeKeys"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("binding"))?;
    v_binding = v_part_3.clone();
    v_part_4 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_4.clone();
    v_port_5 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_6 = destructure(&v_port_5, &crate::lit!("spacing"), &V::Null)?;
    v_part_7 = member(&v_port_5, &crate::lit!("spacing"))?;
    v_spacing = v_part_7.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) {
        v_opt_10 = V::Undef;
    } else {
        if truthy(&{ let t = V::Bool(strict_eq(&member(&v_binding, &crate::lit!("matchWidget"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_binding, &crate::lit!("matchWidget"))?) } }) {
            v_called_8 = V::Undef;
        } else {
            v_called_9 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?;
            v_called_8 = method_call(&v_binding, &crate::lit!("matchWidget"), &[obj(vec![("widgetName", V::Undef), ("schemaType", v_called_9.clone()), ("widgets", (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("widgets"))? }))])], true, true, "binding?.matchWidget")?;
        }
        v_opt_10 = v_called_8.clone();
    }
    v_Widget = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { (if truthy(&{ let t = V::Bool(strict_eq(&v_opt_10, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_10) } }) { V::Undef } else { member(&v_opt_10, &crate::lit!("Widget"))? }) });
    if truthy(&not(&V::Bool(truthy(&v_Widget)))) {
        return Ok(V::Null);
    } else {
        v_port_11 = adapters::port("@mui/material/FormControl.value.FormControl", &[], "")?;
        v_called_12 = call_text(&v_spacing, &[n(1.0_f64)], "spacing")?;
        v_port_13 = adapters::port("@mui/material/FormLabel.value.FormLabel", &[], "")?;
        v_port_14 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_15 = adapters::port("framework.element", &[v_port_13.clone(), obj(vec![("component", crate::lit!("legend"))]), v_port_14.clone()], "")?;
        v_port_16 = adapters::port("@mui/material/FormGroup.value.MuiFormGroup", &[], "")?;
        v_called_17 = call_text(&v_spacing, &[n(1.0_f64)], "spacing")?;
        v_called_18 = call_text(&v_spacing, &[n(1.0_f64)], "spacing")?;
        v_port_19 = adapters::port("framework.element", &[v_Widget.clone(), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("schema", v_schema.clone())])]))?], "")?;
        v_port_20 = adapters::port("framework.element", &[v_port_16.clone(), obj(vec![("style", obj(vec![("marginTop", v_called_17.clone()), ("marginBottom", v_called_18.clone())]))]), v_port_19.clone()], "")?;
        v_port_21 = adapters::port("framework.element", &[v_port_11.clone(), obj(vec![("component", crate::lit!("fieldset")), ("style", obj(vec![("display", crate::lit!("block")), ("marginBottom", v_called_12.clone())]))]), v_port_15.clone(), v_port_20.clone()], "")?;
        return Ok(v_port_21.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// FormGroup (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/FormGroup/FormGroup.tsx:45#FormGroup (made once)
pub fn p_FormGroup_FormGroup_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("FormGroup_FormGroup_value"))?) {
        return Ok(property(&v_app, &crate::lit!("FormGroup_FormGroup_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_FormGroup_FormGroupBase, vec![], "FormGroupBase"), p_FormGroup_FormGroupBase as ProcFn)])?;
        v_r_2 = p_extractValue_extractValue(&[], &[v_r_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("FormGroup_FormGroup_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("FormGroup_FormGroup_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GenericListContentMemo (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/GenericList/GenericList.tsx:11#GenericListContentMemo (made once)
pub fn p_GenericList_GenericListContentMemo_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("GenericList_GenericListContentMemo_value"))?) {
        return Ok(property(&v_app, &crate::lit!("GenericList_GenericListContentMemo_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_GenericListContent_GenericListContent, vec![], "GenericListContent"), p_GenericListContent_GenericListContent as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("GenericList_GenericListContentMemo_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("GenericList_GenericListContentMemo_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GenericList (packages/ds-material/src/Widgets/GenericList/GenericList.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/GenericList/GenericList.tsx:13#GenericList
pub fn p_GenericList_GenericList(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_internalValue: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_value_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("internalValue"))?;
    v_internalValue = v_part_3.clone();
    v_port_4 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("value"), crate::lit!("internalValue")])], "")?;
    v_props = v_port_4.clone();
    v_value_5 = p_GenericList_GenericListContentMemo_value(&[], &[])?;
    v_port_6 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
    if truthy(&V::Bool(truthy(&v_port_6))) {
        v_port_7 = adapters::port("immutable.size", &[v_value.clone()], "")?;
        v_t_8 = v_port_7.clone();
    } else {
        v_t_8 = n(0.0_f64);
    }
    v_value_9 = p_GenericListItem_GenericListItem_value(&[], &[])?;
    v_port_10 = adapters::port("framework.element", &[v_value_5.clone(), merge_maps(&arr(vec![v_props.clone(), obj(vec![("listSize", v_t_8.clone()), ("ComponentItemPos", declared_value(proc_value(p_GenericListItemPos_GenericListItemPos, vec![], "GenericListItemPos"), p_GenericListItemPos_GenericListItemPos as ProcFn)), ("ComponentItemMore", declared_value(proc_value(p_GenericListItemMore_GenericListItemMore, vec![], "GenericListItemMore"), p_GenericListItemMore_GenericListItemMore as ProcFn)), ("ComponentItem", v_value_9.clone()), ("ComponentFooter", declared_value(proc_value(p_GenericListFooter_GenericListFooter, vec![], "GenericListFooter"), p_GenericListFooter_GenericListFooter as ProcFn))])]))?], "")?;
    return Ok(v_port_10.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// LabelBox (packages/ds-material/src/Widgets/LabelBox/LabelBox.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/LabelBox/LabelBox.tsx:8#LabelBox
pub fn p_LabelBox_LabelBox(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    v_check_1 = destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_port_4 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_called_5 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("mt")])], false, false, "schema.getIn")?;
    v_called_6 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("mr")])], false, false, "schema.getIn")?;
    v_called_7 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("mb")])], false, false, "schema.getIn")?;
    v_called_8 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("ml")])], false, false, "schema.getIn")?;
    v_called_9 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("pt")])], false, false, "schema.getIn")?;
    v_called_10 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("pr")])], false, false, "schema.getIn")?;
    v_called_11 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("pb")])], false, false, "schema.getIn")?;
    v_called_12 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("pl")])], false, false, "schema.getIn")?;
    v_called_13 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], false, false, "schema.getIn")?;
    if truthy(&V::Bool(truthy(&v_called_13))) {
        v_t_19 = V::Null;
    } else {
        v_port_14 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
        v_called_15 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], false, false, "schema.getIn")?;
        v_called_16 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], false, false, "schema.getIn")?;
        v_port_17 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_18 = adapters::port("framework.element", &[v_port_14.clone(), obj(vec![("gutterBottom", V::Bool(true)), ("variant", (if truthy(&V::Bool(truthy(&v_called_15))) { v_called_15.clone() } else { crate::lit!("h5") })), ("component", (if truthy(&V::Bool(truthy(&v_called_16))) { v_called_16.clone() } else { crate::lit!("p") }))]), v_port_17.clone()], "")?;
        v_t_19 = v_port_18.clone();
    }
    v_port_20 = adapters::port("framework.element", &[declared_value(proc_value(p_ObjectRenderer_ObjectRendererBase, vec![], "ObjectRendererBase"), p_ObjectRenderer_ObjectRendererBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone()]))?], "")?;
    v_port_21 = adapters::port("framework.element", &[v_port_4.clone(), obj(vec![("mt", v_called_5.clone()), ("mr", v_called_6.clone()), ("mb", v_called_7.clone()), ("ml", v_called_8.clone()), ("pt", v_called_9.clone()), ("pr", v_called_10.clone()), ("pb", v_called_11.clone()), ("pl", v_called_12.clone())]), v_t_19.clone(), v_port_20.clone()], "")?;
    return Ok(v_port_21.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:200#NumberSlider
pub fn p_NumberSlider_NumberSlider(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_scope_4: V = V::Undef;
    let mut v_check_5: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_listMode: V = V::Undef;
    let mut v_max: V = V::Undef;
    let mut v_defaultVal: V = V::Undef;
    let mut v_multipleOf: V = V::Undef;
    let mut v_minItems: V = V::Undef;
    let mut v_maxItems: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_t_25: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_called_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_key_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_t_39: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_t_38: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_t_45: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_t_44: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_value_47: V = V::Undef;
    let mut v_t_48: V = V::Undef;
    let mut v_Component: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_port_51: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?;
    v_props = v_port_3.clone();
    v_scope_4 = obj(vec![]);
    v_check_5 = destructure(&v_props, &crate::lit!("value"), &crate::lit!("props"))?;
    v_part_6 = member(&v_props, &crate::lit!("value"))?;
    v_value = v_part_6.clone();
    v_port_7 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("type")], "schema.get")?;
    v_type = v_port_7.clone();
    v_r_8 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("array")])?;
    v_t_11 = v_r_8.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_11)))) {
        v_t_10 = not(&V::Bool(truthy(&v_type)));
        if truthy(&v_t_10) {
            v_port_9 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
            v_t_10 = v_port_9.clone();
        }
        v_t_11 = v_t_10.clone();
    }
    v_listMode = v_t_11.clone();
    let _ = put(&v_scope_4, &crate::lit!("min"), n(0.0_f64)).map(|_| V::Null)?;
    v_max = n(100.0_f64);
    v_defaultVal = V::Undef;
    v_multipleOf = V::Undef;
    v_minItems = V::Undef;
    v_maxItems = V::Undef;
    if truthy(&V::Bool(truthy(&v_listMode))) {
        v_port_12 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("type")])], "schema.getIn")?;
        v_r_13 = p_schemaTypeIs_schemaTypeIsNumeric(&[], &[v_port_12.clone()])?;
        if truthy(&not(&V::Bool(truthy(&v_r_13)))) {
            return Ok(V::Null);
        } else {
            v_port_14 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("minimum")])], "schema.getIn")?;
            if truthy(&V::Bool(strict_eq(&type_of(&v_port_14), &crate::lit!("number")))) {
                v_port_15 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("minimum")])], "schema.getIn")?;
                v_t_19 = v_port_15.clone();
            } else {
                v_port_16 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("exclusiveMinimum")])], "schema.getIn")?;
                if truthy(&V::Bool(strict_eq(&type_of(&v_port_16), &crate::lit!("number")))) {
                    v_port_17 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("exclusiveMinimum")])], "schema.getIn")?;
                    v_t_18 = add(&v_port_17, &n(1.0_f64))?;
                } else {
                    v_t_18 = member(&v_scope_4, &crate::lit!("min"))?;
                }
                v_t_19 = v_t_18.clone();
            }
            let _ = put(&v_scope_4, &crate::lit!("min"), v_t_19.clone()).map(|_| V::Null)?;
            v_port_20 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("maximum")])], "schema.getIn")?;
            if truthy(&V::Bool(strict_eq(&type_of(&v_port_20), &crate::lit!("number")))) {
                v_port_21 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("maximum")])], "schema.getIn")?;
                v_t_25 = v_port_21.clone();
            } else {
                v_port_22 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("exclusiveMaximum")])], "schema.getIn")?;
                if truthy(&V::Bool(strict_eq(&type_of(&v_port_22), &crate::lit!("number")))) {
                    v_port_23 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("exclusiveMaximum")])], "schema.getIn")?;
                    v_t_24 = (match (&v_port_23,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_port_23, &n(1.0_f64))? });
                } else {
                    v_t_24 = v_max.clone();
                }
                v_t_25 = v_t_24.clone();
            }
            v_max = v_t_25.clone();
            v_port_26 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("multipleOf")])], "schema.getIn")?;
            v_multipleOf = v_port_26.clone();
            v_port_27 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("minItems")], "schema.get")?;
            v_minItems = v_port_27.clone();
            v_port_28 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("maxItems")], "schema.get")?;
            v_maxItems = v_port_28.clone();
            if truthy(&{ let t = (match (&v_minItems,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) < 2.0_f64)), _ => compare("lt", &v_minItems, &n(2.0_f64))? }); if truthy(&t) { t } else { not(&V::Bool(truthy(&v_minItems))) } }) {
                v_minItems = n(2.0_f64);
            }
            v_port_29 = adapters::port("js.new.Array", &[v_minItems.clone()], "")?;
            v_called_30 = method_call(&v_port_29, &crate::lit!("fill"), &[V::Null], false, false, "")?;
            v_port_31 = adapters::port("immutable.map", &[v_called_30.clone(), proc_value(p_NumberSlider_NumberSlider_lambda_124, vec![v_scope_4.clone()], "")], "")?;
            v_defaultVal = v_port_31.clone();
            v_port_32 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("track")])], "schema.getIn")?;
            if truthy(&V::Bool(strict_eq(&v_port_32, &crate::lit!("inverted")))) {
                v_key_33 = arith("sub", &member(&v_defaultVal, &crate::lit!("length"))?, &n(1.0_f64))?;
                let _ = put(&v_defaultVal, &v_key_33, v_max.clone()).map(|_| V::Null)?;
            }
        }
    } else {
        v_port_34 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("minimum")], "schema.get")?;
        if truthy(&V::Bool(strict_eq(&type_of(&v_port_34), &crate::lit!("number")))) {
            v_port_35 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("minimum")], "schema.get")?;
            v_t_39 = v_port_35.clone();
        } else {
            v_port_36 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("exclusiveMinimum")], "schema.get")?;
            if truthy(&V::Bool(strict_eq(&type_of(&v_port_36), &crate::lit!("number")))) {
                v_port_37 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("exclusiveMinimum")], "schema.get")?;
                v_t_38 = add(&v_port_37, &n(1.0_f64))?;
            } else {
                v_t_38 = member(&v_scope_4, &crate::lit!("min"))?;
            }
            v_t_39 = v_t_38.clone();
        }
        let _ = put(&v_scope_4, &crate::lit!("min"), v_t_39.clone()).map(|_| V::Null)?;
        v_port_40 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("maximum")], "schema.get")?;
        if truthy(&V::Bool(strict_eq(&type_of(&v_port_40), &crate::lit!("number")))) {
            v_port_41 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("maximum")], "schema.get")?;
            v_t_45 = v_port_41.clone();
        } else {
            v_port_42 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("exclusiveMaximum")], "schema.get")?;
            if truthy(&V::Bool(strict_eq(&type_of(&v_port_42), &crate::lit!("number")))) {
                v_port_43 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("exclusiveMaximum")], "schema.get")?;
                v_t_44 = (match (&v_port_43,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_port_43, &n(1.0_f64))? });
            } else {
                v_t_44 = v_max.clone();
            }
            v_t_45 = v_t_44.clone();
        }
        v_max = v_t_45.clone();
        v_port_46 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("multipleOf")], "schema.get")?;
        v_multipleOf = v_port_46.clone();
        v_defaultVal = member(&v_scope_4, &crate::lit!("min"))?;
    }
    if truthy(&V::Bool(truthy(&v_listMode))) {
        v_value_47 = p_NumberSlider_ValueNumberSliderRenderer_value(&[], &[])?;
        v_t_48 = v_value_47.clone();
    } else {
        v_t_48 = declared_value(proc_value(p_NumberSlider_NumberSliderRenderer, vec![], "NumberSliderRenderer"), p_NumberSlider_NumberSliderRenderer as ProcFn);
    }
    v_Component = v_t_48.clone();
    v_port_49 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("enum")], "schema.get")?;
    v_port_50 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("const")], "schema.get")?;
    v_port_51 = adapters::port("framework.element", &[v_Component.clone(), merge_maps(&arr(vec![obj(vec![("multipleOf", v_multipleOf.clone()), ("min", member(&v_scope_4, &crate::lit!("min"))?), ("max", v_max.clone()), ("minItems", v_minItems.clone()), ("maxItems", v_maxItems.clone()), ("enumVal", v_port_49.clone()), ("constVal", v_port_50.clone()), ("defaultVal", v_defaultVal.clone()), ("schema", v_schema.clone())]), v_props.clone()]))?], "")?;
    return Ok(v_port_51.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// BoolRenderer (packages/ds-material/src/Widgets/OptionsBoolean/OptionsBoolean.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/OptionsBoolean/OptionsBoolean.tsx:14#BoolRenderer
pub fn p_ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_labelledBy: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_checkedIcon: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_edge: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_icon: V = V::Undef;
    let mut v_currentVal: V = V::Undef;
    let mut v_iconProps: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_prop_18: V = V::Undef;
    let mut v_called_19: V = V::Undef;
    let mut v_called_20: V = V::Undef;
    let mut v_called_21: V = V::Undef;
    let mut v_called_22: V = V::Undef;
    let mut v_prop_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_control: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_called_26: V = V::Undef;
    let mut v_t_35: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_called_28: V = V::Undef;
    let mut v_called_29: V = V::Undef;
    let mut v_called_30: V = V::Undef;
    let mut v_t_32: V = V::Undef;
    let mut v_called_31: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("labelledBy"))?;
    if truthy(&is_undefined(&v_part_11)) {
        v_part_11 = V::Undef;
    }
    v_labelledBy = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("checkedIcon"))?;
    v_checkedIcon = v_part_12.clone();
    v_part_13 = member(v_arg_0, &crate::lit!("edge"))?;
    v_edge = v_part_13.clone();
    v_part_14 = member(v_arg_0, &crate::lit!("icon"))?;
    v_icon = v_part_14.clone();
    v_currentVal = V::Bool(truthy(&v_value));
    v_iconProps = merge_maps(&arr(vec![(if truthy(&V::Bool(truthy(&v_checkedIcon))) { obj(vec![("checkedIcon", v_checkedIcon.clone())]) } else { obj(vec![]) }), (if truthy(&V::Bool(truthy(&v_icon))) { obj(vec![("icon", v_icon.clone())]) } else { obj(vec![]) })]))?;
    v_port_15 = adapters::port("@mui/material/Switch.value.Switch", &[], "")?;
    v_t_16 = not(&V::Bool(truthy(&v_valid)));
    v_t_17 = not(&V::Bool(truthy(&v_valid)));
    v_prop_18 = obj(vec![("& .MuiSwitch-switchBase", obj(vec![("color", (if truthy(&V::Bool(truthy(&(if truthy(&v_t_16) { v_showValidity.clone() } else { v_t_16.clone() })))) { crate::lit!("error.main") } else { V::Undef }))])), ("& .MuiSwitch-track", obj(vec![("backgroundColor", (if truthy(&V::Bool(truthy(&(if truthy(&v_t_17) { v_showValidity.clone() } else { v_t_17.clone() })))) { crate::lit!("error.dark") } else { V::Undef }))]))]);
    v_called_19 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("color")])], false, false, "schema.getIn")?;
    v_called_20 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], false, false, "schema.get")?;
    v_called_21 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("dense")])], false, false, "schema.getIn")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_keysToName, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_keysToName) } }) {
        v_called_22 = V::Undef;
    } else {
        v_called_22 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_prop_23 = proc_value(p_ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_125, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_24 = adapters::port("framework.element", &[v_port_15.clone(), merge_maps(&arr(vec![obj(vec![("sx", v_prop_18.clone()), ("color", v_called_19.clone()), ("required", v_required.clone()), ("checked", v_currentVal.clone()), ("disabled", v_called_20.clone()), ("inputProps", obj(vec![("aria-labelledby", v_labelledBy.clone())])), ("size", (if truthy(&V::Bool(truthy(&v_called_21))) { crate::lit!("small") } else { V::Undef })), ("name", v_called_22.clone()), ("edge", v_edge.clone())]), v_iconProps.clone(), obj(vec![("onChange", v_prop_23.clone())])]))?], "")?;
    v_control = v_port_24.clone();
    v_port_25 = adapters::port("framework.fragment", &[], "")?;
    v_called_26 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], false, false, "schema.getIn")?;
    if truthy(&V::Bool(truthy(&v_called_26))) {
        v_t_35 = v_control.clone();
    } else {
        v_port_27 = adapters::port("@mui/material/FormControlLabel.value.FormControlLabel", &[], "")?;
        v_called_28 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], false, false, "schema.get")?;
        v_called_29 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("labelPlacement")])], false, false, "schema.getIn")?;
        v_called_30 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], false, false, "schema.getIn")?;
        v_t_32 = v_called_30.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_32)))) {
            v_called_31 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("dense")])], false, false, "schema.getIn")?;
            v_t_32 = (if truthy(&V::Bool(truthy(&v_called_31))) { crate::lit!("body2") } else { V::Undef });
        }
        v_port_33 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_34 = adapters::port("framework.element", &[v_port_27.clone(), obj(vec![("disabled", v_called_28.clone()), ("control", v_control.clone()), ("labelPlacement", v_called_29.clone()), ("componentsProps", obj(vec![("typography", obj(vec![("variant", v_t_32.clone())]))])), ("label", v_port_33.clone())])], "")?;
        v_t_35 = v_port_34.clone();
    }
    v_port_36 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_37 = adapters::port("framework.element", &[v_port_25.clone(), V::Null, v_t_35.clone(), v_port_36.clone()], "")?;
    return Ok(v_port_37.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// OptionsCheck (packages/ds-material/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:101#OptionsCheck
pub fn p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_row: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_r_12: V = V::Undef;
    let mut v_check_13: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_valueSchemas: V = V::Undef;
    let mut v_InfoRenderer: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_opt_22: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_t_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_value_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("row"))?;
    v_row = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_10.clone();
    v_port_11 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?;
    v_r_12 = p_useOptionsFromSchema_useOptionsFromSchema(&[], &[v_storeKeys.clone(), v_port_11.clone()])?;
    v_check_13 = destructure(&v_r_12, &crate::lit!("valueSchemas"), &V::Null)?;
    v_part_14 = member(&v_r_12, &crate::lit!("valueSchemas"))?;
    v_valueSchemas = v_part_14.clone();
    v_InfoRenderer = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("InfoRenderer"))? });
    v_port_15 = adapters::port("@mui/material/FormControl.value.FormControl", &[], "")?;
    v_t_16 = not(&V::Bool(truthy(&v_valid)));
    v_port_17 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")])], "schema.getIn")?;
    v_port_18 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_port_19 = adapters::port("@mui/material/FormLabel.value.FormLabel", &[], "")?;
    v_port_20 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
    v_t_23 = v_InfoRenderer.clone();
    if truthy(&V::Bool(truthy(&v_t_23))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_22 = V::Undef;
        } else {
            v_port_21 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("info")], "schema?.get")?;
            v_opt_22 = v_port_21.clone();
        }
        v_t_23 = v_opt_22.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_23))) {
        v_port_24 = adapters::port("framework.element", &[v_InfoRenderer.clone(), obj(vec![("schema", v_schema.clone()), ("variant", crate::lit!("icon")), ("openAs", crate::lit!("modal")), ("storeKeys", v_storeKeys.clone()), ("valid", v_valid.clone()), ("errors", v_errors.clone()), ("align", crate::lit!("right")), ("dense", V::Bool(true))])], "")?;
        v_t_25 = v_port_24.clone();
    } else {
        v_t_25 = V::Undef;
    }
    v_port_26 = adapters::port("framework.element", &[v_port_19.clone(), obj(vec![("component", crate::lit!("legend")), ("style", obj(vec![("width", crate::lit!("100%"))]))]), v_port_20.clone(), v_t_25.clone()], "")?;
    v_port_27 = adapters::port("@mui/material/FormGroup.value.FormGroup", &[], "")?;
    v_value_28 = p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValues_value(&[], &[])?;
    v_port_29 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_port_30 = adapters::port("framework.element", &[v_value_28.clone(), obj(vec![("valueSchemas", v_valueSchemas.clone()), ("storeKeys", v_storeKeys.clone()), ("keysToName", v_keysToName.clone()), ("required", v_required.clone()), ("schema", v_schema.clone()), ("disabled", v_port_29.clone())])], "")?;
    v_port_31 = adapters::port("framework.element", &[v_port_27.clone(), obj(vec![("row", v_row.clone())]), v_port_30.clone()], "")?;
    v_port_32 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_33 = adapters::port("framework.element", &[v_port_15.clone(), obj(vec![("required", v_required.clone()), ("error", (if truthy(&v_t_16) { v_showValidity.clone() } else { v_t_16.clone() })), ("component", crate::lit!("fieldset")), ("fullWidth", V::Bool(true)), ("size", (if truthy(&V::Bool(truthy(&v_port_17))) { crate::lit!("small") } else { V::Undef })), ("disabled", v_port_18.clone())]), v_port_26.clone(), v_port_31.clone(), v_port_32.clone()], "")?;
    return Ok(v_port_33.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// OptionsRadio (packages/ds-material/src/Widgets/OptionsRadio/OptionsRadio.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/OptionsRadio/OptionsRadio.tsx:18#OptionsRadio
pub fn p_ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_row: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_check_14: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_valueSchemas: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_activeValue: V = V::Undef;
    let mut v_InfoRenderer: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_called_20: V = V::Undef;
    let mut v_called_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_opt_25: V = V::Undef;
    let mut v_called_24: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_t_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_opt_32: V = V::Undef;
    let mut v_called_31: V = V::Undef;
    let mut v_opt_34: V = V::Undef;
    let mut v_called_33: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("row"))?;
    v_row = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_12.clone();
    v_r_13 = p_useOptionsFromSchema_useOptionsFromSchema(&[], &[v_storeKeys.clone(), v_schema.clone()])?;
    v_check_14 = destructure(&v_r_13, &crate::lit!("valueSchemas"), &V::Null)?;
    v_part_15 = member(&v_r_13, &crate::lit!("valueSchemas"))?;
    v_valueSchemas = v_part_15.clone();
    if truthy(&not(&is_undefined(&v_value))) {
        v_t_17 = v_value.clone();
    } else {
        v_called_16 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("default")], false, false, "schema.get")?;
        v_t_17 = (if truthy(&V::Bool(truthy(&v_called_16))) { v_called_16.clone() } else { crate::lit!("") });
    }
    v_activeValue = v_t_17.clone();
    v_InfoRenderer = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("InfoRenderer"))? });
    v_port_18 = adapters::port("@mui/material/FormControl.value.FormControl", &[], "")?;
    v_t_19 = not(&V::Bool(truthy(&v_valid)));
    v_called_20 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("dense")])], false, false, "schema.getIn")?;
    v_called_21 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], false, false, "schema.get")?;
    v_port_22 = adapters::port("@mui/material/FormLabel.value.FormLabel", &[], "")?;
    v_port_23 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
    v_t_26 = v_InfoRenderer.clone();
    if truthy(&V::Bool(truthy(&v_t_26))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_25 = V::Undef;
        } else {
            v_called_24 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("info")], true, false, "schema?.get")?;
            v_opt_25 = v_called_24.clone();
        }
        v_t_26 = v_opt_25.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_26))) {
        v_port_27 = adapters::port("framework.element", &[v_InfoRenderer.clone(), obj(vec![("schema", v_schema.clone()), ("variant", crate::lit!("icon")), ("openAs", crate::lit!("modal")), ("storeKeys", v_storeKeys.clone()), ("valid", v_valid.clone()), ("errors", v_errors.clone()), ("align", crate::lit!("right")), ("dense", V::Bool(true))])], "")?;
        v_t_28 = v_port_27.clone();
    } else {
        v_t_28 = V::Undef;
    }
    v_port_29 = adapters::port("framework.element", &[v_port_22.clone(), obj(vec![("component", crate::lit!("legend")), ("style", obj(vec![("width", crate::lit!("100%"))]))]), v_port_23.clone(), v_t_28.clone()], "")?;
    v_port_30 = adapters::port("@mui/material/RadioGroup.value.RadioGroup", &[], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchemas) } }) {
        v_opt_32 = V::Undef;
    } else {
        v_called_31 = method_call(&v_valueSchemas, &crate::lit!("map"), &[proc_value(p_ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_126, vec![v_schema.clone(), v_value.clone(), v_activeValue.clone(), v_keysToName.clone(), v_storeKeys.clone(), v_onChange.clone(), v_required.clone()], "")], true, false, "valueSchemas?.map")?;
        v_opt_32 = v_called_31.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchemas) } }) {
        v_opt_34 = V::Undef;
    } else {
        v_called_33 = method_call(&v_opt_32, &crate::lit!("valueSeq"), &[], false, false, "")?;
        v_opt_34 = v_called_33.clone();
    }
    v_port_35 = adapters::port("framework.element", &[v_port_30.clone(), obj(vec![("row", v_row.clone())]), v_opt_34.clone()], "")?;
    v_port_36 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_37 = adapters::port("framework.element", &[v_port_18.clone(), obj(vec![("required", v_required.clone()), ("error", (if truthy(&v_t_19) { v_showValidity.clone() } else { v_t_19.clone() })), ("component", crate::lit!("fieldset")), ("fullWidth", V::Bool(true)), ("size", (if truthy(&V::Bool(truthy(&v_called_20))) { crate::lit!("small") } else { V::Undef })), ("disabled", v_called_21.clone())]), v_port_29.clone(), v_port_35.clone(), v_port_36.clone()], "")?;
    return Ok(v_port_37.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Select (packages/ds-material/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Select/Select.tsx:18#Select
pub fn p_ds_material_src_Widgets_Select_Select_Select(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_variant: V = V::Undef;
    let mut v_r_12: V = V::Undef;
    let mut v_check_13: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_t: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_r_16: V = V::Undef;
    let mut v_check_17: V = V::Undef;
    let mut v_part_18: V = V::Undef;
    let mut v_valueSchemas: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_opt_20: V = V::Undef;
    let mut v_called_19: V = V::Undef;
    let mut v_currentValue: V = V::Undef;
    let mut v_called_22: V = V::Undef;
    let mut v_denseOptions: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_called_25: V = V::Undef;
    let mut v_called_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_called_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_called_33: V = V::Undef;
    let mut v_prop_34: V = V::Undef;
    let mut v_opt_36: V = V::Undef;
    let mut v_called_35: V = V::Undef;
    let mut v_opt_38: V = V::Undef;
    let mut v_called_37: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("variant"))?;
    v_variant = v_part_11.clone();
    v_r_12 = p_UIMeta_useUIMeta(&[], &[])?;
    v_check_13 = destructure(&v_r_12, &crate::lit!("t"), &V::Null)?;
    v_part_14 = member(&v_r_12, &crate::lit!("t"))?;
    v_t = v_part_14.clone();
    v_port_15 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_15.clone();
    v_r_16 = p_useOptionsFromSchema_useOptionsFromSchema(&[], &[v_storeKeys.clone(), v_schema.clone()])?;
    v_check_17 = destructure(&v_r_16, &crate::lit!("valueSchemas"), &V::Null)?;
    v_part_18 = member(&v_r_16, &crate::lit!("valueSchemas"))?;
    v_valueSchemas = v_part_18.clone();
    if truthy(&not(&is_undefined(&v_value))) {
        v_t_21 = v_value.clone();
    } else {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_20 = V::Undef;
        } else {
            v_called_19 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("default")], true, false, "schema?.get")?;
            v_opt_20 = v_called_19.clone();
        }
        v_t_21 = (if truthy(&V::Bool(truthy(&v_opt_20))) { v_opt_20.clone() } else { crate::lit!("") });
    }
    v_currentValue = v_t_21.clone();
    v_called_22 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("denseOptions")])], false, false, "schema.getIn")?;
    v_denseOptions = v_called_22.clone();
    v_port_23 = adapters::port("@mui/material/FormControl.value.FormControl", &[], "")?;
    v_t_24 = not(&V::Bool(truthy(&v_valid)));
    v_called_25 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("dense")])], false, false, "schema.getIn")?;
    v_called_26 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], false, false, "schema.get")?;
    v_port_27 = adapters::port("@mui/material/InputLabel.value.InputLabel", &[], "")?;
    v_port_28 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
    v_port_29 = adapters::port("framework.element", &[v_port_27.clone(), obj(vec![("id", add(&add(&crate::lit!("uis-"), &v_uid)?, &crate::lit!("-label"))?)]), v_port_28.clone()], "")?;
    v_port_30 = adapters::port("@mui/material/Select.value.MuiSelect", &[], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_keysToName, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_keysToName) } }) {
        v_called_31 = V::Undef;
    } else {
        v_called_31 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_port_32 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
    v_called_33 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], false, false, "schema.get")?;
    v_prop_34 = proc_value(p_ds_material_src_Widgets_Select_Select_Select_lambda_128, vec![v_schema.clone(), v_onChange.clone(), v_storeKeys.clone(), v_required.clone()], "");
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchemas) } }) {
        v_opt_36 = V::Undef;
    } else {
        v_called_35 = method_call(&v_valueSchemas, &crate::lit!("map"), &[proc_value(p_ds_material_src_Widgets_Select_Select_Select_lambda_129, vec![v_value.clone(), v_denseOptions.clone(), v_schema.clone()], "")], true, false, "valueSchemas?.map")?;
        v_opt_36 = v_called_35.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchemas) } }) {
        v_opt_38 = V::Undef;
    } else {
        v_called_37 = method_call(&v_opt_36, &crate::lit!("valueSeq"), &[], false, false, "")?;
        v_opt_38 = v_called_37.clone();
    }
    v_port_39 = adapters::port("framework.element", &[v_port_30.clone(), obj(vec![("labelId", add(&add(&crate::lit!("uis-"), &v_uid)?, &crate::lit!("-label"))?), ("id", add(&crate::lit!("uis-"), &v_uid)?), ("name", v_called_31.clone()), ("value", v_currentValue.clone()), ("variant", v_variant.clone()), ("label", v_port_32.clone()), ("renderValue", proc_value(p_ds_material_src_Widgets_Select_Select_Select_lambda_127, vec![v_valueSchemas.clone(), v_t.clone()], "")), ("disabled", v_called_33.clone()), ("onChange", v_prop_34.clone())]), v_opt_38.clone()], "")?;
    v_port_40 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_41 = adapters::port("framework.element", &[v_port_23.clone(), obj(vec![("required", v_required.clone()), ("error", (if truthy(&v_t_24) { v_showValidity.clone() } else { v_t_24.clone() })), ("fullWidth", V::Bool(true)), ("size", (if truthy(&V::Bool(truthy(&v_called_25))) { crate::lit!("small") } else { V::Undef })), ("disabled", v_called_26.clone()), ("variant", v_variant.clone())]), v_port_29.clone(), v_port_39.clone(), v_port_40.clone()], "")?;
    return Ok(v_port_41.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SelectMultiBase (packages/ds-material/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Select/SelectMulti.tsx:24#SelectMultiBase
pub fn p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_variant: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_check_14: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_t: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_r_17: V = V::Undef;
    let mut v_check_18: V = V::Undef;
    let mut v_part_19: V = V::Undef;
    let mut v_valueSchemas: V = V::Undef;
    let mut v_t_25: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_currentValue: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_denseOptions: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_t_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_called_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_t_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_prop_41: V = V::Undef;
    let mut v_opt_43: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_opt_45: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("variant"))?;
    v_variant = v_part_11.clone();
    v_port_12 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_12.clone();
    v_r_13 = p_UIMeta_useUIMeta(&[], &[])?;
    v_check_14 = destructure(&v_r_13, &crate::lit!("t"), &V::Null)?;
    v_part_15 = member(&v_r_13, &crate::lit!("t"))?;
    v_t = v_part_15.clone();
    v_port_16 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?;
    v_r_17 = p_useOptionsFromSchema_useOptionsFromSchema(&[], &[v_storeKeys.clone(), v_port_16.clone()])?;
    v_check_18 = destructure(&v_r_17, &crate::lit!("valueSchemas"), &V::Null)?;
    v_part_19 = member(&v_r_17, &crate::lit!("valueSchemas"))?;
    v_valueSchemas = v_part_19.clone();
    if truthy(&not(&is_undefined(&v_value))) {
        v_t_25 = v_value.clone();
    } else {
        v_port_20 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("default")], "schema.get")?;
        if truthy(&V::Bool(truthy(&v_port_20))) {
            v_port_21 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("default")], "schema.get")?;
            v_port_22 = adapters::port("immutable.List", &[v_port_21.clone()], "List")?;
            v_t_24 = v_port_22.clone();
        } else {
            v_port_23 = adapters::port("immutable.List", &[], "List")?;
            v_t_24 = v_port_23.clone();
        }
        v_t_25 = v_t_24.clone();
    }
    v_currentValue = v_t_25.clone();
    v_port_26 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("denseOptions")])], "schema.getIn")?;
    v_denseOptions = v_port_26.clone();
    v_port_27 = adapters::port("@mui/material/FormControl.value.FormControl", &[], "")?;
    v_t_28 = not(&V::Bool(truthy(&v_valid)));
    v_port_29 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_port_30 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")])], "schema.getIn")?;
    v_port_31 = adapters::port("@mui/material/InputLabel.value.InputLabel", &[], "")?;
    v_port_32 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
    v_port_33 = adapters::port("framework.element", &[v_port_31.clone(), obj(vec![("id", add(&add(&crate::lit!("uis-"), &v_uid)?, &crate::lit!("-label"))?)]), v_port_32.clone()], "")?;
    v_port_34 = adapters::port("@mui/material/Select.value.MuiSelect", &[], "")?;
    v_port_35 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_keysToName, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_keysToName) } }) {
        v_called_36 = V::Undef;
    } else {
        v_called_36 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_port_37 = adapters::port("immutable.List.isList", &[v_currentValue.clone()], "List.isList")?;
    if truthy(&V::Bool(truthy(&v_port_37))) {
        v_port_38 = adapters::port("immutable.toArray", &[v_currentValue.clone()], "currentValue.toArray")?;
        v_t_39 = v_port_38.clone();
    } else {
        v_t_39 = (if truthy(&V::Bool(strict_eq(&kind_of(&v_currentValue), &crate::lit!("list")))) { v_currentValue.clone() } else { V::Null });
    }
    v_port_40 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_prop_41 = proc_value(p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_131, vec![v_schema.clone(), v_onChange.clone(), v_storeKeys.clone(), v_required.clone()], "");
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchemas) } }) {
        v_opt_43 = V::Undef;
    } else {
        v_port_42 = adapters::port("immutable.map", &[v_valueSchemas.clone(), proc_value(p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_132, vec![v_value.clone(), v_denseOptions.clone(), v_schema.clone(), v_currentValue.clone()], "")], "valueSchemas?.map")?;
        v_opt_43 = v_port_42.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchemas) } }) {
        v_opt_45 = V::Undef;
    } else {
        v_port_44 = adapters::port("immutable.valueSeq", &[v_opt_43.clone()], "")?;
        v_opt_45 = v_port_44.clone();
    }
    v_port_46 = adapters::port("framework.element", &[v_port_34.clone(), obj(vec![("labelId", add(&add(&crate::lit!("uis-"), &v_uid)?, &crate::lit!("-label"))?), ("id", add(&crate::lit!("uis-"), &v_uid)?), ("variant", v_variant.clone()), ("label", v_port_35.clone()), ("name", v_called_36.clone()), ("value", v_t_39.clone()), ("multiple", V::Bool(true)), ("renderValue", proc_value(p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130, vec![v_valueSchemas.clone(), v_t.clone()], "")), ("disabled", v_port_40.clone()), ("onChange", v_prop_41.clone())]), v_opt_45.clone()], "")?;
    v_port_47 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_48 = adapters::port("framework.element", &[v_port_27.clone(), obj(vec![("required", v_required.clone()), ("error", (if truthy(&v_t_28) { v_showValidity.clone() } else { v_t_28.clone() })), ("fullWidth", V::Bool(true)), ("disabled", v_port_29.clone()), ("size", (if truthy(&V::Bool(truthy(&v_port_30))) { crate::lit!("small") } else { V::Undef })), ("variant", v_variant.clone())]), v_port_33.clone(), v_port_46.clone(), v_port_47.clone()], "")?;
    return Ok(v_port_48.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SelectMulti (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Select/SelectMulti.tsx:101#SelectMulti (made once)
pub fn p_ds_material_src_Widgets_Select_SelectMulti_SelectMulti_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_material_src_Widgets_Select_SelectMulti_SelectMulti_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Widgets_Select_SelectMulti_SelectMulti_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase, vec![], "SelectMultiBase"), p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase as ProcFn)])?;
        v_r_2 = p_extractValue_extractValue(&[], &[v_r_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("ds_material_src_Widgets_Select_SelectMulti_SelectMulti_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Widgets_Select_SelectMulti_SelectMulti_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SelectChipsBase (packages/ds-material/src/Widgets/SelectChips/SelectChips.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/SelectChips/SelectChips.tsx:16#SelectChipsBase
pub fn p_SelectChips_SelectChipsBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_check_12: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_valueSchemas: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_currentValue: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_opt_26: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_opt_28: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_9.clone();
    v_port_10 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?;
    v_r_11 = p_useOptionsFromSchema_useOptionsFromSchema(&[], &[v_storeKeys.clone(), v_port_10.clone()])?;
    v_check_12 = destructure(&v_r_11, &crate::lit!("valueSchemas"), &V::Null)?;
    v_part_13 = member(&v_r_11, &crate::lit!("valueSchemas"))?;
    v_valueSchemas = v_part_13.clone();
    v_port_14 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
    if truthy(&V::Bool(truthy(&v_port_14))) {
        v_t_19 = v_value.clone();
    } else {
        v_port_15 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("default")], "schema.get")?;
        v_port_16 = adapters::port("immutable.List", &[v_port_15.clone()], "List")?;
        v_t_18 = v_port_16.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_18)))) {
            v_port_17 = adapters::port("immutable.List", &[], "List")?;
            v_t_18 = v_port_17.clone();
        }
        v_t_19 = v_t_18.clone();
    }
    v_currentValue = v_t_19.clone();
    v_port_20 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_port_21 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
    v_port_22 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
    v_port_23 = adapters::port("framework.element", &[v_port_21.clone(), obj(vec![("color", (if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_showValidity))) { not(&V::Bool(truthy(&v_valid))) } else { v_showValidity.clone() })))) { crate::lit!("error") } else { V::Undef }))]), v_port_22.clone()], "")?;
    v_port_24 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchemas) } }) {
        v_opt_26 = V::Undef;
    } else {
        v_port_25 = adapters::port("immutable.map", &[v_valueSchemas.clone(), proc_value(p_SelectChips_SelectChipsBase_lambda_133, vec![v_schema.clone(), v_currentValue.clone(), v_onChange.clone(), v_storeKeys.clone(), v_required.clone(), v_value.clone()], "")], "valueSchemas?.map")?;
        v_opt_26 = v_port_25.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchemas) } }) {
        v_opt_28 = V::Undef;
    } else {
        v_port_27 = adapters::port("immutable.valueSeq", &[v_opt_26.clone()], "")?;
        v_opt_28 = v_port_27.clone();
    }
    v_port_29 = adapters::port("framework.element", &[v_port_24.clone(), obj(vec![("mt", n(1.0_f64)), ("style", obj(vec![("display", crate::lit!("flex")), ("flexWrap", crate::lit!("wrap"))]))]), v_opt_28.clone()], "")?;
    v_port_30 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_31 = adapters::port("framework.element", &[v_port_20.clone(), V::Null, v_port_23.clone(), v_port_29.clone(), v_port_30.clone()], "")?;
    return Ok(v_port_31.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SelectChips (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/SelectChips/SelectChips.tsx:76#SelectChips (made once)
pub fn p_SelectChips_SelectChips_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SelectChips_SelectChips_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SelectChips_SelectChips_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_SelectChips_SelectChipsBase, vec![], "SelectChipsBase"), p_SelectChips_SelectChipsBase as ProcFn)])?;
        v_r_2 = p_extractValue_extractValue(&[], &[v_r_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("SelectChips_SelectChips_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SelectChips_SelectChips_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SimpleListItemBase (packages/ds-material/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/SimpleList/SimpleList.tsx:30#SimpleListItemBase
pub fn p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_notDeletable: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_readOnly: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_index: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_prop_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("showValidity"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("notDeletable"))?;
    v_notDeletable = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("readOnly"))?;
    v_readOnly = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("index"))?;
    v_index = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("btnSize"))?;
    v_btnSize = v_part_10.clone();
    v_port_11 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_port_12 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?;
    v_port_13 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_index.clone()], "storeKeys.push")?;
    v_port_14 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("showValidity", v_showValidity.clone()), ("noGrid", V::Bool(true)), ("schema", v_port_12.clone()), ("parentSchema", v_schema.clone()), ("storeKeys", v_port_13.clone())])], "")?;
    v_port_15 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("style", obj(vec![("display", crate::lit!("flex")), ("flexDirection", crate::lit!("column")), ("flexGrow", n(2.0_f64))]))]), v_port_14.clone()], "")?;
    if truthy(&{ let t = not(&V::Bool(truthy(&v_readOnly))); if truthy(&t) { not(&V::Bool(truthy(&v_notDeletable))) } else { t } }) {
        v_port_16 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
        v_prop_17 = proc_value(p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase_lambda_134, vec![v_onChange.clone(), v_storeKeys.clone(), v_index.clone(), v_schema.clone(), v_required.clone()], "");
        v_port_18 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.remove-entry"))])], "")?;
        v_port_19 = adapters::port("@mui/icons-material/Remove.value.Remove", &[], "")?;
        v_port_20 = adapters::port("framework.element", &[v_port_19.clone(), obj(vec![("fontSize", crate::lit!("inherit")), ("style", obj(vec![("margin", n(2.0_f64))]))])], "")?;
        v_port_21 = adapters::port("framework.element", &[declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), obj(vec![("title", v_port_18.clone())]), v_port_20.clone()], "")?;
        v_port_22 = adapters::port("framework.element", &[v_port_16.clone(), obj(vec![("onClick", v_prop_17.clone()), ("size", (if truthy(&V::Bool(truthy(&v_btnSize))) { v_btnSize.clone() } else { crate::lit!("small") })), ("style", obj(vec![("margin", crate::lit!("auto 6px")), ("flexShrink", n(0.0_f64))]))]), v_port_21.clone()], "")?;
        v_t_23 = v_port_22.clone();
    } else {
        v_t_23 = V::Null;
    }
    v_port_24 = adapters::port("framework.element", &[v_port_11.clone(), obj(vec![("style", obj(vec![("display", crate::lit!("flex"))]))]), v_port_15.clone(), v_t_23.clone()], "")?;
    return Ok(v_port_24.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SimpleListItem (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/SimpleList/SimpleList.tsx:65#SimpleListItem (made once)
pub fn p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItem_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItem_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItem_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase, vec![], "SimpleListItemBase"), p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItem_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItem_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SimpleListInner (packages/ds-material/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/SimpleList/SimpleList.tsx:71#SimpleListInner
pub fn p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_listSize: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_btnAddShowLabel: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_btnAddStyle: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_btnSizeProp: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_btnVariantProp: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_btnColorProp: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_btnVariant: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_btnColor: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_notAddable: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_notDeletable: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_readOnly: V = V::Undef;
    let mut v_InfoRenderer: V = V::Undef;
    let mut v_canAdd: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_t_33: V = V::Undef;
    let mut v_t_36: V = V::Undef;
    let mut v_opt_35: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_t_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_acc_45: V = V::Undef;
    let mut v_i_44: V = V::Undef;
    let mut v__itemVal: V = V::Undef;
    let mut v_i: V = V::Undef;
    let mut v_value_47: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_t_50: V = V::Undef;
    let mut v_t_51: V = V::Undef;
    let mut v_port_52: V = V::Undef;
    let mut v_prop_53: V = V::Undef;
    let mut v_port_54: V = V::Undef;
    let mut v_port_55: V = V::Undef;
    let mut v_port_56: V = V::Undef;
    let mut v_port_57: V = V::Undef;
    let mut v_port_58: V = V::Undef;
    let mut v_t_59: V = V::Undef;
    let mut v_port_60: V = V::Undef;
    let mut v_port_61: V = V::Undef;
    let mut v_t_62: V = V::Undef;
    let mut v_port_63: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("listSize"))?;
    v_listSize = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("btnAddShowLabel"))?;
    v_btnAddShowLabel = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("btnAddStyle"))?;
    v_btnAddStyle = v_part_12.clone();
    v_part_13 = member(v_arg_0, &crate::lit!("btnSize"))?;
    v_btnSizeProp = v_part_13.clone();
    v_part_14 = member(v_arg_0, &crate::lit!("btnVariant"))?;
    v_btnVariantProp = v_part_14.clone();
    v_part_15 = member(v_arg_0, &crate::lit!("btnColor"))?;
    v_btnColorProp = v_part_15.clone();
    v_port_16 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?;
    v_t_17 = (if truthy(&V::Bool(truthy(&v_port_16))) { v_port_16.clone() } else { v_btnSizeProp.clone() });
    v_btnSize = (if truthy(&V::Bool(truthy(&v_t_17))) { v_t_17.clone() } else { crate::lit!("small") });
    v_port_18 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnVariant")])], "schema.getIn")?;
    v_t_19 = (if truthy(&V::Bool(truthy(&v_port_18))) { v_port_18.clone() } else { v_btnVariantProp.clone() });
    v_btnVariant = (if truthy(&V::Bool(truthy(&v_t_19))) { v_t_19.clone() } else { V::Undef });
    v_port_20 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnColor")])], "schema.getIn")?;
    v_t_21 = (if truthy(&V::Bool(truthy(&v_port_20))) { v_port_20.clone() } else { v_btnColorProp.clone() });
    v_btnColor = (if truthy(&V::Bool(truthy(&v_t_21))) { v_t_21.clone() } else { V::Undef });
    v_port_22 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("notAddable")], "schema.get")?;
    v_notAddable = v_port_22.clone();
    v_port_23 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("notDeletable")], "schema.get")?;
    v_notDeletable = v_port_23.clone();
    v_port_24 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_readOnly = v_port_24.clone();
    v_InfoRenderer = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("InfoRenderer"))? });
    v_canAdd = { let t = not(&V::Bool(truthy(&v_readOnly))); if truthy(&t) { not(&V::Bool(truthy(&v_notAddable))) } else { t } };
    v_port_25 = adapters::port("@mui/material/FormControl.value.FormControl", &[], "")?;
    v_t_26 = not(&V::Bool(truthy(&v_valid)));
    v_port_27 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], "schema.getIn")?;
    if truthy(&not(&V::Bool(truthy(&v_port_27)))) {
        v_port_28 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_port_29 = adapters::port("@mui/material/FormLabel.value.FormLabel", &[], "")?;
        v_port_30 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_31 = adapters::port("framework.element", &[v_port_29.clone(), obj(vec![("component", crate::lit!("legend"))]), v_port_30.clone()], "")?;
        v_port_32 = adapters::port("framework.element", &[v_port_28.clone(), V::Null, v_port_31.clone()], "")?;
        v_t_33 = v_port_32.clone();
    } else {
        v_t_33 = V::Null;
    }
    v_t_36 = v_InfoRenderer.clone();
    if truthy(&V::Bool(truthy(&v_t_36))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_35 = V::Undef;
        } else {
            v_port_34 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("info")], "schema?.get")?;
            v_opt_35 = v_port_34.clone();
        }
        v_t_36 = v_opt_35.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_36))) {
        v_port_37 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_port_38 = adapters::port("framework.element", &[v_InfoRenderer.clone(), obj(vec![("schema", v_schema.clone()), ("variant", crate::lit!("preview")), ("openAs", crate::lit!("embed")), ("storeKeys", v_storeKeys.clone()), ("valid", v_valid.clone()), ("errors", v_errors.clone())])], "")?;
        v_port_39 = adapters::port("framework.element", &[v_port_37.clone(), V::Null, v_port_38.clone()], "")?;
        v_t_40 = v_port_39.clone();
    } else {
        v_t_40 = V::Undef;
    }
    if truthy(&V::Bool(truthy(&v_listSize))) {
        v_port_41 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_port_42 = adapters::port("js.Array", &[(if truthy(&V::Bool(truthy(&v_listSize))) { v_listSize.clone() } else { n(0.0_f64) })], "Array")?;
        v_port_43 = adapters::port("js.Array.from", &[v_port_42.clone()], "Array.from")?;
        if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_port_43), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_port_43, &crate::lit!("map"))?), &crate::lit!("function")))) } else { t } }) {
            v_port_46 = adapters::port("js.new.TypeError", &[crate::lit!("Array.from(Array(listSize || 0)).map is not a function")], "")?;
            return Err(v_port_46.clone());
        } else {
            v_acc_45 = arr(vec![]);
            v_i_44 = n(1.0_f64);
            while truthy(&compare("le", &v_i_44, &count(&coalesce(&v_port_43, &arr(vec![])))?)?) {
                v__itemVal = at(&v_port_43, &v_i_44)?;
                v_i = (match (&v_i_44,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_i_44, &n(1.0_f64))? });
                v_value_47 = p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItem_value(&[], &[])?;
                v_port_48 = adapters::port("framework.element", &[v_value_47.clone(), obj(vec![("key", v_i.clone()), ("index", v_i.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone()), ("btnSize", v_btnSize.clone()), ("notDeletable", v_notDeletable.clone()), ("readOnly", v_readOnly.clone()), ("required", v_required.clone()), ("onChange", v_onChange.clone())])], "")?;
                v_acc_45 = append(&v_acc_45, &[v_port_48.clone()])?;
                v_i_44 = add(&v_i_44, &n(1.0_f64))?;
            }
            v_port_49 = adapters::port("framework.element", &[v_port_41.clone(), obj(vec![("display", crate::lit!("flex")), ("flexDirection", crate::lit!("column")), ("rowGap", n(2.0_f64))]), v_acc_45.clone()], "")?;
            v_t_50 = v_port_49.clone();
        }
    } else {
        v_t_50 = V::Null;
    }
    v_t_51 = (if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? });
    if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_t_51))) { v_t_51.clone() } else { v_canAdd.clone() })))) {
        v_port_52 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        if truthy(&V::Bool(truthy(&v_canAdd))) {
            v_prop_53 = proc_value(p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner_lambda_135, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
            v_port_54 = adapters::port("@mui/icons-material/Add.value.Add", &[], "")?;
            v_port_55 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("tableActionLabels")], "schema.get")?;
            v_port_56 = adapters::port("immutable.Map", &[obj(vec![("actionLabels", v_port_55.clone())])], "Map")?;
            v_port_57 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.add-entry")), ("context", v_port_56.clone())])], "")?;
            v_port_58 = adapters::port("framework.element", &[declared_value(proc_value(p_ListButton_ListButton, vec![], "ListButton"), p_ListButton_ListButton as ProcFn), obj(vec![("onClick", v_prop_53.clone()), ("btnSize", v_btnSize.clone()), ("btnVariant", v_btnVariant.clone()), ("btnColor", v_btnColor.clone()), ("showLabel", v_btnAddShowLabel.clone()), ("style", v_btnAddStyle.clone()), ("Icon", v_port_54.clone()), ("title", v_port_57.clone())])], "")?;
            v_t_59 = v_port_58.clone();
        } else {
            v_t_59 = V::Null;
        }
        v_port_60 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
        v_port_61 = adapters::port("framework.element", &[v_port_52.clone(), V::Null, v_t_59.clone(), v_port_60.clone()], "")?;
        v_t_62 = v_port_61.clone();
    } else {
        v_t_62 = V::Null;
    }
    v_port_63 = adapters::port("framework.element", &[v_port_25.clone(), obj(vec![("required", v_required.clone()), ("error", (if truthy(&v_t_26) { v_showValidity.clone() } else { v_t_26.clone() })), ("component", crate::lit!("fieldset")), ("sx", obj(vec![("width", crate::lit!("100%")), ("display", crate::lit!("flex")), ("flexDirection", crate::lit!("column")), ("rowGap", n(1.0_f64))]))]), v_t_33.clone(), v_t_40.clone(), v_t_50.clone(), v_t_62.clone()], "")?;
    return Ok(v_port_63.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SimpleListBase (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/SimpleList/SimpleList.tsx:165#SimpleListBase (made once)
pub fn p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListBase_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_material_src_Widgets_SimpleList_SimpleList_SimpleListBase_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Widgets_SimpleList_SimpleList_SimpleListBase_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner, vec![], "SimpleListInner"), p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("ds_material_src_Widgets_SimpleList_SimpleList_SimpleListBase_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Widgets_SimpleList_SimpleList_SimpleListBase_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SimpleListWrapper (packages/ds-material/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/SimpleList/SimpleList.tsx:167#SimpleListWrapper
pub fn p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListWrapper(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_internalValue: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("internalValue"))?;
    v_internalValue = v_part_3.clone();
    v_port_4 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("value"), crate::lit!("internalValue")])], "")?;
    v_props = v_port_4.clone();
    v_value_5 = p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListBase_value(&[], &[])?;
    v_port_6 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
    if truthy(&V::Bool(truthy(&v_port_6))) {
        v_port_7 = adapters::port("immutable.size", &[v_value.clone()], "")?;
        v_t_8 = v_port_7.clone();
    } else {
        v_t_8 = n(0.0_f64);
    }
    v_port_9 = adapters::port("framework.element", &[v_value_5.clone(), merge_maps(&arr(vec![v_props.clone(), obj(vec![("listSize", v_t_8.clone())])]))?], "")?;
    return Ok(v_port_9.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SimpleList (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/SimpleList/SimpleList.tsx:180#SimpleList (made once)
pub fn p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleList_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_material_src_Widgets_SimpleList_SimpleList_SimpleList_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Widgets_SimpleList_SimpleList_SimpleList_value"))?);
    } else {
        v_r_1 = p_extractValue_extractValue(&[], &[declared_value(proc_value(p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListWrapper, vec![], "SimpleListWrapper"), p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListWrapper as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("ds_material_src_Widgets_SimpleList_SimpleList_SimpleList_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Widgets_SimpleList_SimpleList_SimpleList_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Table (packages/ds-material/src/Widgets/Table/Table.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Table/Table.tsx:12#Table
pub fn p_Table_Table(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_value_1 = p_Table_TableRowRendererMemo_value(&[], &[])?;
    v_value_2 = p_TableFooter_TableFooter_value(&[], &[])?;
    v_value_3 = p_Table_TableHeaderMemo_value(&[], &[])?;
    v_port_4 = adapters::port("immutable.getIn", &[member(v_props, &crate::lit!("schema"))?, arr(vec![crate::lit!("view"), crate::lit!("rowsPerPage")])], "props.schema.getIn")?;
    v_t_6 = v_port_4.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_6)))) {
        v_value_5 = p_Table_rowsPerPageDefault_value(&[], &[])?;
        v_t_6 = v_value_5.clone();
    }
    v_port_7 = adapters::port("immutable.getIn", &[member(v_props, &crate::lit!("schema"))?, arr(vec![crate::lit!("view"), crate::lit!("rowsShowAll")])], "props.schema.getIn")?;
    v_port_8 = adapters::port("framework.element", &[declared_value(proc_value(p_TableRenderer_TableRendererExtractor, vec![], "TableRendererExtractor"), p_TableRenderer_TableRendererExtractor as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("TableRowRenderer", v_value_1.clone()), ("TableFooter", v_value_2.clone()), ("TableHeader", v_value_3.clone()), ("rowsPerPage", v_t_6.clone()), ("rowsShowAll", v_port_7.clone())])]))?], "")?;
    return Ok(v_port_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableAdvancedBase (packages/ds-material/src/Widgets/TableAdvanced/TableAdvanced.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TableAdvanced/TableAdvanced.tsx:7#TableAdvancedBase
pub fn p_TableAdvanced_TableAdvancedBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_check_5: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_readOnly: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("showValidity"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_port_4 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("showValidity"), crate::lit!("schema")])], "")?;
    v_props = v_port_4.clone();
    v_check_5 = destructure(&v_props, &crate::lit!("storeKeys"), &crate::lit!("props"))?;
    v_part_6 = member(&v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_6.clone();
    v_called_7 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], false, false, "schema.get")?;
    v_readOnly = v_called_7.clone();
    v_port_8 = adapters::port("framework.fragment", &[], "")?;
    v_called_9 = method_call(&v_storeKeys, &crate::lit!("push"), &[crate::lit!("data")], false, false, "storeKeys.push")?;
    v_called_10 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("properties"), crate::lit!("data")])], false, false, "schema.getIn")?;
    v_port_11 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("showValidity", v_showValidity.clone()), ("storeKeys", v_called_9.clone()), ("schema", v_called_10.clone()), ("parentSchema", v_schema.clone()), ("readOnly", v_readOnly.clone()), ("noGrid", V::Bool(true))])], "")?;
    v_port_12 = adapters::port("framework.element", &[v_port_8.clone(), V::Null, v_port_11.clone()], "")?;
    return Ok(v_port_12.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableAdvanced (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TableAdvanced/TableAdvanced.tsx:26#TableAdvanced (made once)
pub fn p_TableAdvanced_TableAdvanced_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("TableAdvanced_TableAdvanced_value"))?) {
        return Ok(property(&v_app, &crate::lit!("TableAdvanced_TableAdvanced_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_TableAdvanced_TableAdvancedBase, vec![], "TableAdvancedBase"), p_TableAdvanced_TableAdvancedBase as ProcFn)])?;
        v_r_2 = p_extractValue_extractValue(&[], &[v_r_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("TableAdvanced_TableAdvanced_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("TableAdvanced_TableAdvanced_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StringRenderer (packages/ds-material/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextField/TextField.tsx:46#StringRenderer
pub fn p_ds_material_src_Widgets_TextField_TextField_StringRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_multiline: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_minRows: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_maxRows: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_style: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_onClick: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_onFocus: V = V::Undef;
    let mut v_part_18: V = V::Undef;
    let mut v_onBlur: V = V::Undef;
    let mut v_part_19: V = V::Undef;
    let mut v_onKeyUp: V = V::Undef;
    let mut v_part_20: V = V::Undef;
    let mut v_onKeyDown: V = V::Undef;
    let mut v_part_21: V = V::Undef;
    let mut v_onKeyPress: V = V::Undef;
    let mut v_part_22: V = V::Undef;
    let mut v_inputProps: V = V::Undef;
    let mut v_part_23: V = V::Undef;
    let mut v_InputProps: V = V::Undef;
    let mut v_part_24: V = V::Undef;
    let mut v_customInputRef: V = V::Undef;
    let mut v_part_25: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_t_28: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_inputRef: V = V::Undef;
    let mut v_called_29: V = V::Undef;
    let mut v_format: V = V::Undef;
    let mut v_r_30: V = V::Undef;
    let mut v_inputPropsFromSchema: V = V::Undef;
    let mut v_called_31: V = V::Undef;
    let mut v_hideTitle: V = V::Undef;
    let mut v_InfoRenderer: V = V::Undef;
    let mut v_t_34: V = V::Undef;
    let mut v_opt_33: V = V::Undef;
    let mut v_called_32: V = V::Undef;
    let mut v_key_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_t_42: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_t_44: V = V::Undef;
    let mut v_called_45: V = V::Undef;
    let mut v_t_46: V = V::Undef;
    let mut v_called_47: V = V::Undef;
    let mut v_called_48: V = V::Undef;
    let mut v_called_49: V = V::Undef;
    let mut v_called_50: V = V::Undef;
    let mut v_prop_51: V = V::Undef;
    let mut v_prop_52: V = V::Undef;
    let mut v_called_53: V = V::Undef;
    let mut v_prop_54: V = V::Undef;
    let mut v_port_55: V = V::Undef;
    let mut v_port_56: V = V::Undef;
    let mut v_port_57: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("type"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("type"))?;
    v_type = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("multiline"))?;
    v_multiline = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("minRows"))?;
    v_minRows = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("maxRows"))?;
    v_maxRows = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_12.clone();
    v_part_13 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_13.clone();
    v_part_14 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_14.clone();
    v_part_15 = member(v_arg_0, &crate::lit!("style"))?;
    v_style = v_part_15.clone();
    v_part_16 = member(v_arg_0, &crate::lit!("onClick"))?;
    v_onClick = v_part_16.clone();
    v_part_17 = member(v_arg_0, &crate::lit!("onFocus"))?;
    v_onFocus = v_part_17.clone();
    v_part_18 = member(v_arg_0, &crate::lit!("onBlur"))?;
    v_onBlur = v_part_18.clone();
    v_part_19 = member(v_arg_0, &crate::lit!("onKeyUp"))?;
    v_onKeyUp = v_part_19.clone();
    v_part_20 = member(v_arg_0, &crate::lit!("onKeyDown"))?;
    v_onKeyDown = v_part_20.clone();
    v_part_21 = member(v_arg_0, &crate::lit!("onKeyPress"))?;
    v_onKeyPress = v_part_21.clone();
    v_part_22 = member(v_arg_0, &crate::lit!("inputProps"))?;
    if truthy(&is_undefined(&v_part_22)) {
        v_part_22 = obj(vec![]);
    }
    v_inputProps = v_part_22.clone();
    v_part_23 = member(v_arg_0, &crate::lit!("InputProps"))?;
    if truthy(&is_undefined(&v_part_23)) {
        v_part_23 = obj(vec![]);
    }
    v_InputProps = v_part_23.clone();
    v_part_24 = member(v_arg_0, &crate::lit!("inputRef"))?;
    v_customInputRef = v_part_24.clone();
    v_part_25 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_25.clone();
    v_port_26 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_26.clone();
    v_t_28 = v_customInputRef.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_28)))) {
        v_port_27 = adapters::port("react.useRef", &[V::Null], "React.useRef")?;
        v_t_28 = v_port_27.clone();
    }
    v_inputRef = v_t_28.clone();
    v_called_29 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?;
    v_format = v_called_29.clone();
    v_r_30 = p_schemaRulesToNative_schemaRulesToNative(&[], &[v_schema.clone()])?;
    v_inputPropsFromSchema = v_r_30.clone();
    v_called_31 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], false, false, "schema.getIn")?;
    v_hideTitle = v_called_31.clone();
    v_InfoRenderer = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("InfoRenderer"))? });
    v_t_34 = v_InfoRenderer.clone();
    if truthy(&V::Bool(truthy(&v_t_34))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_33 = V::Undef;
        } else {
            v_called_32 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("info")], true, false, "schema?.get")?;
            v_opt_33 = v_called_32.clone();
        }
        v_t_34 = v_opt_33.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_34))) {
        v_key_35 = crate::lit!("endAdornment");
        v_port_36 = adapters::port("@mui/material/InputAdornment.value.InputAdornment", &[], "")?;
        v_port_37 = adapters::port("framework.element", &[v_InfoRenderer.clone(), obj(vec![("schema", v_schema.clone()), ("variant", crate::lit!("icon")), ("openAs", crate::lit!("modal")), ("storeKeys", v_storeKeys.clone()), ("valid", v_valid.clone()), ("errors", v_errors.clone())])], "")?;
        v_port_38 = adapters::port("framework.element", &[v_port_36.clone(), obj(vec![("position", crate::lit!("end"))]), v_port_37.clone()], "")?;
        let _ = put(&v_InputProps, &v_key_35, v_port_38.clone()).map(|_| V::Null)?;
    }
    v_port_39 = adapters::port("react.value.Fragment", &[], "")?;
    v_port_40 = adapters::port("@mui/material/TextField.value.TextField", &[], "")?;
    if truthy(&V::Bool(truthy(&v_hideTitle))) {
        v_t_42 = V::Undef;
    } else {
        v_port_41 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_t_42 = v_port_41.clone();
    }
    if truthy(&V::Bool(truthy(&v_hideTitle))) {
        v_port_43 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_t_44 = v_port_43.clone();
    } else {
        v_t_44 = V::Undef;
    }
    v_called_45 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], false, false, "schema.get")?;
    v_t_46 = not(&V::Bool(truthy(&v_valid)));
    v_called_47 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("variant")])], false, false, "schema.getIn")?;
    v_called_48 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("margin")])], false, false, "schema.getIn")?;
    v_called_49 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("dense")])], false, false, "schema.getIn")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_keysToName, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_keysToName) } }) {
        v_called_50 = V::Undef;
    } else {
        v_called_50 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_prop_51 = (if truthy(&V::Bool(truthy(&v_onKeyDown))) { v_onKeyDown.clone() } else { proc_value(p_ds_material_src_Widgets_TextField_TextField_StringRenderer_lambda_136, vec![v_schema.clone()], "") });
    v_prop_52 = proc_value(p_ds_material_src_Widgets_TextField_TextField_StringRenderer_lambda_137, vec![v_schema.clone(), v_onChange.clone(), v_storeKeys.clone(), v_required.clone()], "");
    v_called_53 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("shrink")])], false, false, "schema.getIn")?;
    v_prop_54 = (if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_inputProps))) { v_inputPropsFromSchema.clone() } else { v_inputProps.clone() })))) { merge_maps(&arr(vec![v_inputPropsFromSchema.clone(), v_inputProps.clone()]))? } else { (if truthy(&V::Bool(truthy(&v_inputProps))) { v_inputProps.clone() } else { v_inputPropsFromSchema.clone() }) });
    v_port_55 = adapters::port("framework.element", &[v_port_40.clone(), obj(vec![("label", v_t_42.clone()), ("aria-label", v_t_44.clone()), ("type", (if truthy(&V::Bool(truthy(&v_format))) { v_format.clone() } else { (if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("string"))); if truthy(&t) { V::Bool(strict_eq(&v_type, &crate::lit!("number"))) } else { t } }) { crate::lit!("text") } else { v_type.clone() }) })), ("disabled", v_called_45.clone()), ("multiline", v_multiline.clone()), ("required", v_required.clone()), ("error", (if truthy(&v_t_46) { v_showValidity.clone() } else { v_t_46.clone() })), ("minRows", v_minRows.clone()), ("maxRows", v_maxRows.clone()), ("inputRef", v_inputRef.clone()), ("fullWidth", V::Bool(true)), ("variant", v_called_47.clone()), ("margin", v_called_48.clone()), ("size", (if truthy(&V::Bool(truthy(&v_called_49))) { crate::lit!("small") } else { crate::lit!("medium") })), ("name", v_called_50.clone()), ("value", (if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("string"))); if truthy(&t) { t } else { V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("number"))) } }) { v_value.clone() } else { crate::lit!("") })), ("onClick", v_onClick.clone()), ("onFocus", v_onFocus.clone()), ("onBlur", v_onBlur.clone()), ("onKeyUp", v_onKeyUp.clone()), ("onKeyDown", v_prop_51.clone()), ("onKeyPress", v_onKeyPress.clone()), ("style", v_style.clone()), ("id", add(&crate::lit!("uis-"), &v_uid)?), ("onChange", v_prop_52.clone()), ("InputLabelProps", obj(vec![("shrink", v_called_53.clone())])), ("InputProps", v_InputProps.clone()), ("inputProps", v_prop_54.clone())])], "")?;
    v_port_56 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_57 = adapters::port("framework.element", &[v_port_39.clone(), V::Null, v_port_55.clone(), v_port_56.clone()], "")?;
    return Ok(v_port_57.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextRenderer (packages/ds-material/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextField/TextField.tsx:145#TextRenderer
pub fn p_ds_material_src_Widgets_TextField_TextField_TextRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?;
    v_props = v_port_3.clone();
    if truthy(&V::Bool(strict_eq(&type_of(&member(&v_props, &crate::lit!("minRows"))?), &crate::lit!("number")))) {
        v_t_5 = member(&v_props, &crate::lit!("minRows"))?;
    } else {
        v_called_4 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("rows")])], false, false, "schema.getIn")?;
        v_t_5 = v_called_4.clone();
    }
    if truthy(&V::Bool(strict_eq(&type_of(&member(&v_props, &crate::lit!("maxRows"))?), &crate::lit!("number")))) {
        v_t_7 = member(&v_props, &crate::lit!("maxRows"))?;
    } else {
        v_called_6 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("rowsMax")])], false, false, "schema.getIn")?;
        v_t_7 = v_called_6.clone();
    }
    v_port_8 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_material_src_Widgets_TextField_TextField_StringRenderer as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("schema", v_schema.clone()), ("minRows", v_t_5.clone()), ("maxRows", v_t_7.clone()), ("multiline", V::Bool(true))])]))?], "")?;
    return Ok(v_port_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberRenderer (packages/ds-material/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextField/TextField.tsx:161#NumberRenderer
pub fn p_ds_material_src_Widgets_TextField_TextField_NumberRenderer(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_inputPropsProps: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_steps: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_schemaType: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_inputProps: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    v_check_1 = destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("inputProps"))?;
    if truthy(&is_undefined(&v_part_3)) {
        v_part_3 = obj(vec![]);
    }
    v_inputPropsProps = v_part_3.clone();
    v_part_4 = member(v_props, &crate::lit!("steps"))?;
    if truthy(&is_undefined(&v_part_4)) {
        v_part_4 = crate::lit!("any");
    }
    v_steps = v_part_4.clone();
    v_called_5 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?;
    v_schemaType = v_called_5.clone();
    v_port_6 = adapters::port("react.useMemo", &[proc_value(p_ds_material_src_Widgets_TextField_TextField_NumberRenderer_lambda_138, vec![v_schemaType.clone(), v_inputPropsProps.clone(), v_steps.clone()], ""), arr(vec![v_inputPropsProps.clone(), v_steps.clone(), v_schemaType.clone()])], "React.useMemo")?;
    v_inputProps = v_port_6.clone();
    v_port_7 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_material_src_Widgets_TextField_TextField_StringRenderer as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("inputProps", v_inputProps.clone()), ("type", crate::lit!("number"))])]))?], "")?;
    return Ok(v_port_7.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StringRendererCell (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldCell/TextFieldCell.tsx:35#StringRendererCell
pub fn p_TextFieldCell_StringRendererCell(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_multiline: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_minRows: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_maxRows: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_style: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_onClick: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_onFocus: V = V::Undef;
    let mut v_part_18: V = V::Undef;
    let mut v_onBlur: V = V::Undef;
    let mut v_part_19: V = V::Undef;
    let mut v_onKeyUp: V = V::Undef;
    let mut v_part_20: V = V::Undef;
    let mut v_onKeyDown: V = V::Undef;
    let mut v_part_21: V = V::Undef;
    let mut v_onKeyPress: V = V::Undef;
    let mut v_part_22: V = V::Undef;
    let mut v_inputPropsProp: V = V::Undef;
    let mut v_part_23: V = V::Undef;
    let mut v_customInputRef: V = V::Undef;
    let mut v_part_24: V = V::Undef;
    let mut v_labelledBy: V = V::Undef;
    let mut v_part_25: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_t_28: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_inputRef: V = V::Undef;
    let mut v_called_29: V = V::Undef;
    let mut v_format: V = V::Undef;
    let mut v_currentRef: V = V::Undef;
    let mut v_r_30: V = V::Undef;
    let mut v_inputPropsFromSchema: V = V::Undef;
    let mut v_inputProps: V = V::Undef;
    let mut v_called_31: V = V::Undef;
    let mut v_r_32: V = V::Undef;
    let mut v_key_33: V = V::Undef;
    let mut v_key_34: V = V::Undef;
    let mut v_called_35: V = V::Undef;
    let mut v_schemaAlign: V = V::Undef;
    let mut v_t_36: V = V::Undef;
    let mut v_obj_37: V = V::Undef;
    let mut v_obj_38: V = V::Undef;
    let mut v_obj_39: V = V::Undef;
    let mut v_key_40: V = V::Undef;
    let mut v_obj_41: V = V::Undef;
    let mut v_called_42: V = V::Undef;
    let mut v_InfoRenderer: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_t_47: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_called_49: V = V::Undef;
    let mut v_t_50: V = V::Undef;
    let mut v_called_51: V = V::Undef;
    let mut v_called_52: V = V::Undef;
    let mut v_prop_53: V = V::Undef;
    let mut v_prop_54: V = V::Undef;
    let mut v_t_57: V = V::Undef;
    let mut v_opt_56: V = V::Undef;
    let mut v_called_55: V = V::Undef;
    let mut v_port_58: V = V::Undef;
    let mut v_t_59: V = V::Undef;
    let mut v_port_60: V = V::Undef;
    let mut v_port_61: V = V::Undef;
    let mut v_port_62: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("type"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("type"))?;
    v_type = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("multiline"))?;
    v_multiline = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("minRows"))?;
    v_minRows = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("maxRows"))?;
    v_maxRows = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_12.clone();
    v_part_13 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_13.clone();
    v_part_14 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_14.clone();
    v_part_15 = member(v_arg_0, &crate::lit!("style"))?;
    if truthy(&is_undefined(&v_part_15)) {
        v_part_15 = obj(vec![]);
    }
    v_style = v_part_15.clone();
    v_part_16 = member(v_arg_0, &crate::lit!("onClick"))?;
    v_onClick = v_part_16.clone();
    v_part_17 = member(v_arg_0, &crate::lit!("onFocus"))?;
    v_onFocus = v_part_17.clone();
    v_part_18 = member(v_arg_0, &crate::lit!("onBlur"))?;
    v_onBlur = v_part_18.clone();
    v_part_19 = member(v_arg_0, &crate::lit!("onKeyUp"))?;
    v_onKeyUp = v_part_19.clone();
    v_part_20 = member(v_arg_0, &crate::lit!("onKeyDown"))?;
    v_onKeyDown = v_part_20.clone();
    v_part_21 = member(v_arg_0, &crate::lit!("onKeyPress"))?;
    v_onKeyPress = v_part_21.clone();
    v_part_22 = member(v_arg_0, &crate::lit!("inputProps"))?;
    if truthy(&is_undefined(&v_part_22)) {
        v_part_22 = obj(vec![]);
    }
    v_inputPropsProp = v_part_22.clone();
    v_part_23 = member(v_arg_0, &crate::lit!("inputRef"))?;
    v_customInputRef = v_part_23.clone();
    v_part_24 = member(v_arg_0, &crate::lit!("labelledBy"))?;
    v_labelledBy = v_part_24.clone();
    v_part_25 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_25.clone();
    v_port_26 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_26.clone();
    v_t_28 = v_customInputRef.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_28)))) {
        v_port_27 = adapters::port("react.useRef", &[V::Null], "React.useRef")?;
        v_t_28 = v_port_27.clone();
    }
    v_inputRef = v_t_28.clone();
    v_called_29 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?;
    v_format = v_called_29.clone();
    v_currentRef = member(&v_inputRef, &crate::lit!("current"))?;
    v_r_30 = p_schemaRulesToNative_schemaRulesToNative(&[], &[v_schema.clone()])?;
    v_inputPropsFromSchema = v_r_30.clone();
    v_inputProps = merge_maps(&arr(vec![v_inputPropsProp.clone()]))?;
    v_called_31 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?;
    v_r_32 = p_schemaTypeIs_schemaTypeIs(&[], &[v_called_31.clone(), crate::lit!("number")])?;
    if truthy(&{ let t = V::Bool(truthy(&v_r_32)); if truthy(&t) { is_undefined(&member(&v_inputPropsFromSchema, &crate::lit!("step"))?) } else { t } }) {
    }
    if truthy(&V::Bool(strict_eq(&type_of(&v_labelledBy), &crate::lit!("string")))) {
        v_key_33 = crate::lit!("aria-labelledby");
        let _ = put(&v_inputProps, &v_key_33, v_labelledBy.clone()).map(|_| V::Null)?;
    } else {
        v_key_34 = crate::lit!("aria-labelledby");
        let _ = put(&v_inputProps, &v_key_34, add(&crate::lit!("uis-"), &v_uid)?).map(|_| V::Null)?;
    }
    if truthy(&not(&V::Bool(truthy(&member(&v_inputProps, &crate::lit!("style"))?)))) {
        let _ = put(&v_inputProps, &crate::lit!("style"), obj(vec![])).map(|_| V::Null)?;
    }
    v_called_35 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("align")])], false, false, "schema.getIn")?;
    v_schemaAlign = v_called_35.clone();
    v_t_36 = not(&V::Bool(truthy(&member(&member(&v_inputProps, &crate::lit!("style"))?, &crate::lit!("textAlign"))?)));
    if truthy(&{ let t = v_t_36.clone(); if truthy(&t) { V::Bool(truthy(&v_schemaAlign)) } else { t } }) {
        v_obj_37 = member(&v_inputProps, &crate::lit!("style"))?;
        let _ = put(&v_obj_37, &crate::lit!("textAlign"), v_schemaAlign.clone()).map(|_| V::Null)?;
    }
    if truthy(&V::Bool(strict_eq(&v_type, &crate::lit!("number")))) {
        if truthy(&not(&V::Bool(truthy(&member(&member(&v_inputProps, &crate::lit!("style"))?, &crate::lit!("textAlign"))?)))) {
            v_obj_38 = member(&v_inputProps, &crate::lit!("style"))?;
            let _ = put(&v_obj_38, &crate::lit!("textAlign"), crate::lit!("right")).map(|_| V::Null)?;
        }
        if truthy(&{ let t = V::Bool(strict_eq(&member(&member(&v_inputProps, &crate::lit!("style"))?, &crate::lit!("textAlign"))?, &crate::lit!("right"))); if truthy(&t) { not(&V::Bool(truthy(&member(&member(&v_inputProps, &crate::lit!("style"))?, &crate::lit!("MozAppearance"))?))) } else { t } }) {
            v_obj_39 = member(&v_inputProps, &crate::lit!("style"))?;
            v_key_40 = crate::lit!("MozAppearance");
            let _ = put(&v_obj_39, &v_key_40, crate::lit!("textfield")).map(|_| V::Null)?;
        }
    }
    if truthy(&is_undefined(&member(&member(&v_inputProps, &crate::lit!("style"))?, &crate::lit!("minWidth"))?)) {
        v_obj_41 = member(&v_inputProps, &crate::lit!("style"))?;
        v_called_42 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("minWidth")])], false, false, "schema.getIn")?;
        let _ = put(&v_obj_41, &crate::lit!("minWidth"), (if truthy(&V::Bool(truthy(&v_called_42))) { v_called_42.clone() } else { crate::lit!("40px") })).map(|_| V::Null)?;
    }
    v_InfoRenderer = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("InfoRenderer"))? });
    v_port_43 = adapters::port("framework.fragment", &[], "")?;
    if truthy(&not(&V::Bool(truthy(&v_labelledBy)))) {
        v_port_44 = adapters::port("@mui/utils/visuallyHidden.value.visuallyHidden", &[], "")?;
        v_port_45 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_46 = adapters::port("framework.element", &[crate::lit!("span"), obj(vec![("style", v_port_44.clone()), ("id", member(&v_inputProps, &crate::lit!("aria-labelledby"))?)]), v_port_45.clone()], "")?;
        v_t_47 = v_port_46.clone();
    } else {
        v_t_47 = V::Null;
    }
    v_port_48 = adapters::port("@mui/material/InputBase.value.InputBase", &[], "")?;
    v_called_49 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], false, false, "schema.get")?;
    v_t_50 = not(&V::Bool(truthy(&v_valid)));
    v_called_51 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("margin")])], false, false, "schema.getIn")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_keysToName, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_keysToName) } }) {
        v_called_52 = V::Undef;
    } else {
        v_called_52 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_prop_53 = proc_value(p_TextFieldCell_StringRendererCell_lambda_140, vec![v_schema.clone(), v_onChange.clone(), v_storeKeys.clone(), v_required.clone()], "");
    v_prop_54 = (if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_inputProps))) { v_inputPropsFromSchema.clone() } else { v_inputProps.clone() })))) { merge_maps(&arr(vec![v_inputPropsFromSchema.clone(), v_inputProps.clone()]))? } else { (if truthy(&V::Bool(truthy(&v_inputProps))) { v_inputProps.clone() } else { v_inputPropsFromSchema.clone() }) });
    v_t_57 = v_InfoRenderer.clone();
    if truthy(&V::Bool(truthy(&v_t_57))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_56 = V::Undef;
        } else {
            v_called_55 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("info")], true, false, "schema?.get")?;
            v_opt_56 = v_called_55.clone();
        }
        v_t_57 = v_opt_56.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_57))) {
        v_port_58 = adapters::port("framework.element", &[v_InfoRenderer.clone(), obj(vec![("schema", v_schema.clone()), ("variant", crate::lit!("icon")), ("openAs", crate::lit!("modal")), ("storeKeys", v_storeKeys.clone()), ("valid", v_valid.clone()), ("errors", v_errors.clone())])], "")?;
        v_t_59 = v_port_58.clone();
    } else {
        v_t_59 = V::Undef;
    }
    v_port_60 = adapters::port("framework.element", &[v_port_48.clone(), obj(vec![("type", (if truthy(&V::Bool(truthy(&v_format))) { v_format.clone() } else { v_type.clone() })), ("disabled", v_called_49.clone()), ("multiline", v_multiline.clone()), ("required", v_required.clone()), ("error", (if truthy(&v_t_50) { v_showValidity.clone() } else { v_t_50.clone() })), ("inputRef", v_inputRef.clone()), ("minRows", v_minRows.clone()), ("maxRows", v_maxRows.clone()), ("fullWidth", V::Bool(true)), ("margin", v_called_51.clone()), ("name", v_called_52.clone()), ("value", (if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("string"))); if truthy(&t) { t } else { V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("number"))) } }) { v_value.clone() } else { crate::lit!("") })), ("onClick", v_onClick.clone()), ("onFocus", v_onFocus.clone()), ("onBlur", v_onBlur.clone()), ("onKeyUp", v_onKeyUp.clone()), ("onKeyDown", (if truthy(&V::Bool(truthy(&v_onKeyDown))) { v_onKeyDown.clone() } else { proc_value(p_TextFieldCell_StringRendererCell_lambda_139, vec![v_schema.clone()], "") })), ("onKeyPress", v_onKeyPress.clone()), ("style", v_style.clone()), ("onChange", v_prop_53.clone()), ("inputProps", v_prop_54.clone()), ("endAdornment", v_t_59.clone())])], "")?;
    v_port_61 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone()), ("browserError", (if truthy(&V::Bool(truthy(&v_currentRef))) { member(&v_currentRef, &crate::lit!("validationMessage"))? } else { crate::lit!("") }))])], "")?;
    v_port_62 = adapters::port("framework.element", &[v_port_43.clone(), V::Null, v_t_47.clone(), v_port_60.clone(), v_port_61.clone()], "")?;
    return Ok(v_port_62.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextRendererCell (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldCell/TextFieldCell.tsx:162#TextRendererCell
pub fn p_TextFieldCell_TextRendererCell(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?;
    v_props = v_port_3.clone();
    if truthy(&V::Bool(strict_eq(&type_of(&member(&v_props, &crate::lit!("minRows"))?), &crate::lit!("number")))) {
        v_t_5 = member(&v_props, &crate::lit!("minRows"))?;
    } else {
        v_called_4 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("rows")])], false, false, "schema.getIn")?;
        v_t_5 = v_called_4.clone();
    }
    if truthy(&V::Bool(strict_eq(&type_of(&member(&v_props, &crate::lit!("maxRows"))?), &crate::lit!("number")))) {
        v_t_7 = member(&v_props, &crate::lit!("maxRows"))?;
    } else {
        v_called_6 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("rowsMax")])], false, false, "schema.getIn")?;
        v_t_7 = v_called_6.clone();
    }
    v_port_8 = adapters::port("framework.element", &[declared_value(proc_value(p_TextFieldCell_StringRendererCell, vec![], "StringRendererCell"), p_TextFieldCell_StringRendererCell as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("schema", v_schema.clone()), ("minRows", v_t_5.clone()), ("maxRows", v_t_7.clone()), ("multiline", V::Bool(true))])]))?], "")?;
    return Ok(v_port_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberRendererCell (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldCell/TextFieldCell.tsx:178#NumberRendererCell
pub fn p_TextFieldCell_NumberRendererCell(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("framework.element", &[declared_value(proc_value(p_TextFieldCell_StringRendererCell, vec![], "StringRendererCell"), p_TextFieldCell_StringRendererCell as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("type", crate::lit!("number"))])]))?], "")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StringRendererDebounced (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldDebounced/TextFieldDebounced.tsx:24#StringRendererDebounced
pub fn p_TextFieldDebounced_StringRendererDebounced(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_multiline: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_minRows: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_maxRows: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_style: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_onClick: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_onFocus: V = V::Undef;
    let mut v_part_18: V = V::Undef;
    let mut v_onBlur: V = V::Undef;
    let mut v_part_19: V = V::Undef;
    let mut v_onKeyUp: V = V::Undef;
    let mut v_part_20: V = V::Undef;
    let mut v_onKeyDown: V = V::Undef;
    let mut v_part_21: V = V::Undef;
    let mut v_onKeyPress: V = V::Undef;
    let mut v_part_22: V = V::Undef;
    let mut v_inputProps: V = V::Undef;
    let mut v_part_23: V = V::Undef;
    let mut v_InputProps: V = V::Undef;
    let mut v_part_24: V = V::Undef;
    let mut v_customInputRef: V = V::Undef;
    let mut v_part_25: V = V::Undef;
    let mut v_debounceTime: V = V::Undef;
    let mut v_part_26: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_t_29: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_inputRef: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_setter: V = V::Undef;
    let mut v_r_31: V = V::Undef;
    let mut v_check_32: V = V::Undef;
    let mut v_part_33: V = V::Undef;
    let mut v_bounceVal: V = V::Undef;
    let mut v_part_34: V = V::Undef;
    let mut v_setBounceVal: V = V::Undef;
    let mut v_part_35: V = V::Undef;
    let mut v_bubbleBounce: V = V::Undef;
    let mut v_called_36: V = V::Undef;
    let mut v_format: V = V::Undef;
    let mut v_r_37: V = V::Undef;
    let mut v_inputPropsFromSchema: V = V::Undef;
    let mut v_called_38: V = V::Undef;
    let mut v_hideTitle: V = V::Undef;
    let mut v_InfoRenderer: V = V::Undef;
    let mut v_t_41: V = V::Undef;
    let mut v_opt_40: V = V::Undef;
    let mut v_called_39: V = V::Undef;
    let mut v_key_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_t_49: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_t_51: V = V::Undef;
    let mut v_called_52: V = V::Undef;
    let mut v_t_53: V = V::Undef;
    let mut v_called_54: V = V::Undef;
    let mut v_called_55: V = V::Undef;
    let mut v_called_56: V = V::Undef;
    let mut v_called_57: V = V::Undef;
    let mut v_prop_58: V = V::Undef;
    let mut v_prop_59: V = V::Undef;
    let mut v_called_60: V = V::Undef;
    let mut v_prop_61: V = V::Undef;
    let mut v_port_62: V = V::Undef;
    let mut v_port_63: V = V::Undef;
    let mut v_port_64: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("type"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("type"))?;
    v_type = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("multiline"))?;
    v_multiline = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("minRows"))?;
    v_minRows = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("maxRows"))?;
    v_maxRows = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_12.clone();
    v_part_13 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_13.clone();
    v_part_14 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_14.clone();
    v_part_15 = member(v_arg_0, &crate::lit!("style"))?;
    v_style = v_part_15.clone();
    v_part_16 = member(v_arg_0, &crate::lit!("onClick"))?;
    v_onClick = v_part_16.clone();
    v_part_17 = member(v_arg_0, &crate::lit!("onFocus"))?;
    v_onFocus = v_part_17.clone();
    v_part_18 = member(v_arg_0, &crate::lit!("onBlur"))?;
    v_onBlur = v_part_18.clone();
    v_part_19 = member(v_arg_0, &crate::lit!("onKeyUp"))?;
    v_onKeyUp = v_part_19.clone();
    v_part_20 = member(v_arg_0, &crate::lit!("onKeyDown"))?;
    v_onKeyDown = v_part_20.clone();
    v_part_21 = member(v_arg_0, &crate::lit!("onKeyPress"))?;
    v_onKeyPress = v_part_21.clone();
    v_part_22 = member(v_arg_0, &crate::lit!("inputProps"))?;
    if truthy(&is_undefined(&v_part_22)) {
        v_part_22 = obj(vec![]);
    }
    v_inputProps = v_part_22.clone();
    v_part_23 = member(v_arg_0, &crate::lit!("InputProps"))?;
    if truthy(&is_undefined(&v_part_23)) {
        v_part_23 = obj(vec![]);
    }
    v_InputProps = v_part_23.clone();
    v_part_24 = member(v_arg_0, &crate::lit!("inputRef"))?;
    v_customInputRef = v_part_24.clone();
    v_part_25 = member(v_arg_0, &crate::lit!("debounceTime"))?;
    if truthy(&is_undefined(&v_part_25)) {
        v_part_25 = n(340.0_f64);
    }
    v_debounceTime = v_part_25.clone();
    v_part_26 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_26.clone();
    v_port_27 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_27.clone();
    v_t_29 = v_customInputRef.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_29)))) {
        v_port_28 = adapters::port("react.useRef", &[V::Null], "React.useRef")?;
        v_t_29 = v_port_28.clone();
    }
    v_inputRef = v_t_29.clone();
    v_port_30 = adapters::port("react.useCallback", &[proc_value(p_TextFieldDebounced_StringRendererDebounced_lambda_141, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""), arr(vec![v_storeKeys.clone(), v_onChange.clone(), v_schema.clone(), v_required.clone()])], "React.useCallback")?;
    v_setter = v_port_30.clone();
    v_r_31 = p_useDebounceValue_useDebounceValue(&[], &[v_value.clone(), v_debounceTime.clone(), v_setter.clone()])?;
    v_check_32 = destructure(&v_r_31, &crate::lit!("bounceVal"), &V::Null)?;
    v_part_33 = member(&v_r_31, &crate::lit!("bounceVal"))?;
    v_bounceVal = v_part_33.clone();
    v_part_34 = member(&v_r_31, &crate::lit!("setBounceVal"))?;
    v_setBounceVal = v_part_34.clone();
    v_part_35 = member(&v_r_31, &crate::lit!("bubbleBounce"))?;
    v_bubbleBounce = v_part_35.clone();
    v_called_36 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?;
    v_format = v_called_36.clone();
    v_r_37 = p_schemaRulesToNative_schemaRulesToNative(&[], &[v_schema.clone()])?;
    v_inputPropsFromSchema = v_r_37.clone();
    v_called_38 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], false, false, "schema.getIn")?;
    v_hideTitle = v_called_38.clone();
    v_InfoRenderer = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("InfoRenderer"))? });
    v_t_41 = v_InfoRenderer.clone();
    if truthy(&V::Bool(truthy(&v_t_41))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_40 = V::Undef;
        } else {
            v_called_39 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("info")], true, false, "schema?.get")?;
            v_opt_40 = v_called_39.clone();
        }
        v_t_41 = v_opt_40.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_41))) {
        v_key_42 = crate::lit!("endAdornment");
        v_port_43 = adapters::port("@mui/material/InputAdornment.value.InputAdornment", &[], "")?;
        v_port_44 = adapters::port("framework.element", &[v_InfoRenderer.clone(), obj(vec![("schema", v_schema.clone()), ("variant", crate::lit!("icon")), ("openAs", crate::lit!("modal")), ("storeKeys", v_storeKeys.clone()), ("valid", v_valid.clone()), ("errors", v_errors.clone())])], "")?;
        v_port_45 = adapters::port("framework.element", &[v_port_43.clone(), obj(vec![("position", crate::lit!("end"))]), v_port_44.clone()], "")?;
        let _ = put(&v_InputProps, &v_key_42, v_port_45.clone()).map(|_| V::Null)?;
    }
    v_port_46 = adapters::port("react.value.Fragment", &[], "")?;
    v_port_47 = adapters::port("@mui/material/TextField.value.TextField", &[], "")?;
    if truthy(&V::Bool(truthy(&v_hideTitle))) {
        v_t_49 = V::Undef;
    } else {
        v_port_48 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_t_49 = v_port_48.clone();
    }
    if truthy(&V::Bool(truthy(&v_hideTitle))) {
        v_port_50 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_t_51 = v_port_50.clone();
    } else {
        v_t_51 = V::Undef;
    }
    v_called_52 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], false, false, "schema.get")?;
    v_t_53 = not(&V::Bool(truthy(&v_valid)));
    v_called_54 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("variant")])], false, false, "schema.getIn")?;
    v_called_55 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("margin")])], false, false, "schema.getIn")?;
    v_called_56 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("dense")])], false, false, "schema.getIn")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_keysToName, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_keysToName) } }) {
        v_called_57 = V::Undef;
    } else {
        v_called_57 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_prop_58 = (if truthy(&V::Bool(truthy(&v_onBlur))) { v_onBlur.clone() } else { proc_value(p_TextFieldDebounced_StringRendererDebounced_lambda_142, vec![v_bubbleBounce.clone(), v_value.clone()], "") });
    v_prop_59 = (if truthy(&V::Bool(truthy(&v_onKeyDown))) { v_onKeyDown.clone() } else { proc_value(p_TextFieldDebounced_StringRendererDebounced_lambda_143, vec![v_schema.clone()], "") });
    v_called_60 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("shrink")])], false, false, "schema.getIn")?;
    v_prop_61 = (if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_inputProps))) { v_inputPropsFromSchema.clone() } else { v_inputProps.clone() })))) { merge_maps(&arr(vec![v_inputPropsFromSchema.clone(), v_inputProps.clone()]))? } else { (if truthy(&V::Bool(truthy(&v_inputProps))) { v_inputProps.clone() } else { v_inputPropsFromSchema.clone() }) });
    v_port_62 = adapters::port("framework.element", &[v_port_47.clone(), obj(vec![("label", v_t_49.clone()), ("aria-label", v_t_51.clone()), ("type", (if truthy(&V::Bool(truthy(&v_format))) { v_format.clone() } else { (if truthy(&{ let t = V::Bool(strict_eq(&type_of(&member(&v_bounceVal, &crate::lit!("value"))?), &crate::lit!("string"))); if truthy(&t) { V::Bool(strict_eq(&v_type, &crate::lit!("number"))) } else { t } }) { crate::lit!("text") } else { v_type.clone() }) })), ("disabled", v_called_52.clone()), ("multiline", v_multiline.clone()), ("required", v_required.clone()), ("error", (if truthy(&v_t_53) { v_showValidity.clone() } else { v_t_53.clone() })), ("minRows", v_minRows.clone()), ("maxRows", v_maxRows.clone()), ("inputRef", v_inputRef.clone()), ("fullWidth", V::Bool(true)), ("variant", v_called_54.clone()), ("margin", v_called_55.clone()), ("size", (if truthy(&V::Bool(truthy(&v_called_56))) { crate::lit!("small") } else { crate::lit!("medium") })), ("name", v_called_57.clone()), ("value", (if truthy(&{ let t = V::Bool(strict_eq(&type_of(&member(&v_bounceVal, &crate::lit!("value"))?), &crate::lit!("string"))); if truthy(&t) { t } else { V::Bool(strict_eq(&type_of(&member(&v_bounceVal, &crate::lit!("value"))?), &crate::lit!("number"))) } }) { member(&v_bounceVal, &crate::lit!("value"))? } else { crate::lit!("") })), ("onClick", v_onClick.clone()), ("onFocus", v_onFocus.clone()), ("onBlur", v_prop_58.clone()), ("onKeyUp", v_onKeyUp.clone()), ("onKeyDown", v_prop_59.clone()), ("onKeyPress", v_onKeyPress.clone()), ("id", add(&crate::lit!("uis-"), &v_uid)?), ("style", v_style.clone()), ("onChange", proc_value(p_TextFieldDebounced_StringRendererDebounced_lambda_144, vec![v_schema.clone(), v_setBounceVal.clone()], "")), ("InputLabelProps", obj(vec![("shrink", v_called_60.clone())])), ("InputProps", v_InputProps.clone()), ("inputProps", v_prop_61.clone())])], "")?;
    v_port_63 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_64 = adapters::port("framework.element", &[v_port_46.clone(), V::Null, v_port_62.clone(), v_port_63.clone()], "")?;
    return Ok(v_port_64.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextRendererDebounced (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldDebounced/TextFieldDebounced.tsx:132#TextRendererDebounced
pub fn p_TextFieldDebounced_TextRendererDebounced(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?;
    v_props = v_port_3.clone();
    if truthy(&V::Bool(strict_eq(&type_of(&member(&v_props, &crate::lit!("minRows"))?), &crate::lit!("number")))) {
        v_t_5 = member(&v_props, &crate::lit!("minRows"))?;
    } else {
        v_called_4 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("rows")])], false, false, "schema.getIn")?;
        v_t_5 = v_called_4.clone();
    }
    if truthy(&V::Bool(strict_eq(&type_of(&member(&v_props, &crate::lit!("maxRows"))?), &crate::lit!("number")))) {
        v_t_7 = member(&v_props, &crate::lit!("maxRows"))?;
    } else {
        v_called_6 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("rowsMax")])], false, false, "schema.getIn")?;
        v_t_7 = v_called_6.clone();
    }
    v_port_8 = adapters::port("framework.element", &[declared_value(proc_value(p_TextFieldDebounced_StringRendererDebounced, vec![], "StringRendererDebounced"), p_TextFieldDebounced_StringRendererDebounced as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("schema", v_schema.clone()), ("minRows", v_t_5.clone()), ("maxRows", v_t_7.clone()), ("multiline", V::Bool(true))])]))?], "")?;
    return Ok(v_port_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberRendererDebounced (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldDebounced/TextFieldDebounced.tsx:153#NumberRendererDebounced
pub fn p_TextFieldDebounced_NumberRendererDebounced(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_inputPropsProps: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_steps: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_schemaType: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_inputProps: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    v_check_1 = destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("inputProps"))?;
    if truthy(&is_undefined(&v_part_3)) {
        v_part_3 = obj(vec![]);
    }
    v_inputPropsProps = v_part_3.clone();
    v_part_4 = member(v_props, &crate::lit!("steps"))?;
    if truthy(&is_undefined(&v_part_4)) {
        v_part_4 = crate::lit!("any");
    }
    v_steps = v_part_4.clone();
    v_called_5 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?;
    v_schemaType = v_called_5.clone();
    v_port_6 = adapters::port("react.useMemo", &[proc_value(p_TextFieldDebounced_NumberRendererDebounced_lambda_145, vec![v_schemaType.clone(), v_inputPropsProps.clone(), v_steps.clone()], ""), arr(vec![v_inputPropsProps.clone(), v_steps.clone(), v_schemaType.clone()])], "React.useMemo")?;
    v_inputProps = v_port_6.clone();
    v_port_7 = adapters::port("framework.element", &[declared_value(proc_value(p_TextFieldDebounced_StringRendererDebounced, vec![], "StringRendererDebounced"), p_TextFieldDebounced_StringRendererDebounced as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("inputProps", v_inputProps.clone()), ("type", crate::lit!("number"))])]))?], "")?;
    return Ok(v_port_7.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StringIconRenderer (packages/ds-material/src/Widgets/TextFieldIcon/TextFieldIcon.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldIcon/TextFieldIcon.tsx:29#StringIconRenderer
pub fn p_TextFieldIcon_StringIconRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_InputProps: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?;
    v_props = v_port_3.clone();
    v_r_4 = p_TextFieldIcon_useComputeIcon(&[], &[v_schema.clone(), member(&v_props, &crate::lit!("InputProps"))?])?;
    v_InputProps = v_r_4.clone();
    v_port_5 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_material_src_Widgets_TextField_TextField_StringRenderer as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("schema", v_schema.clone()), ("InputProps", v_InputProps.clone())])]))?], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextIconRenderer (packages/ds-material/src/Widgets/TextFieldIcon/TextFieldIcon.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldIcon/TextFieldIcon.tsx:38#TextIconRenderer
pub fn p_TextFieldIcon_TextIconRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_InputProps: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?;
    v_props = v_port_3.clone();
    v_r_4 = p_TextFieldIcon_useComputeIcon(&[], &[v_schema.clone(), member(&v_props, &crate::lit!("InputProps"))?])?;
    v_InputProps = v_r_4.clone();
    v_port_5 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_TextRenderer, vec![], "TextRenderer"), p_ds_material_src_Widgets_TextField_TextField_TextRenderer as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("schema", v_schema.clone()), ("InputProps", v_InputProps.clone())])]))?], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberIconRenderer (packages/ds-material/src/Widgets/TextFieldIcon/TextFieldIcon.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldIcon/TextFieldIcon.tsx:47#NumberIconRenderer
pub fn p_TextFieldIcon_NumberIconRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_InputProps: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?;
    v_props = v_port_3.clone();
    v_r_4 = p_TextFieldIcon_useComputeIcon(&[], &[v_schema.clone(), member(&v_props, &crate::lit!("InputProps"))?])?;
    v_InputProps = v_r_4.clone();
    v_port_5 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), p_ds_material_src_Widgets_TextField_TextField_NumberRenderer as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("schema", v_schema.clone()), ("InputProps", v_InputProps.clone())])]))?], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetBooleanRead (packages/ds-material/src/WidgetsRead/WidgetBooleanRead/WidgetBooleanRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetBooleanRead/WidgetBooleanRead.tsx:18#WidgetBooleanRead
pub fn p_WidgetBooleanRead_WidgetBooleanRead(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_style: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_IconYes: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_IconNo: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_readDense: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_hideTitle: V = V::Undef;
    let mut v_InfoRenderer: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_opt_15: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_hasInfo: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_t_29: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_t_28: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("style"))?;
    v_style = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("IconYes"))?;
    v_IconYes = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("IconNo"))?;
    v_IconNo = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("readDense"))?;
    v_readDense = v_part_12.clone();
    v_called_13 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], false, false, "schema.getIn")?;
    v_hideTitle = V::Bool(truthy(&v_called_13));
    v_InfoRenderer = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("InfoRenderer"))? });
    v_t_16 = v_InfoRenderer.clone();
    if truthy(&V::Bool(truthy(&v_t_16))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_15 = V::Undef;
        } else {
            v_called_14 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("info")], true, false, "schema?.get")?;
            v_opt_15 = v_called_14.clone();
        }
        v_t_16 = v_opt_15.clone();
    }
    v_hasInfo = V::Bool(truthy(&v_t_16));
    v_port_17 = adapters::port("framework.fragment", &[], "")?;
    v_port_18 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_port_19 = adapters::port("framework.element", &[declared_value(proc_value(p_TitleBoxRead_TitleBoxRead, vec![], "TitleBoxRead"), p_TitleBoxRead_TitleBoxRead as ProcFn), obj(vec![("hideTitle", v_hideTitle.clone()), ("hasInfo", v_hasInfo.clone()), ("InfoRenderer", v_InfoRenderer.clone()), ("valid", v_valid.clone()), ("errors", v_errors.clone()), ("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_20 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
    if truthy(&V::Bool(truthy(&v_value))) {
        if truthy(&V::Bool(truthy(&v_IconYes))) {
            v_port_21 = adapters::port("framework.element", &[v_IconYes.clone(), obj(vec![("fontSize", crate::lit!("small"))])], "")?;
            v_t_24 = v_port_21.clone();
        } else {
            v_port_22 = adapters::port("@mui/icons-material/CheckCircle.value.IcYes", &[], "")?;
            v_port_23 = adapters::port("framework.element", &[v_port_22.clone(), obj(vec![("fontSize", crate::lit!("small"))])], "")?;
            v_t_24 = v_port_23.clone();
        }
        v_t_29 = v_t_24.clone();
    } else {
        if truthy(&V::Bool(truthy(&v_IconNo))) {
            v_port_25 = adapters::port("framework.element", &[v_IconNo.clone(), obj(vec![("fontSize", crate::lit!("small"))])], "")?;
            v_t_28 = v_port_25.clone();
        } else {
            v_port_26 = adapters::port("@mui/icons-material/CancelOutlined.value.IcNo", &[], "")?;
            v_port_27 = adapters::port("framework.element", &[v_port_26.clone(), obj(vec![("fontSize", crate::lit!("small"))])], "")?;
            v_t_28 = v_port_27.clone();
        }
        v_t_29 = v_t_28.clone();
    }
    v_port_30 = adapters::port("framework.element", &[v_port_20.clone(), obj(vec![("variant", (if truthy(&V::Bool(truthy(&v_readDense))) { crate::lit!("body2") } else { crate::lit!("body1") }))]), v_t_29.clone()], "")?;
    v_port_31 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_32 = adapters::port("framework.element", &[v_port_18.clone(), obj(vec![("style", v_style.clone())]), v_port_19.clone(), v_port_30.clone(), v_port_31.clone()], "")?;
    v_port_33 = adapters::port("framework.element", &[v_port_17.clone(), V::Null, v_port_32.clone()], "")?;
    return Ok(v_port_33.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetChipsReadBase (packages/ds-material/src/WidgetsRead/WidgetChipsRead/WidgetChipsRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetChipsRead/WidgetChipsRead.tsx:16#WidgetChipsReadBase
pub fn p_WidgetChipsRead_WidgetChipsReadBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_readDense: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_oneOfVal: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_hideTitle: V = V::Undef;
    let mut v_InfoRenderer: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_opt_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_hasInfo: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_currentValue: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_oneOfValues: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_opt_25: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_t_30: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("readDense"))?;
    v_readDense = v_part_9.clone();
    if truthy(&not(&V::Bool(truthy(&v_schema)))) {
        return Ok(V::Null);
    } else {
        v_port_10 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("oneOf")])], "schema.getIn")?;
        v_oneOfVal = v_port_10.clone();
        if truthy(&not(&V::Bool(truthy(&v_oneOfVal)))) {
            return Ok(V::Null);
        } else {
            v_port_11 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], "schema.getIn")?;
            v_hideTitle = v_port_11.clone();
            v_InfoRenderer = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("InfoRenderer"))? });
            v_t_14 = v_InfoRenderer.clone();
            if truthy(&V::Bool(truthy(&v_t_14))) {
                if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
                    v_opt_13 = V::Undef;
                } else {
                    v_port_12 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("info")], "schema?.get")?;
                    v_opt_13 = v_port_12.clone();
                }
                v_t_14 = v_opt_13.clone();
            }
            v_hasInfo = V::Bool(truthy(&v_t_14));
            if truthy(&not(&is_undefined(&v_value))) {
                v_t_19 = v_value.clone();
            } else {
                v_port_15 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("default")], "schema.get")?;
                v_port_16 = adapters::port("immutable.List", &[v_port_15.clone()], "List")?;
                v_t_18 = v_port_16.clone();
                if truthy(&not(&V::Bool(truthy(&v_t_18)))) {
                    v_port_17 = adapters::port("immutable.List", &[], "List")?;
                    v_t_18 = v_port_17.clone();
                }
                v_t_19 = v_t_18.clone();
            }
            v_currentValue = v_t_19.clone();
            v_port_20 = adapters::port("immutable.filter", &[v_oneOfVal.clone(), proc_value(p_WidgetChipsRead_WidgetChipsReadBase_lambda_146, vec![v_currentValue.clone()], "")], "")?;
            v_oneOfValues = v_port_20.clone();
            v_port_21 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
            v_port_22 = adapters::port("framework.element", &[declared_value(proc_value(p_TitleBoxRead_TitleBoxRead, vec![], "TitleBoxRead"), p_TitleBoxRead_TitleBoxRead as ProcFn), obj(vec![("hideTitle", v_hideTitle.clone()), ("hasInfo", v_hasInfo.clone()), ("InfoRenderer", v_InfoRenderer.clone()), ("valid", v_valid.clone()), ("errors", v_errors.clone()), ("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone())])], "")?;
            v_port_23 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
            if truthy(&{ let t = V::Bool(strict_eq(&v_oneOfValues, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_oneOfValues) } }) {
                v_opt_25 = V::Undef;
            } else {
                v_port_24 = adapters::port("immutable.size", &[v_oneOfValues.clone()], "")?;
                v_opt_25 = v_port_24.clone();
            }
            if truthy(&V::Bool(truthy(&v_opt_25))) {
                v_port_26 = adapters::port("immutable.map", &[v_oneOfValues.clone(), proc_value(p_WidgetChipsRead_WidgetChipsReadBase_lambda_147, vec![v_readDense.clone(), v_schema.clone()], "")], "oneOfValues.map")?;
                v_port_27 = adapters::port("immutable.valueSeq", &[v_port_26.clone()], "")?;
                v_t_30 = v_port_27.clone();
            } else {
                v_port_28 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
                v_port_29 = adapters::port("framework.element", &[v_port_28.clone(), obj(vec![("variant", (if truthy(&V::Bool(truthy(&v_readDense))) { crate::lit!("body2") } else { crate::lit!("body1") })), ("style", obj(vec![("opacity", n(0.65_f64))]))]), crate::lit!("-")], "")?;
                v_t_30 = v_port_29.clone();
            }
            v_port_31 = adapters::port("framework.element", &[v_port_23.clone(), obj(vec![("style", obj(vec![("display", crate::lit!("flex")), ("flexWrap", crate::lit!("wrap"))]))]), v_t_30.clone()], "")?;
            v_port_32 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
            v_port_33 = adapters::port("framework.element", &[v_port_21.clone(), V::Null, v_port_22.clone(), v_port_31.clone(), v_port_32.clone()], "")?;
            return Ok(v_port_33.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetChipsRead (made once)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetChipsRead/WidgetChipsRead.tsx:71#WidgetChipsRead (made once)
pub fn p_WidgetChipsRead_WidgetChipsRead_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("WidgetChipsRead_WidgetChipsRead_value"))?) {
        return Ok(property(&v_app, &crate::lit!("WidgetChipsRead_WidgetChipsRead_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_WidgetChipsRead_WidgetChipsReadBase, vec![], "WidgetChipsReadBase"), p_WidgetChipsRead_WidgetChipsReadBase as ProcFn)])?;
        v_r_2 = p_extractValue_extractValue(&[], &[v_r_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("WidgetChipsRead_WidgetChipsRead_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("WidgetChipsRead_WidgetChipsRead_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetOptionsRead (packages/ds-material/src/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx:79#WidgetOptionsRead
pub fn p_WidgetOptionsRead_WidgetOptionsRead(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_onClick: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_style: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_readDense: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_hideTitle: V = V::Undef;
    let mut v_InfoRenderer: V = V::Undef;
    let mut v_t_15: V = V::Undef;
    let mut v_opt_14: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_hasInfo: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_isMultiOption: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_r_20: V = V::Undef;
    let mut v_check_21: V = V::Undef;
    let mut v_part_22: V = V::Undef;
    let mut v_valueSchemas: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_value_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_t_29: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("onClick"))?;
    v_onClick = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("style"))?;
    v_style = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("readDense"))?;
    v_readDense = v_part_11.clone();
    v_port_12 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], "schema.getIn")?;
    v_hideTitle = v_port_12.clone();
    v_InfoRenderer = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("InfoRenderer"))? });
    v_t_15 = v_InfoRenderer.clone();
    if truthy(&V::Bool(truthy(&v_t_15))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_14 = V::Undef;
        } else {
            v_port_13 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("info")], "schema?.get")?;
            v_opt_14 = v_port_13.clone();
        }
        v_t_15 = v_opt_14.clone();
    }
    v_hasInfo = V::Bool(truthy(&v_t_15));
    v_port_16 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?;
    v_isMultiOption = V::Bool(truthy(&v_port_16));
    v_port_17 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?;
    if truthy(&V::Bool(truthy(&v_port_17))) {
        v_port_18 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?;
        v_t_19 = v_port_18.clone();
    } else {
        v_t_19 = v_schema.clone();
    }
    v_r_20 = p_useOptionsFromSchema_useOptionsFromSchema(&[], &[v_storeKeys.clone(), v_t_19.clone()])?;
    v_check_21 = destructure(&v_r_20, &crate::lit!("valueSchemas"), &V::Null)?;
    v_part_22 = member(&v_r_20, &crate::lit!("valueSchemas"))?;
    v_valueSchemas = v_part_22.clone();
    v_port_23 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_port_24 = adapters::port("framework.element", &[declared_value(proc_value(p_TitleBoxRead_TitleBoxRead, vec![], "TitleBoxRead"), p_TitleBoxRead_TitleBoxRead as ProcFn), obj(vec![("hideTitle", v_hideTitle.clone()), ("hasInfo", v_hasInfo.clone()), ("InfoRenderer", v_InfoRenderer.clone()), ("valid", v_valid.clone()), ("errors", v_errors.clone()), ("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_25 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    if truthy(&V::Bool(truthy(&v_isMultiOption))) {
        v_value_26 = p_WidgetOptionsRead_MultiOptionsItems_value(&[], &[])?;
        v_port_27 = adapters::port("framework.element", &[v_value_26.clone(), obj(vec![("valueSchemas", v_valueSchemas.clone()), ("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone()), ("dense", V::Bool(truthy(&v_readDense)))])], "")?;
        v_t_29 = v_port_27.clone();
    } else {
        v_port_28 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetOptionsRead_SingleOptionItem, vec![], "SingleOptionItem"), p_WidgetOptionsRead_SingleOptionItem as ProcFn), obj(vec![("valueSchemas", v_valueSchemas.clone()), ("storeKeys", v_storeKeys.clone()), ("dense", V::Bool(truthy(&v_readDense))), ("value", v_value.clone())])], "")?;
        v_t_29 = v_port_28.clone();
    }
    v_port_30 = adapters::port("framework.element", &[v_port_25.clone(), obj(vec![("style", obj(vec![("display", crate::lit!("flex")), ("flexWrap", crate::lit!("wrap"))]))]), v_t_29.clone()], "")?;
    v_port_31 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_32 = adapters::port("framework.element", &[v_port_23.clone(), obj(vec![("onClick", v_onClick.clone()), ("style", v_style.clone()), ("tabIndex", (if truthy(&V::Bool(truthy(&v_onClick))) { n(0.0_f64) } else { V::Undef }))]), v_port_24.clone(), v_port_30.clone(), v_port_31.clone()], "")?;
    return Ok(v_port_32.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StringRendererRead (packages/ds-material/src/WidgetsRead/WidgetTextFieldRead/WidgetTextFieldRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetTextFieldRead/WidgetTextFieldRead.tsx:20#StringRendererRead
pub fn p_WidgetTextFieldRead_StringRendererRead(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_multiline: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_style: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_onClick: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_readDense: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_hideTitle: V = V::Undef;
    let mut v_InfoRenderer: V = V::Undef;
    let mut v_lines: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_opt_15: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_hasInfo: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_called_20: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_t_29: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_t_27: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("multiline"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("multiline"))?;
    v_multiline = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("style"))?;
    v_style = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("onClick"))?;
    v_onClick = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("readDense"))?;
    v_readDense = v_part_12.clone();
    v_called_13 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], false, false, "schema.getIn")?;
    v_hideTitle = V::Bool(truthy(&v_called_13));
    v_InfoRenderer = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("InfoRenderer"))? });
    v_lines = (if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_multiline))) { V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("string"))) } else { v_multiline.clone() })))) { split(&v_value, &crate::lit!("\n"))? } else { arr(vec![]) });
    v_t_16 = v_InfoRenderer.clone();
    if truthy(&V::Bool(truthy(&v_t_16))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_15 = V::Undef;
        } else {
            v_called_14 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("info")], true, false, "schema?.get")?;
            v_opt_15 = v_called_14.clone();
        }
        v_t_16 = v_opt_15.clone();
    }
    v_hasInfo = V::Bool(truthy(&v_t_16));
    v_port_17 = adapters::port("framework.fragment", &[], "")?;
    v_port_18 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_port_19 = adapters::port("framework.element", &[declared_value(proc_value(p_TitleBoxRead_TitleBoxRead, vec![], "TitleBoxRead"), p_TitleBoxRead_TitleBoxRead as ProcFn), obj(vec![("hideTitle", v_hideTitle.clone()), ("hasInfo", v_hasInfo.clone()), ("InfoRenderer", v_InfoRenderer.clone()), ("valid", v_valid.clone()), ("errors", v_errors.clone()), ("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone())])], "")?;
    if truthy(&V::Bool(truthy(&v_multiline))) {
        if truthy(&V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("string")))) {
            v_called_20 = method_call(&v_lines, &crate::lit!("map"), &[proc_value(p_WidgetTextFieldRead_StringRendererRead_lambda_148, vec![v_lines.clone(), v_readDense.clone()], "")], false, false, "lines.map")?;
            v_t_24 = v_called_20.clone();
        } else {
            v_port_21 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
            v_port_22 = adapters::port("framework.element", &[crate::lit!("span"), obj(vec![("style", obj(vec![("opacity", n(0.65_f64))]))]), crate::lit!("-")], "")?;
            v_port_23 = adapters::port("framework.element", &[v_port_21.clone(), V::Null, v_port_22.clone()], "")?;
            v_t_24 = v_port_23.clone();
        }
        v_t_29 = v_t_24.clone();
    } else {
        v_port_25 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
        if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("string"))); if truthy(&t) { t } else { V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("number"))) } }) {
            v_t_27 = v_value.clone();
        } else {
            v_port_26 = adapters::port("framework.element", &[crate::lit!("span"), obj(vec![("style", obj(vec![("opacity", n(0.65_f64))]))]), crate::lit!("-")], "")?;
            v_t_27 = v_port_26.clone();
        }
        v_port_28 = adapters::port("framework.element", &[v_port_25.clone(), obj(vec![("variant", (if truthy(&V::Bool(truthy(&v_readDense))) { crate::lit!("body2") } else { crate::lit!("body1") }))]), v_t_27.clone()], "")?;
        v_t_29 = v_port_28.clone();
    }
    v_port_30 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_31 = adapters::port("framework.element", &[v_port_18.clone(), obj(vec![("onClick", v_onClick.clone()), ("style", v_style.clone())]), v_port_19.clone(), v_t_29.clone(), v_port_30.clone()], "")?;
    v_port_32 = adapters::port("framework.element", &[v_port_17.clone(), V::Null, v_port_31.clone()], "")?;
    return Ok(v_port_32.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextRendererRead (packages/ds-material/src/WidgetsRead/WidgetTextFieldRead/WidgetTextFieldRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetTextFieldRead/WidgetTextFieldRead.tsx:68#TextRendererRead
pub fn p_WidgetTextFieldRead_TextRendererRead(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?;
    v_props = v_port_3.clone();
    v_port_4 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetTextFieldRead_StringRendererRead, vec![], "StringRendererRead"), p_WidgetTextFieldRead_StringRendererRead as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("schema", v_schema.clone()), ("multiline", V::Bool(true))])]))?], "")?;
    return Ok(v_port_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberRendererRead (packages/ds-material/src/WidgetsRead/WidgetTextFieldRead/WidgetTextFieldRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetTextFieldRead/WidgetTextFieldRead.tsx:81#NumberRendererRead
pub fn p_WidgetTextFieldRead_NumberRendererRead(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetTextFieldRead_StringRendererRead, vec![], "StringRendererRead"), p_WidgetTextFieldRead_StringRendererRead as ProcFn), merge_maps(&arr(vec![(*v_props).clone()]))?], "")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaGridItem (packages/ds-material/src/GridItemPlugin/GridItemPlugin.tsx)
/// @origin @ui-schema/ds-material@0.0.0/GridItemPlugin/GridItemPlugin.tsx:21#SchemaGridItem
pub fn p_GridItemPlugin_SchemaGridItem(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_defaultMd: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_style: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_className: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_onContextMenu: V = V::Undef;
    let mut v_opt_9: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_view: V = V::Undef;
    let mut v_opt_11: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_opt_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_opt_15: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_opt_17: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_opt_19: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_size: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("defaultMd"))?;
    v_defaultMd = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("style"))?;
    v_style = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("className"))?;
    v_className = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("onContextMenu"))?;
    v_onContextMenu = v_part_7.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_9 = V::Undef;
    } else {
        v_port_8 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("view")], "schema?.get")?;
        v_opt_9 = v_port_8.clone();
    }
    v_view = v_opt_9.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_view, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_view) } }) {
        v_opt_11 = V::Undef;
    } else {
        v_port_10 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeXs")], "view?.get")?;
        v_opt_11 = v_port_10.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_view, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_view) } }) {
        v_opt_13 = V::Undef;
    } else {
        v_port_12 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeSm")], "view?.get")?;
        v_opt_13 = v_port_12.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_view, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_view) } }) {
        v_opt_15 = V::Undef;
    } else {
        v_port_14 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeMd")], "view?.get")?;
        v_opt_15 = v_port_14.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_view, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_view) } }) {
        v_opt_17 = V::Undef;
    } else {
        v_port_16 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeLg")], "view?.get")?;
        v_opt_17 = v_port_16.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_view, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_view) } }) {
        v_opt_19 = V::Undef;
    } else {
        v_port_18 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeXl")], "view?.get")?;
        v_opt_19 = v_port_18.clone();
    }
    v_size = obj(vec![("xs", (if truthy(&{ let t = V::Bool(strict_eq(&v_opt_11, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_11) } }) { n(12.0_f64) } else { v_opt_11.clone() })), ("sm", v_opt_13.clone()), ("md", (if truthy(&{ let t = V::Bool(strict_eq(&v_opt_15, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_15) } }) { v_defaultMd.clone() } else { v_opt_15.clone() })), ("lg", v_opt_17.clone()), ("xl", v_opt_19.clone())]);
    v_port_20 = adapters::port("@mui/material/Grid.value.Grid", &[], "")?;
    v_port_21 = adapters::port("framework.element", &[v_port_20.clone(), obj(vec![("size", v_size.clone()), ("style", v_style.clone()), ("className", v_className.clone()), ("onContextMenu", v_onContextMenu.clone())]), v_children.clone()], "")?;
    return Ok(v_port_21.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GridItemPlugin (packages/ds-material/src/GridItemPlugin/GridItemPlugin.tsx)
/// @origin @ui-schema/ds-material@0.0.0/GridItemPlugin/GridItemPlugin.tsx:54#GridItemPlugin
pub fn p_GridItemPlugin_GridItemPlugin(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_noGridProp: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_isVirtual: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_align: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_style: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_noGrid: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_nestedNext: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    v_check_1 = destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("noGrid"))?;
    v_noGridProp = v_part_3.clone();
    v_part_4 = member(v_props, &crate::lit!("isVirtual"))?;
    v_isVirtual = v_part_4.clone();
    v_part_5 = member(v_props, &crate::lit!("Next"))?;
    v_Next = v_part_5.clone();
    v_port_6 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("align")])], "schema.getIn")?;
    v_align = v_port_6.clone();
    v_port_7 = adapters::port("react.useMemo", &[proc_value(p_GridItemPlugin_GridItemPlugin_lambda_149, vec![v_align.clone()], ""), arr(vec![v_align.clone()])], "React.useMemo")?;
    v_style = v_port_7.clone();
    v_t_9 = (if truthy(&V::Bool(truthy(&v_noGridProp))) { v_noGridProp.clone() } else { v_isVirtual.clone() });
    if truthy(&not(&V::Bool(truthy(&v_t_9)))) {
        v_port_8 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("noGrid")])], "schema.getIn")?;
        v_t_9 = v_port_8.clone();
    }
    v_noGrid = v_t_9.clone();
    v_port_10 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![(*v_props).clone()]))?], "")?;
    v_nestedNext = v_port_10.clone();
    if truthy(&V::Bool(truthy(&v_noGrid))) {
        v_t_12 = v_nestedNext.clone();
    } else {
        v_port_11 = adapters::port("framework.element", &[declared_value(proc_value(p_GridItemPlugin_SchemaGridItem, vec![], "SchemaGridItem"), p_GridItemPlugin_SchemaGridItem as ProcFn), obj(vec![("schema", v_schema.clone()), ("style", v_style.clone())]), v_nestedNext.clone()], "")?;
        v_t_12 = v_port_11.clone();
    }
    return Ok(v_t_12.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GroupRenderer (packages/ds-material/src/GroupRenderer/GroupRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/GroupRenderer/GroupRenderer.tsx:8#GroupRenderer
pub fn p_GroupRenderer_GroupRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_noGrid: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_spacing: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_style: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_className: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("noGrid"))?;
    v_noGrid = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("spacing"))?;
    if truthy(&is_undefined(&v_part_4)) {
        v_part_4 = n(2.0_f64);
    }
    v_spacing = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("style"))?;
    v_style = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("className"))?;
    v_className = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_7.clone();
    if truthy(&V::Bool(truthy(&v_noGrid))) {
        v_t_13 = v_children.clone();
    } else {
        v_port_8 = adapters::port("@mui/material/Grid.value.Grid", &[], "")?;
        v_called_9 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("spacing")])], false, false, "schema.getIn")?;
        if truthy(&V::Bool(strict_eq(&type_of(&v_called_9), &crate::lit!("number")))) {
            v_called_10 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("spacing")])], false, false, "schema.getIn")?;
            v_t_11 = v_called_10.clone();
        } else {
            v_t_11 = v_spacing.clone();
        }
        v_port_12 = adapters::port("framework.element", &[v_port_8.clone(), obj(vec![("container", V::Bool(true)), ("wrap", crate::lit!("wrap")), ("spacing", v_t_11.clone()), ("style", v_style.clone()), ("className", v_className.clone())]), v_children.clone()], "")?;
        v_t_13 = v_port_12.clone();
    }
    return Ok(v_t_13.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableContext_withTable_lambda_87 (packages/ds-material/src/BaseComponents/Table/TableContext.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableContext.tsx:14#TableContext_withTable_lambda_87
pub fn p_TableContext_withTable_lambda_87(bound: &[V], args: &[V]) -> R {
    let mut v_p = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_Component = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_r_1 = p_TableContext_useTable(&[], &[])?;
    v_check_2 = destructure(&v_r_1, &crate::lit!("errors"), &V::Null)?;
    v_part_3 = member(&v_r_1, &crate::lit!("errors"))?;
    v_errors = v_part_3.clone();
    v_part_4 = member(&v_r_1, &crate::lit!("valid"))?;
    v_valid = v_part_4.clone();
    v_port_5 = adapters::port("framework.element", &[v_Component.clone(), merge_maps(&arr(vec![obj(vec![("valid", v_valid.clone()), ("errors", v_errors.clone())]), v_p.clone()]))?], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableFooter_TableFooterBase_lambda_88 (packages/ds-material/src/BaseComponents/Table/TableFooter.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableFooter.tsx:78#TableFooter_TableFooterBase_lambda_88
pub fn p_TableFooter_TableFooterBase_lambda_88(bound: &[V], args: &[V]) -> R {
    let mut v_rows = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_setPage = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_listSizeCurrent = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_onChange = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_schema = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 5) };
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if truthy(&V::Bool(!strict_eq(&v_rows, &n(-1.0_f64)))) {
        v_port_2 = adapters::port("js.Math.ceil", &[(match (&v_listSizeCurrent, &v_rows,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num((((*scalar_0) + 1.0_f64) / (*scalar_1))), _ => arith("div", &add(&v_listSizeCurrent, &n(1.0_f64))?, &v_rows)? })], "Math.ceil")?;
        v_port_3 = adapters::port("js.Number", &[v_port_2.clone()], "Number")?;
        v_called_1 = call_text(&v_setPage, &[(match (&v_port_3,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_port_3, &n(1.0_f64))? })], "setPage")?;
    }
    v_called_4 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-add")), ("schema", v_schema.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableFooter_TableFooterBase_lambda_89 (packages/ds-material/src/BaseComponents/Table/TableFooter.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableFooter.tsx:127#TableFooter_TableFooterBase_lambda_89
pub fn p_TableFooter_TableFooterBase_lambda_89(bound: &[V], args: &[V]) -> R {
    let mut v__e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_p = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_setPage = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setPage, &[v_p.clone()], "setPage")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableFooter_TableFooterBase_lambda_90 (packages/ds-material/src/BaseComponents/Table/TableFooter.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableFooter.tsx:128#TableFooter_TableFooterBase_lambda_90
pub fn p_TableFooter_TableFooterBase_lambda_90(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_setPage = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_setRows = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_called_1 = call_text(&v_setPage, &[n(0.0_f64)], "setPage")?;
    v_port_3 = adapters::port("js.Number", &[member(&member(&v_e, &crate::lit!("target"))?, &crate::lit!("value"))?], "Number")?;
    v_called_2 = call_text(&v_setRows, &[v_port_3.clone()], "setRows")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableFooter_TableFooterBase_lambda_91 (packages/ds-material/src/BaseComponents/Table/TableFooter.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableFooter.tsx:149#TableFooter_TableFooterBase_lambda_91
pub fn p_TableFooter_TableFooterBase_lambda_91(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_t = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_from: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_to: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_count_: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("from"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("from"))?;
    v_from = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("to"))?;
    v_to = v_part_3.clone();
    v_part_4 = member(&v_arg_0, &crate::lit!("count"))?;
    v_count_ = v_part_4.clone();
    if truthy(&V::Bool(truthy(&v_t))) {
        v_called_5 = call_text(&v_t, &[crate::lit!("pagination.of")], "t")?;
        v_t_6 = v_called_5.clone();
    } else {
        v_t_6 = crate::lit!("of");
    }
    return Ok(add(&add(&add(&add(&string_of(&(if truthy(&V::Bool(!strict_eq(&v_to, &n(-1.0_f64)))) { add(&add(&v_from, &crate::lit!("-"))?, &v_to)? } else { v_count_.clone() }))?, &crate::lit!(" "))?, &string_of(&v_t_6)?)?, &crate::lit!(" "))?, &string_of(&(if truthy(&V::Bool(!strict_eq(&v_count_, &n(-1.0_f64)))) { v_count_.clone() } else { n(0.0_f64) }))?)?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableHeader_TableHeader_lambda_92 (packages/ds-material/src/BaseComponents/Table/TableHeader.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableHeader.tsx:31#TableHeader_TableHeader_lambda_92
pub fn p_TableHeader_TableHeader_lambda_92(bound: &[V], args: &[V]) -> R {
    let mut v_key = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_scope_8 = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[member(&v_scope_8, &crate::lit!("cellSchema"))?, v_key.clone()], "cellSchema.get")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableHeader_TableHeader_lambda_93 (packages/ds-material/src/BaseComponents/Table/TableHeader.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableHeader.tsx:36#TableHeader_TableHeader_lambda_93
pub fn p_TableHeader_TableHeader_lambda_93(bound: &[V], args: &[V]) -> R {
    let mut v_item = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_j = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_uid = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_opt_11: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_opt_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_opt_15: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_item.clone(), crate::lit!("hidden")], "item.get")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        v_port_2 = adapters::port("@mui/material/TableCell.value.TableCell", &[], "")?;
        v_port_3 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_j.clone()], "storeKeys.push")?;
        v_port_4 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_item.clone()), ("storeKeys", v_port_3.clone())])], "")?;
        v_port_5 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideItemsTitle")])], "schema.getIn")?;
        v_t_8 = not(&V::Bool(truthy(&v_port_5)));
        if truthy(&v_t_8) {
            v_port_6 = adapters::port("immutable.get", &[v_item.clone(), crate::lit!("type")], "item.get")?;
            v_r_7 = p_schemaTypeIs_schemaTypeIs(&[], &[v_port_6.clone(), crate::lit!("object")])?;
            v_t_8 = v_r_7.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_8))) {
            v_port_9 = adapters::port("immutable.get", &[v_item.clone(), crate::lit!("properties")], "item.get")?;
            if truthy(&{ let t = V::Bool(strict_eq(&v_port_9, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_9) } }) {
                v_opt_11 = V::Undef;
            } else {
                v_port_10 = adapters::port("immutable.keySeq", &[v_port_9.clone()], "")?;
                v_opt_11 = v_port_10.clone();
            }
            if truthy(&{ let t = V::Bool(strict_eq(&v_port_9, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_9) } }) {
                v_opt_13 = V::Undef;
            } else {
                v_port_12 = adapters::port("immutable.map", &[v_opt_11.clone(), proc_value(p_TableHeader_TableHeader_lambda_93_lambda_255, vec![v_item.clone(), v_storeKeys.clone(), v_j.clone()], "")], "")?;
                v_opt_13 = v_port_12.clone();
            }
            if truthy(&{ let t = V::Bool(strict_eq(&v_port_9, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_9) } }) {
                v_opt_15 = V::Undef;
            } else {
                v_port_14 = adapters::port("immutable.valueSeq", &[v_opt_13.clone()], "")?;
                v_opt_15 = v_port_14.clone();
            }
            v_port_16 = adapters::port("framework.element", &[crate::lit!("div"), V::Null, crate::lit!(" ("), v_opt_15.clone(), crate::lit!(")")], "")?;
            v_t_17 = v_port_16.clone();
        } else {
            v_t_17 = crate::lit!("");
        }
        v_port_18 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("id", add(&add(&add(&crate::lit!("uis-"), &v_uid)?, &crate::lit!("-tbl-"))?, &v_j)?)]), v_port_4.clone(), v_t_17.clone()], "")?;
        v_port_19 = adapters::port("framework.element", &[v_port_2.clone(), obj(vec![("key", v_j.clone())]), v_port_18.clone()], "")?;
        v_t_20 = v_port_19.clone();
    } else {
        v_t_20 = V::Null;
    }
    return Ok(v_t_20.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TablePaginationActions_TablePaginationActions_lambda_94 (packages/ds-material/src/BaseComponents/Table/TablePaginationActions.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TablePaginationActions.tsx:26#TablePaginationActions_TablePaginationActions_lambda_94
pub fn p_TablePaginationActions_TablePaginationActions_lambda_94(bound: &[V], args: &[V]) -> R {
    let mut v_event = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_onPageChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onPageChange, &[v_event.clone(), n(0.0_f64)], "onPageChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TablePaginationActions_TablePaginationActions_lambda_95 (packages/ds-material/src/BaseComponents/Table/TablePaginationActions.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TablePaginationActions.tsx:30#TablePaginationActions_TablePaginationActions_lambda_95
pub fn p_TablePaginationActions_TablePaginationActions_lambda_95(bound: &[V], args: &[V]) -> R {
    let mut v_event = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_onPageChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_page = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onPageChange, &[v_event.clone(), (match (&v_page,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_page, &n(1.0_f64))? })], "onPageChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TablePaginationActions_TablePaginationActions_lambda_96 (packages/ds-material/src/BaseComponents/Table/TablePaginationActions.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TablePaginationActions.tsx:34#TablePaginationActions_TablePaginationActions_lambda_96
pub fn p_TablePaginationActions_TablePaginationActions_lambda_96(bound: &[V], args: &[V]) -> R {
    let mut v_event = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_onPageChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_page = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onPageChange, &[v_event.clone(), add(&v_page, &n(1.0_f64))?], "onPageChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TablePaginationActions_TablePaginationActions_lambda_97 (packages/ds-material/src/BaseComponents/Table/TablePaginationActions.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TablePaginationActions.tsx:38#TablePaginationActions_TablePaginationActions_lambda_97
pub fn p_TablePaginationActions_TablePaginationActions_lambda_97(bound: &[V], args: &[V]) -> R {
    let mut v_event = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_onPageChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_count_ = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_rowsPerPage = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_port_2 = adapters::port("js.Math.ceil", &[(match (&v_count_, &v_rowsPerPage,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) / (*scalar_1))), _ => arith("div", &v_count_, &v_rowsPerPage)? })], "Math.ceil")?;
    v_port_3 = adapters::port("js.Math.max", &[n(0.0_f64), (match (&v_port_2,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_port_2, &n(1.0_f64))? })], "Math.max")?;
    v_called_1 = call_text(&v_onPageChange, &[v_event.clone(), v_port_3.clone()], "onPageChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRenderer_TableRendererBase_lambda_98 (packages/ds-material/src/BaseComponents/Table/TableRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRenderer.tsx:45#TableRenderer_TableRendererBase_lambda_98
pub fn p_TableRenderer_TableRendererBase_lambda_98(bound: &[V], args: &[V]) -> R {
    let mut v_schema = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_resource = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_r_1: V = V::Undef;
    let mut v_schemaFields: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_staticSchema: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_r_1 = p_getFields_getFields(&[], &[v_schema.clone(), obj(vec![("resource", v_resource.clone())])])?;
    v_schemaFields = v_r_1.clone();
    v_called_2 = method_call(&v_schemaFields, &crate::lit!("getStaticSchema"), &[], false, false, "schemaFields.getStaticSchema")?;
    v_staticSchema = v_called_2.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_staticSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_staticSchema) } }) {
        v_opt_4 = V::Undef;
    } else {
        v_port_3 = adapters::port("immutable.get", &[v_staticSchema.clone(), crate::lit!("items")], "staticSchema?.get")?;
        v_opt_4 = v_port_3.clone();
    }
    return Ok(v_opt_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRenderer_TableRendererBase_lambda_99 (packages/ds-material/src/BaseComponents/Table/TableRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRenderer.tsx:66#TableRenderer_TableRendererBase_lambda_99
pub fn p_TableRenderer_TableRendererBase_lambda_99(bound: &[V], args: &[V]) -> R {
    let v_p = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[(*v_p).clone(), crate::lit!("hidden")], "p.get")?;
    return Ok(not(&V::Bool(truthy(&v_port_1))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRenderer_TableRendererBase_lambda_100 (packages/ds-material/src/BaseComponents/Table/TableRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRenderer.tsx:67#TableRenderer_TableRendererBase_lambda_100
pub fn p_TableRenderer_TableRendererBase_lambda_100(bound: &[V], args: &[V]) -> R {
    let v_p = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[(*v_p).clone(), crate::lit!("hidden")], "p.get")?;
    return Ok(not(&V::Bool(truthy(&v_port_1))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRenderer_TableRendererBase_lambda_101 (packages/ds-material/src/BaseComponents/Table/TableRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRenderer.tsx:68#TableRenderer_TableRendererBase_lambda_101
pub fn p_TableRenderer_TableRendererBase_lambda_101(bound: &[V], args: &[V]) -> R {
    let v_p = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[(*v_p).clone(), crate::lit!("hidden")], "p.get")?;
    return Ok(not(&V::Bool(truthy(&v_port_1))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRenderer_TableRendererBase_lambda_102 (packages/ds-material/src/BaseComponents/Table/TableRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRenderer.tsx:89#TableRenderer_TableRendererBase_lambda_102
pub fn p_TableRenderer_TableRendererBase_lambda_102(bound: &[V], args: &[V]) -> R {
    let mut v__val = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_currentRowsStartVisible = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_currentRows = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_TableRowRenderer = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_itemsSchema = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 4) };
    let mut v_schema = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 5) };
    let mut v_binding = if bound.is_empty() { arg(args, 8) } else { bound_arg(bound, 6) };
    let mut v_setPage = if bound.is_empty() { arg(args, 9) } else { bound_arg(bound, 7) };
    let mut v_rows = if bound.is_empty() { arg(args, 10) } else { bound_arg(bound, 8) };
    let mut v_required = if bound.is_empty() { arg(args, 11) } else { bound_arg(bound, 9) };
    let mut v_uid = if bound.is_empty() { arg(args, 12) } else { bound_arg(bound, 10) };
    let mut v_dense = if bound.is_empty() { arg(args, 13) } else { bound_arg(bound, 11) };
    let mut v_isVirtual: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_isVirtual = { let t = (match (&v_i, &v_currentRowsStartVisible,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &v_i, &v_currentRowsStartVisible)? }); if truthy(&t) { t } else { (match (&v_i, &v_currentRowsStartVisible, &v_currentRows,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => V::Bool(((*scalar_0) >= ((*scalar_1) + (*scalar_2)))), _ => compare("ge", &v_i, &add(&v_currentRowsStartVisible, &v_currentRows)?)? }) } };
    v_port_1 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_i.clone()], "storeKeys.push")?;
    v_port_2 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("key", v_i.clone()), ("storeKeys", v_port_1.clone()), ("schema", v_itemsSchema.clone()), ("parentSchema", v_schema.clone()), ("isVirtual", v_isVirtual.clone()), ("noGrid", V::Bool(true)), ("binding", v_binding.clone()), ("WidgetOverride", v_TableRowRenderer.clone()), ("setPage", v_setPage.clone()), ("showRows", (if truthy(&V::Bool(truthy(&v_isVirtual))) { V::Undef } else { v_rows.clone() })), ("requiredList", v_required.clone()), ("uid", v_uid.clone()), ("dense", v_dense.clone())])], "")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRowActionDelete_TableRowActionDelete_lambda_103 (packages/ds-material/src/BaseComponents/Table/TableRowActionDelete.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRowActionDelete.tsx:30#TableRowActionDelete_TableRowActionDelete_lambda_103
pub fn p_TableRowActionDelete_TableRowActionDelete_lambda_103(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_index = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_showRows = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_setPage = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_deleteOnEmpty = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 5) };
    let mut v_port_2: V = V::Undef;
    let mut v_field_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_port_2 = adapters::port("immutable.splice", &[v_storeKeys.clone(), n(-1.0_f64), n(1.0_f64)], "storeKeys.splice")?;
    v_field_3 = proc_value(p_TableRowActionDelete_TableRowActionDelete_lambda_103_lambda_256, vec![v_showRows.clone(), v_setPage.clone()], "effect");
    v_port_4 = adapters::port("immutable.Map", &[obj(vec![("type", crate::lit!("array"))])], "Map")?;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("type", crate::lit!("list-item-delete")), ("storeKeys", v_port_2.clone()), ("index", v_index.clone()), ("effect", v_field_3.clone()), ("schema", v_port_4.clone()), ("required", v_deleteOnEmpty.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useStyles (packages/ds-material/src/BaseComponents/Table/TableRowRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRowRenderer.tsx:15#useStyles
pub fn p_TableRowRenderer_useStyles(bound: &[V], args: &[V]) -> R {
    let v_theme = args.get(0).unwrap_or(&V::Undef);
    let v_arg_1 = args.get(1).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_dense: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_check_1 = destructure(v_arg_1, &crate::lit!("dense"), &V::Null)?;
    v_part_2 = member(v_arg_1, &crate::lit!("dense"))?;
    v_dense = v_part_2.clone();
    if truthy(&V::Bool(truthy(&v_dense))) {
        v_port_3 = adapters::port("@mui/material/styles.spacing", &[(*v_theme).clone(), n(0.0_f64)], "theme.spacing")?;
        v_port_4 = adapters::port("@mui/material/styles.spacing", &[(*v_theme).clone(), n(0.5_f64)], "theme.spacing")?;
        v_t_7 = add(&add(&string_of(&v_port_3)?, &crate::lit!(" "))?, &string_of(&v_port_4)?)?;
    } else {
        v_port_5 = adapters::port("@mui/material/styles.spacing", &[(*v_theme).clone(), n(1.0_f64)], "theme.spacing")?;
        v_port_6 = adapters::port("@mui/material/styles.spacing", &[(*v_theme).clone(), n(1.5_f64)], "theme.spacing")?;
        v_t_7 = add(&add(&string_of(&v_port_5)?, &crate::lit!(" "))?, &string_of(&v_port_6)?)?;
    }
    return Ok(obj(vec![("padding", v_t_7.clone()), ("overflow", crate::lit!("hidden"))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRowRenderer_TableRowRenderer_lambda_104 (packages/ds-material/src/BaseComponents/Table/TableRowRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRowRenderer.tsx:57#TableRowRenderer_TableRowRenderer_lambda_104
pub fn p_TableRowRenderer_TableRowRenderer_lambda_104(bound: &[V], args: &[V]) -> R {
    let mut v_key = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_scope_13 = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[member(&v_scope_13, &crate::lit!("cellSchema"))?, v_key.clone()], "cellSchema.get")?;
    v_port_2 = adapters::port("immutable.set", &[member(&v_scope_13, &crate::lit!("orderedCellSchema"))?, v_key.clone(), v_port_1.clone()], "orderedCellSchema.set")?;
    let _ = put(&v_scope_13, &crate::lit!("orderedCellSchema"), v_port_2.clone()).map(|_| V::Null)?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRowRenderer_TableRowRenderer_lambda_105 (packages/ds-material/src/BaseComponents/Table/TableRowRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRowRenderer.tsx:67#TableRowRenderer_TableRowRenderer_lambda_105
pub fn p_TableRowRenderer_TableRowRenderer_lambda_105(bound: &[V], args: &[V]) -> R {
    let mut v_item = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_j = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_styles = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_GroupRenderer = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_showValidity = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 4) };
    let mut v_readOnly = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 5) };
    let mut v_binding = if bound.is_empty() { arg(args, 8) } else { bound_arg(bound, 6) };
    let mut v_uid = if bound.is_empty() { arg(args, 9) } else { bound_arg(bound, 7) };
    let mut v_port_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_value_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_value_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_item.clone(), crate::lit!("hidden")], "item.get")?;
    if truthy(&V::Bool(strict_eq(&v_port_1, &V::Bool(true)))) {
        v_value_2 = p_TableRowRenderer_WidgetEngineMemo_value(&[], &[])?;
        v_port_3 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_j.clone()], "storeKeys.push")?;
        v_port_4 = adapters::port("framework.element", &[v_value_2.clone(), obj(vec![("key", v_j.clone()), ("storeKeys", v_port_3.clone()), ("schema", v_item.clone()), ("parentSchema", v_schema.clone()), ("isVirtual", V::Bool(true))])], "")?;
        v_t_21 = v_port_4.clone();
    } else {
        v_port_5 = adapters::port("@mui/material/TableCell.value.TableCell", &[], "")?;
        v_port_6 = adapters::port("immutable.get", &[v_item.clone(), crate::lit!("type")], "item.get")?;
        v_r_7 = p_schemaTypeIs_schemaTypeIs(&[], &[v_port_6.clone(), crate::lit!("boolean")])?;
        v_port_8 = adapters::port("immutable.get", &[v_item.clone(), crate::lit!("type")], "item.get")?;
        v_r_9 = p_schemaTypeIs_schemaTypeIs(&[], &[v_port_8.clone(), crate::lit!("object")])?;
        if truthy(&V::Bool(truthy(&v_r_9))) {
            v_value_10 = p_TableRowRenderer_WidgetEngineMemo_value(&[], &[])?;
            v_port_11 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_j.clone()], "storeKeys.push")?;
            v_port_12 = adapters::port("immutable.setIn", &[v_item.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")]), V::Bool(true)], "item.setIn")?;
            v_port_13 = adapters::port("framework.element", &[v_value_10.clone(), obj(vec![("showValidity", v_showValidity.clone()), ("storeKeys", v_port_11.clone()), ("schema", v_port_12.clone()), ("parentSchema", v_schema.clone()), ("readOnly", v_readOnly.clone()), ("binding", v_binding.clone())])], "")?;
            v_port_14 = adapters::port("framework.element", &[v_GroupRenderer.clone(), obj(vec![("schema", v_item.clone()), ("storeKeys", v_storeKeys.clone())]), v_port_13.clone()], "")?;
            v_t_19 = v_port_14.clone();
        } else {
            v_value_15 = p_TableRowRenderer_WidgetEngineMemo_value(&[], &[])?;
            v_port_16 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_j.clone()], "storeKeys.push")?;
            v_port_17 = adapters::port("immutable.setIn", &[v_item.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")]), V::Bool(true)], "item.setIn")?;
            v_port_18 = adapters::port("framework.element", &[v_value_15.clone(), obj(vec![("showValidity", v_showValidity.clone()), ("storeKeys", v_port_16.clone()), ("schema", v_port_17.clone()), ("parentSchema", v_schema.clone()), ("readOnly", v_readOnly.clone()), ("noGrid", V::Bool(true)), ("binding", v_binding.clone()), ("labelledBy", add(&add(&add(&crate::lit!("uis-"), &v_uid)?, &crate::lit!("-tbl-"))?, &v_j)?)])], "")?;
            v_t_19 = v_port_18.clone();
        }
        v_port_20 = adapters::port("framework.element", &[v_port_5.clone(), obj(vec![("key", v_j.clone()), ("sx", v_styles.clone()), ("align", (if truthy(&V::Bool(truthy(&v_r_7))) { crate::lit!("center") } else { V::Undef }))]), v_t_19.clone()], "")?;
        v_t_21 = v_port_20.clone();
    }
    return Ok(v_t_21.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GenericListContent_GenericListContent_lambda_106 (packages/ds-material/src/BaseComponents/GenericList/GenericListContent.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/GenericList/GenericListContent.tsx:73#GenericListContent_GenericListContent_lambda_106
pub fn p_GenericListContent_GenericListContent_lambda_106(bound: &[V], args: &[V]) -> R {
    let mut v__val = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_ComponentItem = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_listSize = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_onChange = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 4) };
    let mut v_required = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 5) };
    let mut v_deleteBtnSize = if bound.is_empty() { arg(args, 8) } else { bound_arg(bound, 6) };
    let mut v_notSortable = if bound.is_empty() { arg(args, 9) } else { bound_arg(bound, 7) };
    let mut v_notDeletable = if bound.is_empty() { arg(args, 10) } else { bound_arg(bound, 8) };
    let mut v_showValidity = if bound.is_empty() { arg(args, 11) } else { bound_arg(bound, 9) };
    let mut v_ComponentItemPos = if bound.is_empty() { arg(args, 12) } else { bound_arg(bound, 10) };
    let mut v_ComponentItemMore = if bound.is_empty() { arg(args, 13) } else { bound_arg(bound, 11) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("framework.element", &[v_ComponentItem.clone(), obj(vec![("key", v_i.clone()), ("index", v_i.clone()), ("listSize", v_listSize.clone()), ("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone()), ("onChange", v_onChange.clone()), ("listRequired", v_required.clone()), ("btnSize", v_deleteBtnSize.clone()), ("notSortable", v_notSortable.clone()), ("notDeletable", v_notDeletable.clone()), ("showValidity", v_showValidity.clone()), ("ComponentPos", v_ComponentItemPos.clone()), ("ComponentMore", v_ComponentItemMore.clone())])], "")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GenericListFooter_GenericListFooter_lambda_107 (packages/ds-material/src/BaseComponents/GenericList/GenericListFooter.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/GenericList/GenericListFooter.tsx:43#GenericListFooter_GenericListFooter_lambda_107
pub fn p_GenericListFooter_GenericListFooter_lambda_107(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-add")), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GenericListItem_GenericListItemBase_lambda_108 (packages/ds-material/src/BaseComponents/GenericList/GenericListItem.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/GenericList/GenericListItem.tsx:67#GenericListItem_GenericListItemBase_lambda_108
pub fn p_GenericListItem_GenericListItemBase_lambda_108(bound: &[V], args: &[V]) -> R {
    let mut v_item = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_j = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_showValidity = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_ownKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.push", &[v_ownKeys.clone(), v_j.clone()], "ownKeys.push")?;
    v_port_2 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("key", v_j.clone()), ("showValidity", v_showValidity.clone()), ("storeKeys", v_port_1.clone()), ("schema", v_item.clone()), ("parentSchema", v_schema.clone())])], "")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GenericListItemMore_GenericListItemMore_lambda_109 (packages/ds-material/src/BaseComponents/GenericList/GenericListItemMore.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/GenericList/GenericListItemMore.tsx:19#GenericListItemMore_GenericListItemMore_lambda_109
pub fn p_GenericListItemMore_GenericListItemMore_lambda_109(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_index = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_listRequired = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-delete")), ("index", v_index.clone()), ("schema", v_schema.clone()), ("required", v_listRequired.clone())])], "onChange")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GenericListItemPos_GenericListItemPos_lambda_110 (packages/ds-material/src/BaseComponents/GenericList/GenericListItemPos.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/GenericList/GenericListItemPos.tsx:24#GenericListItemPos_GenericListItemPos_lambda_110
pub fn p_GenericListItemPos_GenericListItemPos_lambda_110(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_index = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_listRequired = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-move")), ("fromIndex", v_index.clone()), ("toIndex", (match (&v_index,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_index, &n(1.0_f64))? })), ("schema", v_schema.clone()), ("required", v_listRequired.clone())])], "onChange")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GenericListItemPos_GenericListItemPos_lambda_111 (packages/ds-material/src/BaseComponents/GenericList/GenericListItemPos.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/GenericList/GenericListItemPos.tsx:51#GenericListItemPos_GenericListItemPos_lambda_111
pub fn p_GenericListItemPos_GenericListItemPos_lambda_111(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_index = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_listRequired = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-move")), ("fromIndex", v_index.clone()), ("toIndex", add(&v_index, &n(1.0_f64))?), ("schema", v_schema.clone()), ("required", v_listRequired.clone())])], "onChange")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// InfoRenderer_InfoRenderer_lambda_112 (packages/ds-material/src/Component/InfoRenderer/InfoRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Component/InfoRenderer/InfoRenderer.tsx:39#InfoRenderer_InfoRenderer_lambda_112
pub fn p_InfoRenderer_InfoRenderer_lambda_112(bound: &[V], args: &[V]) -> R {
    let v_line = args.get(0).unwrap_or(&V::Undef);
    let v_i = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
    v_port_2 = adapters::port("framework.element", &[v_port_1.clone(), obj(vec![("key", (*v_i).clone()), ("gutterBottom", V::Bool(true))]), (*v_line).clone()], "")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// InfoRenderer_InfoRenderer_lambda_113 (packages/ds-material/src/Component/InfoRenderer/InfoRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Component/InfoRenderer/InfoRenderer.tsx:46#InfoRenderer_InfoRenderer_lambda_113
pub fn p_InfoRenderer_InfoRenderer_lambda_113(bound: &[V], args: &[V]) -> R {
    let mut v_setOpen = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setOpen, &[V::Bool(true)], "setOpen")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// InfoRenderer_InfoRenderer_lambda_114 (packages/ds-material/src/Component/InfoRenderer/InfoRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Component/InfoRenderer/InfoRenderer.tsx:53#InfoRenderer_InfoRenderer_lambda_114
pub fn p_InfoRenderer_InfoRenderer_lambda_114(bound: &[V], args: &[V]) -> R {
    let mut v_setOpen = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setOpen, &[proc_value(p_InfoRenderer_InfoRenderer_lambda_114_lambda_257, vec![], "")], "setOpen")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// InfoRenderer_InfoRenderer_lambda_115 (packages/ds-material/src/Component/InfoRenderer/InfoRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Component/InfoRenderer/InfoRenderer.tsx:59#InfoRenderer_InfoRenderer_lambda_115
pub fn p_InfoRenderer_InfoRenderer_lambda_115(bound: &[V], args: &[V]) -> R {
    let mut v_setOpen = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setOpen, &[V::Bool(false)], "setOpen")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// InfoRenderer_InfoRenderer_lambda_116 (packages/ds-material/src/Component/InfoRenderer/InfoRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Component/InfoRenderer/InfoRenderer.tsx:65#InfoRenderer_InfoRenderer_lambda_116
pub fn p_InfoRenderer_InfoRenderer_lambda_116(bound: &[V], args: &[V]) -> R {
    let mut v_setOpen = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setOpen, &[V::Bool(false)], "setOpen")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_117 (packages/ds-material/src/Component/LocaleHelperText/LocaleHelperText.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Component/LocaleHelperText/LocaleHelperText.tsx:45#ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_117
pub fn p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_117(bound: &[V], args: &[V]) -> R {
    let mut v_err = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_called_1 = method_call(&v_err, &crate::lit!("get"), &[crate::lit!("error")], false, false, "err.get")?;
    v_called_2 = method_call(&v_err, &crate::lit!("get"), &[crate::lit!("error")], false, false, "err.get")?;
    v_called_3 = method_call(&v_err, &crate::lit!("get"), &[crate::lit!("context")], false, false, "err.get")?;
    v_port_4 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText, vec![], "LocaleHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText as ProcFn), obj(vec![("key", add(&add(&v_called_1, &crate::lit!("."))?, &v_i)?), ("schema", v_schema.clone()), ("error", V::Bool(true)), ("text", add(&crate::lit!("error."), &v_called_2)?), ("context", v_called_3.clone())])], "")?;
    return Ok(v_port_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Grid_Grid_SchemaGridHandler_lambda_118 (packages/ds-material/src/Grid/Grid.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Grid/Grid.tsx:65#ds_material_src_Grid_Grid_SchemaGridHandler_lambda_118
pub fn p_ds_material_src_Grid_Grid_SchemaGridHandler_lambda_118(bound: &[V], args: &[V]) -> R {
    let mut v_align = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(obj(vec![("textAlign", v_align.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// numberKeys (made once)
/// @origin @ui-schema/ds-material@0.0.0/Utils/forbidInvalidNumber/forbidInvalidNumber.ts:4#numberKeys (made once)
pub fn p_forbidInvalidNumber_numberKeys_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("forbidInvalidNumber_numberKeys_value"))?) {
        return Ok(property(&v_app, &crate::lit!("forbidInvalidNumber_numberKeys_value"))?);
    } else {
        v_port_1 = adapters::port("js.new.Set", &[arr(vec![crate::lit!("0"), crate::lit!("1"), crate::lit!("2"), crate::lit!("3"), crate::lit!("4"), crate::lit!("5"), crate::lit!("6"), crate::lit!("7"), crate::lit!("8"), crate::lit!("9"), crate::lit!("."), crate::lit!(","), crate::lit!("-"), crate::lit!("Backspace"), crate::lit!("Delete"), crate::lit!("ArrowUp"), crate::lit!("ArrowDown"), crate::lit!("ArrowLeft"), crate::lit!("ArrowRight"), crate::lit!("Home"), crate::lit!("End"), crate::lit!("Tab"), crate::lit!("Enter"), crate::lit!("Numpad0"), crate::lit!("Numpad1"), crate::lit!("Numpad2"), crate::lit!("Numpad3"), crate::lit!("Numpad4"), crate::lit!("Numpad5"), crate::lit!("Numpad6"), crate::lit!("Numpad7"), crate::lit!("Numpad8"), crate::lit!("Numpad9"), crate::lit!("NumpadDecimal"), crate::lit!("NumpadSubtract"), crate::lit!("Decimal")])], "")?;
        let _ = put(&v_app, &crate::lit!("forbidInvalidNumber_numberKeys_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("forbidInvalidNumber_numberKeys_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOptionsFromSchema_getOptionsFromSchema_lambda_119 (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.ts)
/// @origin @ui-schema/ds-material@0.0.0/Utils/useOptionsFromSchema/useOptionsFromSchema.ts:98#useOptionsFromSchema_getOptionsFromSchema_lambda_119
pub fn p_useOptionsFromSchema_getOptionsFromSchema_lambda_119(bound: &[V], args: &[V]) -> R {
    let mut v_enumVal = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_ttEnum = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    v_port_1 = adapters::port("immutable.insert", &[v_storeKeys.clone(), n(0.0_f64), crate::lit!("widget")], "storeKeys.insert")?;
    v_r_2 = p_getTranslatableEnum_getTranslatableEnum(&[], &[v_enumVal.clone()])?;
    v_port_3 = adapters::port("immutable.List", &[arr(vec![crate::lit!("enum"), v_r_2.clone()])], "List")?;
    v_port_4 = adapters::port("immutable.concat", &[v_port_1.clone(), v_port_3.clone()], "")?;
    v_port_5 = adapters::port("immutable.join", &[v_port_4.clone(), crate::lit!(".")], "")?;
    v_r_6 = p_getTranslatableEnum_getTranslatableEnum(&[], &[v_enumVal.clone()])?;
    v_r_7 = p_beautify_beautifyKey(&[], &[v_r_6.clone(), v_ttEnum.clone()])?;
    v_r_8 = p_getTranslatableEnum_getTranslatableEnum(&[], &[v_enumVal.clone()])?;
    v_port_9 = adapters::port("immutable.List", &[arr(vec![crate::lit!("enum"), v_r_8.clone()])], "List")?;
    v_port_10 = adapters::port("immutable.Map", &[obj(vec![("relative", v_port_9.clone())])], "Map")?;
    return Ok(obj(vec![("value", v_enumVal.clone()), ("schema", v_schema.clone()), ("text", v_port_5.clone()), ("fallback", add(&v_r_7, &crate::lit!(""))?), ("context", v_port_10.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// flattenSchemaOptions (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.ts)
/// @origin @ui-schema/ds-material@0.0.0/Utils/useOptionsFromSchema/useOptionsFromSchema.ts:19#flattenSchemaOptions
pub fn p_useOptionsFromSchema_flattenSchemaOptions(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_tt = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_constVal: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_collectedOptions: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_oneOf: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_oneOfOptions: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_anyOf: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_anyOfOptions: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[(*v_schema).clone(), crate::lit!("const")], "schema.has")?;
    if truthy(&V::Bool(truthy(&v_port_1))) {
        v_port_2 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("const")], "schema.get")?;
        v_constVal = v_port_2.clone();
        v_port_3 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("title")], "schema.get")?;
        v_t_5 = v_port_3.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_5)))) {
            v_r_4 = p_getTranslatableEnum_getTranslatableEnum(&[], &[v_constVal.clone()])?;
            v_t_5 = v_r_4.clone();
        }
        v_port_6 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("title")], "schema.get")?;
        v_t_10 = v_port_6.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_10)))) {
            v_r_7 = p_getTranslatableEnum_getTranslatableEnum(&[], &[v_constVal.clone()])?;
            v_port_8 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("tt")], "schema.get")?;
            v_r_9 = p_beautify_beautifyKey(&[], &[v_r_7.clone(), (if truthy(&{ let t = V::Bool(strict_eq(&v_port_8, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_8) } }) { (*v_tt).clone() } else { v_port_8.clone() })])?;
            v_t_10 = v_r_9.clone();
        }
        v_port_11 = adapters::port("immutable.List", &[arr(vec![crate::lit!("title")])], "List")?;
        v_port_12 = adapters::port("immutable.Map", &[obj(vec![("relative", v_port_11.clone())])], "Map")?;
        v_port_13 = adapters::port("immutable.List", &[arr(vec![obj(vec![("value", v_constVal.clone()), ("schema", (*v_schema).clone()), ("text", v_t_5.clone()), ("fallback", v_t_10.clone()), ("context", v_port_12.clone())])])], "List")?;
        return Ok(v_port_13.clone());
    } else {
        v_port_14 = adapters::port("immutable.List", &[], "List")?;
        v_collectedOptions = v_port_14.clone();
        v_port_15 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("oneOf")], "schema.get")?;
        v_oneOf = v_port_15.clone();
        v_port_16 = adapters::port("immutable.List.isList", &[v_oneOf.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_16))) {
            v_port_17 = adapters::port("immutable.flatMap", &[v_oneOf.clone(), proc_value(p_useOptionsFromSchema_flattenSchemaOptions_lambda_258, vec![(*v_schema).clone(), (*v_tt).clone()], "")], "oneOf.flatMap")?;
            v_oneOfOptions = v_port_17.clone();
            v_port_18 = adapters::port("immutable.concat", &[v_collectedOptions.clone(), v_oneOfOptions.clone()], "collectedOptions.concat")?;
            v_collectedOptions = v_port_18.clone();
        }
        v_port_19 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("anyOf")], "schema.get")?;
        v_anyOf = v_port_19.clone();
        v_port_20 = adapters::port("immutable.List.isList", &[v_anyOf.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_20))) {
            v_port_21 = adapters::port("immutable.flatMap", &[v_anyOf.clone(), proc_value(p_useOptionsFromSchema_flattenSchemaOptions_lambda_259, vec![(*v_schema).clone(), (*v_tt).clone()], "")], "anyOf.flatMap")?;
            v_anyOfOptions = v_port_21.clone();
            v_port_22 = adapters::port("immutable.concat", &[v_collectedOptions.clone(), v_anyOfOptions.clone()], "collectedOptions.concat")?;
            v_collectedOptions = v_port_22.clone();
        }
        return Ok(v_collectedOptions.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOptionsFromSchema_getOptionsFromSchema_lambda_120 (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.ts)
/// @origin @ui-schema/ds-material@0.0.0/Utils/useOptionsFromSchema/useOptionsFromSchema.ts:124#useOptionsFromSchema_getOptionsFromSchema_lambda_120
pub fn p_useOptionsFromSchema_getOptionsFromSchema_lambda_120(bound: &[V], args: &[V]) -> R {
    let v_o = args.get(0).unwrap_or(&V::Undef);
    return Ok(member(v_o, &crate::lit!("value"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOptionsFromSchema_getOptionsFromSchema_lambda_121 (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.ts)
/// @origin @ui-schema/ds-material@0.0.0/Utils/useOptionsFromSchema/useOptionsFromSchema.ts:125#useOptionsFromSchema_getOptionsFromSchema_lambda_121
pub fn p_useOptionsFromSchema_getOptionsFromSchema_lambda_121(bound: &[V], args: &[V]) -> R {
    let v_group = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.first", &[(*v_group).clone(), V::Undef], "group.first")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOptionsFromSchema_getOptionsFromSchema_lambda_122 (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.ts)
/// @origin @ui-schema/ds-material@0.0.0/Utils/useOptionsFromSchema/useOptionsFromSchema.ts:129#useOptionsFromSchema_getOptionsFromSchema_lambda_122
pub fn p_useOptionsFromSchema_getOptionsFromSchema_lambda_122(bound: &[V], args: &[V]) -> R {
    let v_vs = args.get(0).unwrap_or(&V::Undef);
    return Ok(member(v_vs, &crate::lit!("value"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// AccordionStackBase (packages/ds-material/src/Widgets/Accordions/Accordions.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Accordions/Accordions.tsx:26#AccordionStackBase
pub fn p_Accordions_AccordionStackBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_validity: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_SummaryTitle: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_check_6: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_parentSchema: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_isOpen: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_setOpen: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_opt_16: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_opt_18: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_elevation: V = V::Undef;
    let mut v_opt_20: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_variant: V = V::Undef;
    let mut v_opt_22: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_titleVariant: V = V::Undef;
    let mut v_r_23: V = V::Undef;
    let mut v_childInvalid: V = V::Undef;
    let mut v_InfoRenderer: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_ownKey: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_t_35: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_t_32: V = V::Undef;
    let mut v_t_31: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_t_40: V = V::Undef;
    let mut v_opt_39: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_t_44: V = V::Undef;
    let mut v_t_47: V = V::Undef;
    let mut v_opt_46: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_port_51: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("validity"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("validity"))?;
    v_validity = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("SummaryTitle"))?;
    v_SummaryTitle = v_part_3.clone();
    v_port_4 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("validity"), crate::lit!("SummaryTitle")])], "")?;
    v_props = v_port_4.clone();
    v_port_5 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_5.clone();
    v_check_6 = destructure(&v_props, &crate::lit!("storeKeys"), &crate::lit!("props"))?;
    v_part_7 = member(&v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_7.clone();
    v_part_8 = member(&v_props, &crate::lit!("schema"))?;
    v_schema = v_part_8.clone();
    v_part_9 = member(&v_props, &crate::lit!("parentSchema"))?;
    v_parentSchema = v_part_9.clone();
    v_part_10 = member(&v_props, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_10.clone();
    v_part_11 = member(&v_props, &crate::lit!("isOpen"))?;
    v_isOpen = v_part_11.clone();
    v_part_12 = member(&v_props, &crate::lit!("setOpen"))?;
    v_setOpen = v_part_12.clone();
    v_part_13 = member(&v_props, &crate::lit!("valid"))?;
    v_valid = v_part_13.clone();
    v_part_14 = member(&v_props, &crate::lit!("binding"))?;
    v_binding = v_part_14.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_validity, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_validity) } }) {
        v_opt_16 = V::Undef;
    } else {
        v_port_15 = adapters::port("immutable.get", &[v_validity.clone(), crate::lit!("errors")], "validity?.get")?;
        v_opt_16 = v_port_15.clone();
    }
    v_errors = v_opt_16.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_parentSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_parentSchema) } }) {
        v_opt_18 = V::Undef;
    } else {
        v_port_17 = adapters::port("immutable.getIn", &[v_parentSchema.clone(), arr(vec![crate::lit!("view"), crate::lit!("ev")])], "parentSchema?.getIn")?;
        v_opt_18 = v_port_17.clone();
    }
    v_elevation = v_opt_18.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_parentSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_parentSchema) } }) {
        v_opt_20 = V::Undef;
    } else {
        v_port_19 = adapters::port("immutable.getIn", &[v_parentSchema.clone(), arr(vec![crate::lit!("view"), crate::lit!("variant")])], "parentSchema?.getIn")?;
        v_opt_20 = v_port_19.clone();
    }
    v_variant = v_opt_20.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_parentSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_parentSchema) } }) {
        v_opt_22 = V::Undef;
    } else {
        v_port_21 = adapters::port("immutable.getIn", &[v_parentSchema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "parentSchema?.getIn")?;
        v_opt_22 = v_port_21.clone();
    }
    v_titleVariant = v_opt_22.clone();
    v_r_23 = p_isInvalid_isInvalid(&[], &[v_validity.clone(), V::Undef])?;
    v_childInvalid = v_r_23.clone();
    v_InfoRenderer = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("InfoRenderer"))? });
    v_port_24 = adapters::port("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?;
    v_ownKey = v_port_24.clone();
    v_port_25 = adapters::port("@mui/material/Accordion.value.Accordion", &[], "")?;
    v_port_26 = adapters::port("@mui/material/AccordionSummary.value.AccordionSummary", &[], "")?;
    v_port_27 = adapters::port("@mui/icons-material/ExpandMore.value.ExpandMoreIcon", &[], "")?;
    v_port_28 = adapters::port("framework.element", &[v_port_27.clone(), V::Null], "")?;
    if truthy(&V::Bool(truthy(&v_SummaryTitle))) {
        v_port_29 = adapters::port("framework.element", &[v_SummaryTitle.clone(), obj(vec![("valid", V::Bool(truthy(&v_valid))), ("childInvalid", (match (&v_childInvalid,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) > 0.0_f64)), _ => compare("gt", &v_childInvalid, &n(0.0_f64))? })), ("storeKeys", v_storeKeys.clone()), ("parentSchema", v_parentSchema.clone()), ("schema", v_schema.clone()), ("isOpen", v_isOpen.clone())])], "")?;
        v_t_35 = v_port_29.clone();
    } else {
        v_port_30 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
        v_t_32 = not(&V::Bool(truthy(&v_showValidity)));
        if truthy(&not(&v_t_32)) {
            v_t_31 = not(&V::Bool(truthy(&v_childInvalid)));
            v_t_32 = (if truthy(&v_t_31) { v_valid.clone() } else { v_t_31.clone() });
        }
        v_port_33 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_34 = adapters::port("framework.element", &[v_port_30.clone(), obj(vec![("color", (if truthy(&V::Bool(truthy(&v_t_32))) { V::Undef } else { crate::lit!("error") })), ("variant", v_titleVariant.clone())]), v_port_33.clone()], "")?;
        v_t_35 = v_port_34.clone();
    }
    v_port_36 = adapters::port("framework.element", &[v_port_26.clone(), obj(vec![("expandIcon", v_port_28.clone()), ("id", add(&crate::lit!("uis-"), &v_uid)?)]), v_t_35.clone()], "")?;
    v_port_37 = adapters::port("@mui/material/AccordionDetails.value.AccordionDetails", &[], "")?;
    v_t_40 = v_InfoRenderer.clone();
    if truthy(&V::Bool(truthy(&v_t_40))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_39 = V::Undef;
        } else {
            v_port_38 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("info")], "schema?.get")?;
            v_opt_39 = v_port_38.clone();
        }
        v_t_40 = v_opt_39.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_40))) {
        v_port_41 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_port_42 = adapters::port("framework.element", &[v_InfoRenderer.clone(), obj(vec![("schema", v_schema.clone()), ("variant", crate::lit!("preview")), ("openAs", crate::lit!("embed")), ("storeKeys", v_storeKeys.clone()), ("valid", v_valid.clone()), ("errors", v_errors.clone())])], "")?;
        v_port_43 = adapters::port("framework.element", &[v_port_41.clone(), V::Null, v_port_42.clone()], "")?;
        v_t_44 = v_port_43.clone();
    } else {
        v_t_44 = V::Undef;
    }
    v_t_47 = member(&v_props, &crate::lit!("isVirtual"))?;
    if truthy(&not(&V::Bool(truthy(&v_t_47)))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_parentSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_parentSchema) } }) {
            v_opt_46 = V::Undef;
        } else {
            v_port_45 = adapters::port("immutable.get", &[v_parentSchema.clone(), crate::lit!("onClosedHidden")], "parentSchema?.get")?;
            v_opt_46 = v_port_45.clone();
        }
        v_t_47 = (if truthy(&V::Bool(truthy(&v_opt_46))) { not(&V::Bool(truthy(&v_isOpen))) } else { v_opt_46.clone() });
    }
    v_port_48 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("schema", v_schema.clone()), ("parentSchema", v_parentSchema.clone()), ("storeKeys", v_storeKeys.clone()), ("isVirtual", v_t_47.clone())])]))?], "")?;
    v_port_49 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_50 = adapters::port("framework.element", &[v_port_37.clone(), obj(vec![("style", obj(vec![("flexDirection", crate::lit!("column"))]))]), v_t_44.clone(), v_port_48.clone(), v_port_49.clone()], "")?;
    v_port_51 = adapters::port("framework.element", &[v_port_25.clone(), obj(vec![("style", obj(vec![("width", crate::lit!("100%"))])), ("expanded", v_isOpen.clone()), ("onChange", proc_value(p_Accordions_AccordionStackBase_lambda_260, vec![v_setOpen.clone(), v_ownKey.clone()], "")), ("variant", v_variant.clone()), ("elevation", v_elevation.clone())]), v_port_36.clone(), v_port_50.clone()], "")?;
    return Ok(v_port_51.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Accordions_AccordionsRendererBase_lambda_123 (packages/ds-material/src/Widgets/Accordions/Accordions.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Accordions/Accordions.tsx:116#Accordions_AccordionsRendererBase_lambda_123
pub fn p_Accordions_AccordionsRendererBase_lambda_123(bound: &[V], args: &[V]) -> R {
    let mut v_childSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_childKey = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_props = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_open = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_setOpen = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 4) };
    let mut v_showValidity = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 5) };
    let mut v_store = if bound.is_empty() { arg(args, 8) } else { bound_arg(bound, 6) };
    let mut v_value_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_value_1 = p_Accordions_AccordionStack_value(&[], &[])?;
    v_port_2 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_childKey.clone()], "storeKeys.push")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_store, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_store) } }) {
        v_opt_5 = V::Undef;
    } else {
        v_port_4 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_childKey.clone()], "storeKeys.push")?;
        v_called_3 = method_call(&v_store, &crate::lit!("extractValidity"), &[v_port_4.clone()], true, false, "store?.extractValidity")?;
        v_opt_5 = v_called_3.clone();
    }
    v_port_6 = adapters::port("framework.element", &[v_value_1.clone(), merge_maps(&arr(vec![obj(vec![("key", v_childKey.clone())]), v_props.clone(), obj(vec![("schema", v_childSchema.clone()), ("parentSchema", v_schema.clone()), ("storeKeys", v_port_2.clone()), ("isOpen", V::Bool(strict_eq(&v_open, &v_childKey))), ("setOpen", v_setOpen.clone()), ("showValidity", v_showValidity.clone()), ("validity", v_opt_5.clone())])]))?], "")?;
    return Ok(v_port_6.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider_NumberSlider_lambda_124 (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:230#NumberSlider_NumberSlider_lambda_124
pub fn p_NumberSlider_NumberSlider_lambda_124(bound: &[V], args: &[V]) -> R {
    let mut v_scope_4 = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(member(&v_scope_4, &crate::lit!("min"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValueNumberSliderRenderer (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:198#ValueNumberSliderRenderer (made once)
pub fn p_NumberSlider_ValueNumberSliderRenderer_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("NumberSlider_ValueNumberSliderRenderer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("NumberSlider_ValueNumberSliderRenderer_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_NumberSlider_NumberSliderRenderer, vec![], "NumberSliderRenderer"), p_NumberSlider_NumberSliderRenderer as ProcFn)])?;
        v_r_2 = p_extractValue_extractValue(&[], &[v_r_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("NumberSlider_ValueNumberSliderRenderer_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("NumberSlider_ValueNumberSliderRenderer_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSliderRenderer (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:58#NumberSliderRenderer
pub fn p_NumberSlider_NumberSliderRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_multipleOf: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_min: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_max: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_enumVal: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_constVal: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_defaultVal: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_minItems: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_maxItems: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_hasMulti: V = V::Undef;
    let mut v_canAdd: V = V::Undef;
    let mut v_r_20: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_listMode: V = V::Undef;
    let mut v_t_27: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_marksLabel: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_valuetext: V = V::Undef;
    let mut v_marksValues: V = V::Undef;
    let mut v_t_31: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_marks: V = V::Undef;
    let mut v_called_35: V = V::Undef;
    let mut v_called_34: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_t_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_opt_46: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_opt_49: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_port_51: V = V::Undef;
    let mut v_port_52: V = V::Undef;
    let mut v_t_54: V = V::Undef;
    let mut v_port_53: V = V::Undef;
    let mut v_port_55: V = V::Undef;
    let mut v_field_56: V = V::Undef;
    let mut v_t_58: V = V::Undef;
    let mut v_port_57: V = V::Undef;
    let mut v_t_60: V = V::Undef;
    let mut v_port_59: V = V::Undef;
    let mut v_port_61: V = V::Undef;
    let mut v_t_65: V = V::Undef;
    let mut v_port_62: V = V::Undef;
    let mut v_port_63: V = V::Undef;
    let mut v_t_64: V = V::Undef;
    let mut v_t_70: V = V::Undef;
    let mut v_t_69: V = V::Undef;
    let mut v_port_66: V = V::Undef;
    let mut v_port_67: V = V::Undef;
    let mut v_t_68: V = V::Undef;
    let mut v_prop_71: V = V::Undef;
    let mut v_port_72: V = V::Undef;
    let mut v_port_73: V = V::Undef;
    let mut v_t_74: V = V::Undef;
    let mut v_port_75: V = V::Undef;
    let mut v_prop_76: V = V::Undef;
    let mut v_port_77: V = V::Undef;
    let mut v_port_78: V = V::Undef;
    let mut v_port_79: V = V::Undef;
    let mut v_port_80: V = V::Undef;
    let mut v_port_81: V = V::Undef;
    let mut v_t_82: V = V::Undef;
    let mut v_port_83: V = V::Undef;
    let mut v_port_84: V = V::Undef;
    let mut v_port_85: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("multipleOf"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("multipleOf"))?;
    v_multipleOf = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("min"))?;
    v_min = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("max"))?;
    v_max = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("enumVal"))?;
    v_enumVal = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("constVal"))?;
    v_constVal = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("defaultVal"))?;
    v_defaultVal = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_12.clone();
    v_part_13 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_13.clone();
    v_part_14 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_14.clone();
    v_part_15 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_15.clone();
    v_part_16 = member(v_arg_0, &crate::lit!("minItems"))?;
    v_minItems = v_part_16.clone();
    v_part_17 = member(v_arg_0, &crate::lit!("maxItems"))?;
    v_maxItems = v_part_17.clone();
    v_port_18 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_18.clone();
    v_port_19 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("type")], "schema.get")?;
    v_type = v_port_19.clone();
    v_hasMulti = V::Bool(false);
    v_canAdd = V::Bool(false);
    v_r_20 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("array")])?;
    v_t_23 = v_r_20.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_23)))) {
        v_t_22 = not(&V::Bool(truthy(&v_type)));
        if truthy(&v_t_22) {
            v_port_21 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
            v_t_22 = v_port_21.clone();
        }
        v_t_23 = v_t_22.clone();
    }
    v_listMode = v_t_23.clone();
    if truthy(&V::Bool(truthy(&v_listMode))) {
        v_hasMulti = { let t = is_undefined(&v_maxItems); if truthy(&t) { t } else { (match (&v_minItems, &v_maxItems,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &v_minItems, &v_maxItems)? }) } };
        v_t_27 = is_undefined(&v_maxItems);
        if truthy(&not(&v_t_27)) {
            v_port_24 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
            v_t_26 = not(&V::Bool(truthy(&v_port_24)));
            if truthy(&not(&v_t_26)) {
                v_port_25 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
                v_t_26 = (if truthy(&V::Bool(truthy(&v_port_25))) { compare("lt", &member(&v_value, &crate::lit!("size"))?, &v_maxItems)? } else { v_port_25.clone() });
            }
            v_t_27 = v_t_26.clone();
        }
        v_canAdd = v_t_27.clone();
    }
    v_port_28 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("marksLabel")])], "schema.getIn")?;
    v_marksLabel = v_port_28.clone();
    v_port_29 = adapters::port("react.useCallback", &[proc_value(p_NumberSlider_NumberSliderRenderer_lambda_261, vec![v_marksLabel.clone()], ""), arr(vec![v_marksLabel.clone()])], "React.useCallback")?;
    v_valuetext = v_port_29.clone();
    v_marksValues = v_constVal.clone();
    v_t_31 = not(&V::Bool(strict_eq(&type_of(&v_marksValues), &crate::lit!("number"))));
    if truthy(&v_t_31) {
        v_port_30 = adapters::port("immutable.List.isList", &[v_marksValues.clone()], "List.isList")?;
        v_t_31 = not(&V::Bool(truthy(&v_port_30)));
    }
    if truthy(&V::Bool(truthy(&v_t_31))) {
        v_marksValues = v_enumVal.clone();
        v_port_32 = adapters::port("immutable.List.isList", &[v_marksValues.clone()], "List.isList")?;
        if truthy(&not(&V::Bool(truthy(&v_port_32)))) {
            v_port_33 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("marks")])], "schema.getIn")?;
            v_marksValues = v_port_33.clone();
        }
    }
    v_marks = arr(vec![]);
    if truthy(&not(&is_undefined(&v_marksValues))) {
        if truthy(&V::Bool(strict_eq(&type_of(&v_marksValues), &crate::lit!("number")))) {
            v_called_35 = call_text(&v_valuetext, &[v_marksValues.clone()], "valuetext")?;
            v_called_34 = method_call(&v_marks, &crate::lit!("push"), &[obj(vec![("value", v_marksValues.clone()), ("label", v_called_35.clone())])], false, false, "marks.push")?;
        } else {
            v_port_36 = adapters::port("immutable.List.isList", &[v_marksValues.clone()], "List.isList")?;
            if truthy(&V::Bool(truthy(&v_port_36))) {
                v_port_37 = adapters::port("immutable.forEach", &[v_marksValues.clone(), proc_value(p_NumberSlider_NumberSliderRenderer_lambda_262, vec![v_marks.clone(), v_valuetext.clone()], "")], "marksValues.forEach")?;
            }
        }
    }
    v_port_38 = adapters::port("react.value.Fragment", &[], "")?;
    v_port_39 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
    v_t_40 = not(&V::Bool(truthy(&v_valid)));
    v_port_41 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
    v_port_42 = adapters::port("framework.element", &[v_port_39.clone(), obj(vec![("id", add(&crate::lit!("uis-"), &v_uid)?), ("gutterBottom", V::Bool(true)), ("color", (if truthy(&V::Bool(truthy(&(if truthy(&v_t_40) { v_showValidity.clone() } else { v_t_40.clone() })))) { crate::lit!("error") } else { V::Undef }))]), v_port_41.clone(), (if truthy(&V::Bool(truthy(&v_required))) { crate::lit!(" *") } else { V::Null })], "")?;
    v_port_43 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    v_port_44 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("view")], "schema.get")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_port_44, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_44) } }) {
        v_opt_46 = V::Undef;
    } else {
        v_port_45 = adapters::port("immutable.get", &[v_port_44.clone(), crate::lit!("mt")], "")?;
        v_opt_46 = v_port_45.clone();
    }
    v_port_47 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("view")], "schema.get")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_port_47, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_47) } }) {
        v_opt_49 = V::Undef;
    } else {
        v_port_48 = adapters::port("immutable.get", &[v_port_47.clone(), crate::lit!("mb")], "")?;
        v_opt_49 = v_port_48.clone();
    }
    v_port_50 = adapters::port("@mui/material/Slider.value.Slider", &[], "")?;
    v_port_51 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("tooltip")])], "schema.getIn")?;
    v_port_52 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("track")])], "schema.getIn")?;
    if truthy(&V::Bool(truthy(&length_of(&v_marks)))) {
        v_t_54 = v_marks.clone();
    } else {
        v_port_53 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("marks")])], "schema.getIn")?;
        v_t_54 = v_port_53.clone();
    }
    v_port_55 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("size")])], "schema.getIn")?;
    v_field_56 = (if truthy(&V::Bool(truthy(&v_hasMulti))) { proc_value(p_NumberSlider_NumberSliderRenderer_lambda_263, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "") } else { V::Undef });
    v_t_58 = (if truthy(&V::Bool(truthy(&v_hasMulti))) { v_value.clone() } else { v_hasMulti.clone() });
    if truthy(&V::Bool(truthy(&v_t_58))) {
        v_port_57 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
        v_t_58 = v_port_57.clone();
    }
    if truthy(&V::Bool(truthy(&v_listMode))) {
        v_t_60 = v_value.clone();
        if truthy(&V::Bool(truthy(&v_t_60))) {
            v_port_59 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
            v_t_60 = v_port_59.clone();
        }
        if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_t_60))) { member(&v_value, &crate::lit!("size"))? } else { v_t_60.clone() })))) {
            v_port_61 = adapters::port("immutable.toJS", &[v_value.clone()], "value.toJS")?;
            v_t_65 = v_port_61.clone();
        } else {
            v_port_62 = adapters::port("immutable.List.isList", &[v_defaultVal.clone()], "List.isList")?;
            if truthy(&V::Bool(truthy(&v_port_62))) {
                v_port_63 = adapters::port("immutable.toJS", &[v_defaultVal.clone()], "defaultVal.toJS")?;
                v_t_64 = v_port_63.clone();
            } else {
                v_t_64 = v_defaultVal.clone();
            }
            v_t_65 = v_t_64.clone();
        }
        v_t_70 = v_t_65.clone();
    } else {
        if truthy(&V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("number")))) {
            v_t_69 = v_value.clone();
        } else {
            v_port_66 = adapters::port("immutable.List.isList", &[v_defaultVal.clone()], "List.isList")?;
            if truthy(&V::Bool(truthy(&v_port_66))) {
                v_port_67 = adapters::port("immutable.toJS", &[v_defaultVal.clone()], "defaultVal.toJS")?;
                v_t_68 = v_port_67.clone();
            } else {
                v_t_68 = v_defaultVal.clone();
            }
            v_t_69 = v_t_68.clone();
        }
        v_t_70 = v_t_69.clone();
    }
    v_prop_71 = proc_value(p_NumberSlider_NumberSliderRenderer_lambda_264, vec![v_listMode.clone(), v_schema.clone(), v_onChange.clone(), v_storeKeys.clone(), v_required.clone()], "");
    v_port_72 = adapters::port("framework.element", &[v_port_50.clone(), obj(vec![("getAriaValueText", v_valuetext.clone()), ("aria-labelledby", add(&crate::lit!("uis-"), &v_uid)?), ("valueLabelDisplay", v_port_51.clone()), ("step", (if truthy(&{ let t = not(&is_undefined(&v_enumVal)); if truthy(&t) { t } else { not(&is_undefined(&v_constVal)) } }) { V::Null } else { v_multipleOf.clone() })), ("track", v_port_52.clone()), ("marks", v_t_54.clone()), ("size", v_port_55.clone()), ("min", v_min.clone()), ("max", v_max.clone()), ("slots", obj(vec![("thumb", declared_value(proc_value(p_NumberSlider_ThumbComponent, vec![], "ThumbComponent"), p_NumberSlider_ThumbComponent as ProcFn))])), ("slotProps", obj(vec![("thumb", obj(vec![("onDelete", v_field_56.clone()), ("canDelete", V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_t_58))) { compare("gt", &member(&v_value, &crate::lit!("size"))?, &v_minItems)? } else { v_t_58.clone() }))))]))])), ("value", v_t_70.clone()), ("onChange", v_prop_71.clone())])], "")?;
    v_port_73 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_t_74 = not(&V::Bool(truthy(&v_port_73)));
    if truthy(&V::Bool(truthy(&(if truthy(&v_t_74) { v_hasMulti.clone() } else { v_t_74.clone() })))) {
        v_port_75 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
        v_prop_76 = proc_value(p_NumberSlider_NumberSliderRenderer_lambda_265, vec![v_onChange.clone(), v_storeKeys.clone(), v_min.clone(), v_defaultVal.clone(), v_schema.clone(), v_required.clone()], "");
        v_port_77 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.add-number"))])], "")?;
        v_port_78 = adapters::port("@mui/icons-material/Add.value.Add", &[], "")?;
        v_port_79 = adapters::port("framework.element", &[v_port_78.clone(), obj(vec![("fontSize", crate::lit!("inherit"))])], "")?;
        v_port_80 = adapters::port("framework.element", &[declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), obj(vec![("title", v_port_77.clone())]), v_port_79.clone()], "")?;
        v_port_81 = adapters::port("framework.element", &[v_port_75.clone(), obj(vec![("size", crate::lit!("small")), ("disabled", not(&V::Bool(truthy(&v_canAdd)))), ("style", obj(vec![("margin", crate::lit!("auto 6px"))])), ("onClick", v_prop_76.clone())]), v_port_80.clone()], "")?;
        v_t_82 = v_port_81.clone();
    } else {
        v_t_82 = V::Null;
    }
    v_port_83 = adapters::port("framework.element", &[v_port_43.clone(), obj(vec![("style", obj(vec![("display", crate::lit!("flex"))])), ("mt", v_opt_46.clone()), ("mb", v_opt_49.clone())]), v_port_72.clone(), v_t_82.clone()], "")?;
    v_port_84 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_85 = adapters::port("framework.element", &[v_port_38.clone(), V::Null, v_port_42.clone(), v_port_83.clone(), v_port_84.clone()], "")?;
    return Ok(v_port_85.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_125 (packages/ds-material/src/Widgets/OptionsBoolean/OptionsBoolean.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/OptionsBoolean/OptionsBoolean.tsx:53#ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_125
pub fn p_ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_125(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", proc_value(p_ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_125_lambda_266, vec![], "updater")), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// OptionsCheckValues (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:95#OptionsCheckValues (made once)
pub fn p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValues_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValues_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValues_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase, vec![], "OptionsCheckValuesBase"), p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase as ProcFn)])?;
        v_r_2 = p_extractValue_extractValue(&[], &[v_r_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValues_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValues_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_126 (packages/ds-material/src/Widgets/OptionsRadio/OptionsRadio.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/OptionsRadio/OptionsRadio.tsx:45#ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_126
pub fn p_ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_126(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_activeValue = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_keysToName = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 4) };
    let mut v_onChange = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 5) };
    let mut v_required = if bound.is_empty() { arg(args, 8) } else { bound_arg(bound, 6) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_text: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_fallback: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_context: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_valueSchema: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_prop_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_opt_15: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("text"))?;
    v_text = v_part_3.clone();
    v_part_4 = member(&v_arg_0, &crate::lit!("fallback"))?;
    v_fallback = v_part_4.clone();
    v_part_5 = member(&v_arg_0, &crate::lit!("context"))?;
    v_context = v_part_5.clone();
    v_part_6 = member(&v_arg_0, &crate::lit!("schema"))?;
    v_valueSchema = v_part_6.clone();
    v_port_7 = adapters::port("@mui/material/FormControlLabel.value.FormControlLabel", &[], "")?;
    v_called_8 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], false, false, "schema.get")?;
    v_port_9 = adapters::port("@mui/material/Radio.value.Radio", &[], "")?;
    v_called_10 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], false, false, "schema.get")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_keysToName, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_keysToName) } }) {
        v_called_11 = V::Undef;
    } else {
        v_called_11 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_prop_12 = proc_value(p_ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_126_lambda_267, vec![v_valueSchema.clone(), v_onChange.clone(), v_storeKeys.clone(), v_required.clone(), v_value.clone()], "");
    v_port_13 = adapters::port("framework.element", &[v_port_9.clone(), obj(vec![("value", v_value.clone()), ("disabled", v_called_10.clone()), ("checked", V::Bool(strict_eq(&v_value, &v_activeValue))), ("name", v_called_11.clone()), ("onChange", v_prop_12.clone())])], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchema) } }) {
        v_opt_15 = V::Undef;
    } else {
        v_called_14 = method_call(&v_valueSchema, &crate::lit!("get"), &[crate::lit!("t")], true, false, "valueSchema?.get")?;
        v_opt_15 = v_called_14.clone();
    }
    v_port_16 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("schema", v_opt_15.clone()), ("text", v_text.clone()), ("context", v_context.clone()), ("fallback", v_fallback.clone())])], "")?;
    v_port_17 = adapters::port("framework.element", &[v_port_7.clone(), obj(vec![("key", v_i.clone()), ("disabled", v_called_8.clone()), ("control", v_port_13.clone()), ("label", v_port_16.clone())])], "")?;
    return Ok(v_port_17.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_Select_Select_Select_lambda_127 (packages/ds-material/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Select/Select.tsx:47#ds_material_src_Widgets_Select_Select_Select_lambda_127
pub fn p_ds_material_src_Widgets_Select_Select_Select_lambda_127(bound: &[V], args: &[V]) -> R {
    let mut v_selected = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_valueSchemas = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_t = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_opt_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_valueSchema: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_Translated: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchemas) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_called_1 = method_call(&v_valueSchemas, &crate::lit!("find"), &[proc_value(p_ds_material_src_Widgets_Select_Select_Select_lambda_127_lambda_268, vec![v_selected.clone()], "")], true, false, "valueSchemas?.find")?;
        v_opt_2 = v_called_1.clone();
    }
    v_valueSchema = v_opt_2.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchema) } }) {
        v_opt_5 = V::Undef;
    } else if truthy(&{ let t = V::Bool(strict_eq(&member(&v_valueSchema, &crate::lit!("schema"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_valueSchema, &crate::lit!("schema"))?) } }) {
        v_opt_5 = V::Undef;
    } else {
        v_called_4 = method_call(&member(&v_valueSchema, &crate::lit!("schema"))?, &crate::lit!("get"), &[crate::lit!("t")], true, false, "valueSchema?.schema?.get")?;
        v_opt_5 = v_called_4.clone();
    }
    v_called_3 = call_text(&v_t, &[v_selected.clone(), (if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchema) } }) { V::Undef } else { member(&v_valueSchema, &crate::lit!("context"))? }), v_opt_5.clone()], "t")?;
    v_Translated = v_called_3.clone();
    return Ok((if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_Translated), &crate::lit!("string"))); if truthy(&t) { t } else { V::Bool(strict_eq(&type_of(&v_Translated), &crate::lit!("number"))) } }) { v_Translated.clone() } else { (if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchema) } }) { V::Undef } else { member(&v_valueSchema, &crate::lit!("fallback"))? }) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_Select_Select_Select_lambda_128 (packages/ds-material/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Select/Select.tsx:55#ds_material_src_Widgets_Select_Select_Select_lambda_128
pub fn p_ds_material_src_Widgets_Select_Select_Select_lambda_128(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_called_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_called_1 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], false, false, "schema.get")?;
    v_t_3 = not(&V::Bool(truthy(&v_called_1)));
    if truthy(&v_t_3) {
        v_called_2 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj(vec![("value", member(&member(&v_e, &crate::lit!("target"))?, &crate::lit!("value"))?)]))])], "onChange")?;
        v_t_3 = v_called_2.clone();
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_Select_Select_Select_lambda_129 (packages/ds-material/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Select/Select.tsx:69#ds_material_src_Widgets_Select_Select_Select_lambda_129
pub fn p_ds_material_src_Widgets_Select_Select_Select_lambda_129(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_value = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_denseOptions = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_text: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_fallback: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_context: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_opt_9: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_opt_11: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("text"))?;
    v_text = v_part_3.clone();
    v_part_4 = member(&v_arg_0, &crate::lit!("fallback"))?;
    v_fallback = v_part_4.clone();
    v_part_5 = member(&v_arg_0, &crate::lit!("context"))?;
    v_context = v_part_5.clone();
    v_part_6 = member(&v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_6.clone();
    v_port_7 = adapters::port("@mui/material/MenuItem.value.MenuItem", &[], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_9 = V::Undef;
    } else {
        v_called_8 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("readOnly")], true, false, "schema?.get")?;
        v_opt_9 = v_called_8.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_11 = V::Undef;
    } else {
        v_called_10 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("t")], true, false, "schema?.get")?;
        v_opt_11 = v_called_10.clone();
    }
    v_port_12 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("schema", v_opt_11.clone()), ("text", v_text.clone()), ("context", v_context.clone()), ("fallback", v_fallback.clone())])], "")?;
    v_port_13 = adapters::port("framework.element", &[v_port_7.clone(), obj(vec![("key", add(&add(&v_value, &crate::lit!("-"))?, &v_i)?), ("value", v_value.clone()), ("dense", v_denseOptions.clone()), ("disabled", v_opt_9.clone())]), v_port_12.clone()], "")?;
    return Ok(v_port_13.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130 (packages/ds-material/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Select/SelectMulti.tsx:54#ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130
pub fn p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130(bound: &[V], args: &[V]) -> R {
    let mut v_selected = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_valueSchemas = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_t = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_sel: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_sel = v_selected.clone();
    v_port_1 = adapters::port("immutable.map", &[v_sel.clone(), proc_value(p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130_lambda_269, vec![v_valueSchemas.clone(), v_t.clone()], "")], "sel.map")?;
    v_port_2 = adapters::port("immutable.join", &[v_port_1.clone(), crate::lit!(", ")], "")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_131 (packages/ds-material/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Select/SelectMulti.tsx:65#ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_131
pub fn p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_131(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_port_1: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_t_5 = not(&V::Bool(truthy(&v_port_1)));
    if truthy(&v_t_5) {
        v_port_3 = adapters::port("immutable.List", &[member(&member(&v_e, &crate::lit!("target"))?, &crate::lit!("value"))?], "List")?;
        v_r_4 = p_sortScalarList_sortScalarList(&[], &[v_port_3.clone()])?;
        v_called_2 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj(vec![("value", v_r_4.clone())]))])], "onChange")?;
        v_t_5 = v_called_2.clone();
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_132 (packages/ds-material/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Select/SelectMulti.tsx:79#ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_132
pub fn p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_132(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_value = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_denseOptions = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_currentValue = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_text: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_fallback: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_context: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_opt_9: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_t_15: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_opt_20: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("text"))?;
    v_text = v_part_3.clone();
    v_part_4 = member(&v_arg_0, &crate::lit!("fallback"))?;
    v_fallback = v_part_4.clone();
    v_part_5 = member(&v_arg_0, &crate::lit!("context"))?;
    v_context = v_part_5.clone();
    v_part_6 = member(&v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_6.clone();
    v_port_7 = adapters::port("@mui/material/MenuItem.value.MenuItem", &[], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_9 = V::Undef;
    } else {
        v_port_8 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema?.get")?;
        v_opt_9 = v_port_8.clone();
    }
    v_port_10 = adapters::port("@mui/material/Checkbox.value.Checkbox", &[], "")?;
    v_port_11 = adapters::port("immutable.List.isList", &[v_currentValue.clone()], "List.isList")?;
    v_t_13 = v_port_11.clone();
    if truthy(&V::Bool(truthy(&v_t_13))) {
        v_port_12 = adapters::port("immutable.contains", &[v_currentValue.clone(), v_value.clone()], "currentValue.contains")?;
        v_t_13 = v_port_12.clone();
    }
    v_t_16 = v_t_13.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_16)))) {
        v_t_15 = V::Bool(strict_eq(&kind_of(&v_currentValue), &crate::lit!("list")));
        if truthy(&v_t_15) {
            v_port_14 = adapters::port("immutable.includes", &[v_currentValue.clone(), v_value.clone()], "currentValue.includes")?;
            v_t_15 = v_port_14.clone();
        }
        v_t_16 = v_t_15.clone();
    }
    v_port_17 = adapters::port("framework.element", &[v_port_10.clone(), obj(vec![("checked", v_t_16.clone())])], "")?;
    v_port_18 = adapters::port("@mui/material/ListItemText.value.ListItemText", &[], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_20 = V::Undef;
    } else {
        v_port_19 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("t")], "schema?.get")?;
        v_opt_20 = v_port_19.clone();
    }
    v_port_21 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("schema", v_opt_20.clone()), ("text", v_text.clone()), ("context", v_context.clone()), ("fallback", v_fallback.clone())])], "")?;
    v_port_22 = adapters::port("framework.element", &[v_port_18.clone(), obj(vec![("primary", v_port_21.clone())])], "")?;
    v_port_23 = adapters::port("framework.element", &[v_port_7.clone(), obj(vec![("key", add(&add(&v_value, &crate::lit!("-"))?, &v_i)?), ("value", v_value.clone()), ("dense", v_denseOptions.clone()), ("disabled", v_opt_9.clone())]), v_port_17.clone(), v_port_22.clone()], "")?;
    return Ok(v_port_23.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SelectChips_SelectChipsBase_lambda_133 (packages/ds-material/src/Widgets/SelectChips/SelectChips.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/SelectChips/SelectChips.tsx:33#SelectChips_SelectChipsBase_lambda_133
pub fn p_SelectChips_SelectChipsBase_lambda_133(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_currentValue = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_onChange = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_required = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_value = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 5) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_itemValue: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_text: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_fallback: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_context: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_itemSchema: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_opt_9: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_opt_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_opt_16: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_prop_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    v_itemValue = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("text"))?;
    v_text = v_part_3.clone();
    v_part_4 = member(&v_arg_0, &crate::lit!("fallback"))?;
    v_fallback = v_part_4.clone();
    v_part_5 = member(&v_arg_0, &crate::lit!("context"))?;
    v_context = v_part_5.clone();
    v_part_6 = member(&v_arg_0, &crate::lit!("schema"))?;
    v_itemSchema = v_part_6.clone();
    v_port_7 = adapters::port("@mui/material/Chip.value.Chip", &[], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_itemSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_itemSchema) } }) {
        v_opt_9 = V::Undef;
    } else {
        v_port_8 = adapters::port("immutable.get", &[v_itemSchema.clone(), crate::lit!("t")], "itemSchema?.get")?;
        v_opt_9 = v_port_8.clone();
    }
    v_port_10 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("schema", v_opt_9.clone()), ("text", v_text.clone()), ("context", v_context.clone()), ("fallback", v_fallback.clone())])], "")?;
    v_port_11 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("size")])], "schema.getIn")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_currentValue, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_currentValue) } }) {
        v_opt_13 = V::Undef;
    } else {
        v_port_12 = adapters::port("immutable.indexOf", &[v_currentValue.clone(), v_itemValue.clone()], "currentValue?.indexOf")?;
        v_opt_13 = v_port_12.clone();
    }
    v_port_14 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_t_17 = v_port_14.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_17)))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_itemSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_itemSchema) } }) {
            v_opt_16 = V::Undef;
        } else {
            v_port_15 = adapters::port("immutable.get", &[v_itemSchema.clone(), crate::lit!("readOnly")], "itemSchema?.get")?;
            v_opt_16 = v_port_15.clone();
        }
        v_t_17 = v_opt_16.clone();
    }
    v_port_18 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("color")])], "schema.getIn")?;
    v_prop_19 = proc_value(p_SelectChips_SelectChipsBase_lambda_133_lambda_270, vec![v_schema.clone(), v_itemSchema.clone(), v_onChange.clone(), v_storeKeys.clone(), v_required.clone(), v_value.clone(), v_itemValue.clone()], "");
    v_port_20 = adapters::port("framework.element", &[v_port_7.clone(), obj(vec![("key", v_itemValue.clone()), ("label", v_port_10.clone()), ("style", obj(vec![("marginRight", n(4.0_f64)), ("marginBottom", n(4.0_f64))])), ("size", (if truthy(&V::Bool(strict_eq(&v_port_11, &crate::lit!("medium")))) { crate::lit!("medium") } else { crate::lit!("small") })), ("variant", (if truthy(&V::Bool(strict_eq(&v_opt_13, &n(-1.0_f64)))) { crate::lit!("outlined") } else { crate::lit!("filled") })), ("disabled", v_t_17.clone()), ("color", (if truthy(&V::Bool(truthy(&v_port_18))) { v_port_18.clone() } else { crate::lit!("primary") })), ("onClick", v_prop_19.clone())])], "")?;
    return Ok(v_port_20.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase_lambda_134 (packages/ds-material/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/SimpleList/SimpleList.tsx:47#ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase_lambda_134
pub fn p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase_lambda_134(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_index = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-delete")), ("index", v_index.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner_lambda_135 (packages/ds-material/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/SimpleList/SimpleList.tsx:134#ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner_lambda_135
pub fn p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner_lambda_135(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-add")), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRowRendererMemo (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Table/Table.tsx:8#TableRowRendererMemo (made once)
pub fn p_Table_TableRowRendererMemo_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("Table_TableRowRendererMemo_value"))?) {
        return Ok(property(&v_app, &crate::lit!("Table_TableRowRendererMemo_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_TableRowRenderer_TableRowRenderer, vec![], "TableRowRenderer"), p_TableRowRenderer_TableRowRenderer as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("Table_TableRowRendererMemo_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("Table_TableRowRendererMemo_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableHeaderMemo (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Table/Table.tsx:7#TableHeaderMemo (made once)
pub fn p_Table_TableHeaderMemo_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("Table_TableHeaderMemo_value"))?) {
        return Ok(property(&v_app, &crate::lit!("Table_TableHeaderMemo_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_TableHeader_TableHeader, vec![], "TableHeader"), p_TableHeader_TableHeader as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("Table_TableHeaderMemo_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("Table_TableHeaderMemo_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// rowsPerPageDefault (made once)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Table/Table.tsx:10#rowsPerPageDefault (made once)
pub fn p_Table_rowsPerPageDefault_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("Table_rowsPerPageDefault_value"))?) {
        return Ok(property(&v_app, &crate::lit!("Table_rowsPerPageDefault_value"))?);
    } else {
        v_port_1 = adapters::port("immutable.List", &[arr(vec![n(5.0_f64), n(10.0_f64), n(25.0_f64)])], "List")?;
        let _ = put(&v_app, &crate::lit!("Table_rowsPerPageDefault_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("Table_rowsPerPageDefault_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_TextField_TextField_StringRenderer_lambda_136 (packages/ds-material/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextField/TextField.tsx:105#ds_material_src_Widgets_TextField_TextField_StringRenderer_lambda_136
pub fn p_ds_material_src_Widgets_TextField_TextField_StringRenderer_lambda_136(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_called_1 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?;
    v_r_2 = p_forbidInvalidNumber_forbidInvalidNumber(&[], &[member(&v_e, &crate::lit!("nativeEvent"))?, v_called_1.clone()])?;
    return Ok(v_r_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_TextField_TextField_StringRenderer_lambda_137 (packages/ds-material/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextField/TextField.tsx:111#ds_material_src_Widgets_TextField_TextField_StringRenderer_lambda_137
pub fn p_ds_material_src_Widgets_TextField_TextField_StringRenderer_lambda_137(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_val: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_schemaType: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_newVal: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    v_val = member(&member(&v_e, &crate::lit!("target"))?, &crate::lit!("value"))?;
    v_called_1 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?;
    v_schemaType = v_called_1.clone();
    v_r_2 = p_convertStringToNumber_convertStringToNumber(&[], &[v_val.clone(), v_schemaType.clone()])?;
    v_newVal = v_r_2.clone();
    v_r_3 = p_schemaTypeIs_schemaTypeIsNumeric(&[], &[v_schemaType.clone()])?;
    v_t_4 = (if truthy(&V::Bool(truthy(&v_r_3))) { V::Bool(strict_eq(&v_newVal, &crate::lit!(""))) } else { v_r_3.clone() });
    if truthy(&{ let t = V::Bool(truthy(&v_t_4)); if truthy(&t) { V::Bool(truthy(&member(&member(&member(&v_e, &crate::lit!("target"))?, &crate::lit!("validity"))?, &crate::lit!("badInput"))?)) } else { t } }) {
        return Ok(V::Undef);
    } else {
        v_called_5 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj(vec![("value", v_newVal.clone())]))])], "onChange")?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_TextField_TextField_NumberRenderer_lambda_138 (packages/ds-material/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextField/TextField.tsx:164#ds_material_src_Widgets_TextField_TextField_NumberRenderer_lambda_138
pub fn p_ds_material_src_Widgets_TextField_TextField_NumberRenderer_lambda_138(bound: &[V], args: &[V]) -> R {
    let mut v_schemaType = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_inputPropsProps = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_steps = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_schemaTypeIs_schemaTypeIs(&[], &[v_schemaType.clone(), crate::lit!("number")])?;
    if truthy(&{ let t = V::Bool(truthy(&v_r_1)); if truthy(&t) { is_undefined(&member(&v_inputPropsProps, &crate::lit!("step"))?) } else { t } }) {
        return Ok(merge_maps(&arr(vec![v_inputPropsProps.clone(), obj(vec![("step", v_steps.clone())])]))?);
    } else {
        return Ok(v_inputPropsProps.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextFieldCell_StringRendererCell_lambda_139 (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldCell/TextFieldCell.tsx:119#TextFieldCell_StringRendererCell_lambda_139
pub fn p_TextFieldCell_StringRendererCell_lambda_139(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_called_1 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?;
    v_r_2 = p_forbidInvalidNumber_forbidInvalidNumber(&[], &[member(&v_e, &crate::lit!("nativeEvent"))?, v_called_1.clone()])?;
    return Ok(v_r_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextFieldCell_StringRendererCell_lambda_140 (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldCell/TextFieldCell.tsx:124#TextFieldCell_StringRendererCell_lambda_140
pub fn p_TextFieldCell_StringRendererCell_lambda_140(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_val: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_schemaType: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_newVal: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    v_val = member(&member(&v_e, &crate::lit!("target"))?, &crate::lit!("value"))?;
    v_called_1 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?;
    v_schemaType = v_called_1.clone();
    v_r_2 = p_convertStringToNumber_convertStringToNumber(&[], &[v_val.clone(), v_schemaType.clone()])?;
    v_newVal = v_r_2.clone();
    v_r_3 = p_schemaTypeIs_schemaTypeIsNumeric(&[], &[v_schemaType.clone()])?;
    v_t_4 = (if truthy(&V::Bool(truthy(&v_r_3))) { V::Bool(strict_eq(&v_newVal, &crate::lit!(""))) } else { v_r_3.clone() });
    if truthy(&{ let t = V::Bool(truthy(&v_t_4)); if truthy(&t) { V::Bool(truthy(&member(&member(&member(&v_e, &crate::lit!("target"))?, &crate::lit!("validity"))?, &crate::lit!("badInput"))?)) } else { t } }) {
        return Ok(V::Undef);
    } else {
        v_called_5 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj(vec![("value", v_newVal.clone())]))])], "onChange")?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextFieldDebounced_StringRendererDebounced_lambda_141 (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldDebounced/TextFieldDebounced.tsx:44#TextFieldDebounced_StringRendererDebounced_lambda_141
pub fn p_TextFieldDebounced_StringRendererDebounced_lambda_141(bound: &[V], args: &[V]) -> R {
    let mut v_newVal = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj(vec![("value", v_newVal.clone())]))])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextFieldDebounced_StringRendererDebounced_lambda_142 (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldDebounced/TextFieldDebounced.tsx:93#TextFieldDebounced_StringRendererDebounced_lambda_142
pub fn p_TextFieldDebounced_StringRendererDebounced_lambda_142(bound: &[V], args: &[V]) -> R {
    let mut v_bubbleBounce = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_bubbleBounce, &[v_value.clone()], "bubbleBounce")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextFieldDebounced_StringRendererDebounced_lambda_143 (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldDebounced/TextFieldDebounced.tsx:99#TextFieldDebounced_StringRendererDebounced_lambda_143
pub fn p_TextFieldDebounced_StringRendererDebounced_lambda_143(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_called_1 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?;
    v_r_2 = p_forbidInvalidNumber_forbidInvalidNumber(&[], &[member(&v_e, &crate::lit!("nativeEvent"))?, v_called_1.clone()])?;
    return Ok(v_r_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextFieldDebounced_StringRendererDebounced_lambda_144 (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldDebounced/TextFieldDebounced.tsx:105#TextFieldDebounced_StringRendererDebounced_lambda_144
pub fn p_TextFieldDebounced_StringRendererDebounced_lambda_144(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_setBounceVal = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_val: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_schemaType: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_newVal: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    v_val = member(&member(&v_e, &crate::lit!("target"))?, &crate::lit!("value"))?;
    v_called_1 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?;
    v_schemaType = v_called_1.clone();
    v_r_2 = p_convertStringToNumber_convertStringToNumber(&[], &[v_val.clone(), v_schemaType.clone()])?;
    v_newVal = v_r_2.clone();
    v_r_3 = p_schemaTypeIs_schemaTypeIsNumeric(&[], &[v_schemaType.clone()])?;
    v_t_4 = (if truthy(&V::Bool(truthy(&v_r_3))) { V::Bool(strict_eq(&v_newVal, &crate::lit!(""))) } else { v_r_3.clone() });
    if truthy(&{ let t = V::Bool(truthy(&v_t_4)); if truthy(&t) { V::Bool(truthy(&member(&member(&member(&v_e, &crate::lit!("target"))?, &crate::lit!("validity"))?, &crate::lit!("badInput"))?)) } else { t } }) {
        return Ok(V::Undef);
    } else {
        v_called_5 = call_text(&v_setBounceVal, &[obj(vec![("changed", V::Bool(true)), ("value", v_newVal.clone())])], "setBounceVal")?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextFieldDebounced_NumberRendererDebounced_lambda_145 (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldDebounced/TextFieldDebounced.tsx:156#TextFieldDebounced_NumberRendererDebounced_lambda_145
pub fn p_TextFieldDebounced_NumberRendererDebounced_lambda_145(bound: &[V], args: &[V]) -> R {
    let mut v_schemaType = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_inputPropsProps = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_steps = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_schemaTypeIs_schemaTypeIs(&[], &[v_schemaType.clone(), crate::lit!("number")])?;
    if truthy(&{ let t = V::Bool(truthy(&v_r_1)); if truthy(&t) { is_undefined(&member(&v_inputPropsProps, &crate::lit!("step"))?) } else { t } }) {
        return Ok(merge_maps(&arr(vec![v_inputPropsProps.clone(), obj(vec![("step", v_steps.clone())])]))?);
    } else {
        return Ok(v_inputPropsProps.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useComputeIcon (packages/ds-material/src/Widgets/TextFieldIcon/TextFieldIcon.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldIcon/TextFieldIcon.tsx:7#useComputeIcon
pub fn p_TextFieldIcon_useComputeIcon(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_baseInputProps = args.get(1).unwrap_or(&V::Undef);
    let mut v_called_1: V = V::Undef;
    let mut v_icon: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_iconEnd: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_called_1 = method_call(v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("icon")])], false, false, "schema.getIn")?;
    v_icon = v_called_1.clone();
    v_called_2 = method_call(v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("iconEnd")])], false, false, "schema.getIn")?;
    v_iconEnd = v_called_2.clone();
    v_port_3 = adapters::port("react.useMemo", &[proc_value(p_TextFieldIcon_useComputeIcon_lambda_271, vec![(*v_baseInputProps).clone(), v_icon.clone(), v_iconEnd.clone()], ""), arr(vec![v_icon.clone(), v_iconEnd.clone(), (*v_baseInputProps).clone()])], "React.useMemo")?;
    return Ok(v_port_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetChipsRead_WidgetChipsReadBase_lambda_146 (packages/ds-material/src/WidgetsRead/WidgetChipsRead/WidgetChipsRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetChipsRead/WidgetChipsRead.tsx:34#WidgetChipsRead_WidgetChipsReadBase_lambda_146
pub fn p_WidgetChipsRead_WidgetChipsReadBase_lambda_146(bound: &[V], args: &[V]) -> R {
    let mut v_v = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_currentValue = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_opt_3: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_currentValue, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_currentValue) } }) {
        v_opt_3 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.get", &[v_v.clone(), crate::lit!("const")], "v.get")?;
        v_port_2 = adapters::port("immutable.indexOf", &[v_currentValue.clone(), v_port_1.clone()], "currentValue?.indexOf")?;
        v_opt_3 = v_port_2.clone();
    }
    return Ok(V::Bool(!strict_eq(&v_opt_3, &n(-1.0_f64))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetChipsRead_WidgetChipsReadBase_lambda_147 (packages/ds-material/src/WidgetsRead/WidgetChipsRead/WidgetChipsRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetChipsRead/WidgetChipsRead.tsx:48#WidgetChipsRead_WidgetChipsReadBase_lambda_147
pub fn p_WidgetChipsRead_WidgetChipsReadBase_lambda_147(bound: &[V], args: &[V]) -> R {
    let mut v_oneOfSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_readDense = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_r_12: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/Chip.value.Chip", &[], "")?;
    v_port_2 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("const")], "oneOfSchema.get")?;
    v_port_3 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("t")], "oneOfSchema.get")?;
    v_port_4 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("title")], "oneOfSchema.get")?;
    v_t_6 = v_port_4.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_6)))) {
        v_port_5 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("const")], "oneOfSchema.get")?;
        v_t_6 = v_port_5.clone();
    }
    v_port_7 = adapters::port("immutable.List", &[arr(vec![crate::lit!("title")])], "List")?;
    v_port_8 = adapters::port("immutable.Map", &[obj(vec![("relative", v_port_7.clone())])], "Map")?;
    v_port_9 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("title")], "oneOfSchema.get")?;
    v_t_13 = v_port_9.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_13)))) {
        v_port_10 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("const")], "oneOfSchema.get")?;
        v_port_11 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("tt")], "oneOfSchema.get")?;
        v_r_12 = p_beautify_beautifyKey(&[], &[v_port_10.clone(), v_port_11.clone()])?;
        v_t_13 = v_r_12.clone();
    }
    v_port_14 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("schema", v_port_3.clone()), ("text", v_t_6.clone()), ("context", v_port_8.clone()), ("fallback", v_t_13.clone())])], "")?;
    v_t_16 = not(&V::Bool(truthy(&v_readDense)));
    if truthy(&v_t_16) {
        v_port_15 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("size")])], "schema.getIn")?;
        v_t_16 = V::Bool(strict_eq(&v_port_15, &crate::lit!("medium")));
    }
    v_port_17 = adapters::port("framework.element", &[v_port_1.clone(), obj(vec![("key", v_port_2.clone()), ("label", v_port_14.clone()), ("style", obj(vec![("marginRight", n(4.0_f64)), ("marginBottom", (if truthy(&V::Bool(truthy(&v_readDense))) { n(2.0_f64) } else { n(4.0_f64) }))])), ("size", (if truthy(&V::Bool(truthy(&v_t_16))) { crate::lit!("medium") } else { crate::lit!("small") })), ("variant", crate::lit!("filled")), ("color", crate::lit!("primary"))])], "")?;
    return Ok(v_port_17.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MultiOptionsItems (made once)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx:50#MultiOptionsItems (made once)
pub fn p_WidgetOptionsRead_MultiOptionsItems_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("WidgetOptionsRead_MultiOptionsItems_value"))?) {
        return Ok(property(&v_app, &crate::lit!("WidgetOptionsRead_MultiOptionsItems_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_WidgetOptionsRead_MultiOptionsItemsBase, vec![], "MultiOptionsItemsBase"), p_WidgetOptionsRead_MultiOptionsItemsBase as ProcFn)])?;
        v_r_2 = p_extractValue_extractValue(&[], &[v_r_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("WidgetOptionsRead_MultiOptionsItems_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("WidgetOptionsRead_MultiOptionsItems_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SingleOptionItem (packages/ds-material/src/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx:57#SingleOptionItem
pub fn p_WidgetOptionsRead_SingleOptionItem(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_valueSchemas: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_dense: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_opt_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_activeSchema: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_opt_11: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("valueSchemas"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("valueSchemas"))?;
    v_valueSchemas = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("dense"))?;
    v_dense = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    if truthy(&is_undefined(&v_value)) {
        v_t_7 = V::Undef;
    } else {
        if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchemas) } }) {
            v_opt_6 = V::Undef;
        } else {
            v_port_5 = adapters::port("immutable.find", &[v_valueSchemas.clone(), proc_value(p_WidgetOptionsRead_SingleOptionItem_lambda_272, vec![v_value.clone()], "")], "valueSchemas?.find")?;
            v_opt_6 = v_port_5.clone();
        }
        v_t_7 = v_opt_6.clone();
    }
    v_activeSchema = v_t_7.clone();
    v_port_8 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
    v_t_9 = is_undefined(&v_value);
    if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_activeSchema))) { not(&is_undefined(&v_value)) } else { v_activeSchema.clone() })))) {
        if truthy(&{ let t = V::Bool(strict_eq(&member(&v_activeSchema, &crate::lit!("schema"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_activeSchema, &crate::lit!("schema"))?) } }) {
            v_opt_11 = V::Undef;
        } else {
            v_port_10 = adapters::port("immutable.get", &[member(&v_activeSchema, &crate::lit!("schema"))?, crate::lit!("t")], "activeSchema.schema?.get")?;
            v_opt_11 = v_port_10.clone();
        }
        v_port_12 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("schema", v_opt_11.clone()), ("text", member(&v_activeSchema, &crate::lit!("text"))?), ("context", member(&v_activeSchema, &crate::lit!("context"))?), ("fallback", member(&v_activeSchema, &crate::lit!("fallback"))?)])], "")?;
        v_t_14 = v_port_12.clone();
    } else {
        v_port_13 = adapters::port("framework.element", &[crate::lit!("span"), obj(vec![("style", obj(vec![("opacity", n(0.65_f64))]))]), crate::lit!("-")], "")?;
        v_t_14 = v_port_13.clone();
    }
    v_port_15 = adapters::port("framework.element", &[v_port_8.clone(), obj(vec![("variant", (if truthy(&V::Bool(truthy(&v_dense))) { crate::lit!("body2") } else { crate::lit!("body1") })), ("color", (if truthy(&V::Bool(truthy(&(if truthy(&v_t_9) { v_t_9.clone() } else { v_activeSchema.clone() })))) { V::Undef } else { crate::lit!("error") }))]), v_t_14.clone()], "")?;
    return Ok(v_port_15.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetTextFieldRead_StringRendererRead_lambda_148 (packages/ds-material/src/WidgetsRead/WidgetTextFieldRead/WidgetTextFieldRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetTextFieldRead/WidgetTextFieldRead.tsx:47#WidgetTextFieldRead_StringRendererRead_lambda_148
pub fn p_WidgetTextFieldRead_StringRendererRead_lambda_148(bound: &[V], args: &[V]) -> R {
    let mut v_line = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_lines = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_readDense = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
    v_port_2 = adapters::port("framework.element", &[v_port_1.clone(), obj(vec![("key", v_i.clone()), ("gutterBottom", compare("lt", &v_i, &arith("sub", &member(&v_lines, &crate::lit!("length"))?, &n(1.0_f64))?)?), ("variant", (if truthy(&V::Bool(truthy(&v_readDense))) { crate::lit!("body2") } else { crate::lit!("body1") }))]), v_line.clone()], "")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GridItemPlugin_GridItemPlugin_lambda_149 (packages/ds-material/src/GridItemPlugin/GridItemPlugin.tsx)
/// @origin @ui-schema/ds-material@0.0.0/GridItemPlugin/GridItemPlugin.tsx:58#GridItemPlugin_GridItemPlugin_lambda_149
pub fn p_GridItemPlugin_GridItemPlugin_lambda_149(bound: &[V], args: &[V]) -> R {
    let mut v_align = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(obj(vec![("textAlign", v_align.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableHeader_TableHeader_lambda_93_lambda_255 (packages/ds-material/src/BaseComponents/Table/TableHeader.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableHeader.tsx:49#TableHeader_TableHeader_lambda_93_lambda_255
pub fn p_TableHeader_TableHeader_lambda_93_lambda_255(bound: &[V], args: &[V]) -> R {
    let mut v_key = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_item = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_j = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_left_11: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_opt_8: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_opt_10: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    v_port_1 = adapters::port("react.value.Fragment", &[], "")?;
    v_port_2 = adapters::port("immutable.getIn", &[v_item.clone(), arr(vec![crate::lit!("properties"), v_key.clone()])], "item.getIn")?;
    v_port_3 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_j.clone()], "storeKeys.push")?;
    v_port_4 = adapters::port("immutable.push", &[v_port_3.clone(), v_key.clone()], "")?;
    v_port_5 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_port_2.clone()), ("storeKeys", v_port_4.clone())])], "")?;
    v_left_11 = v_i.clone();
    v_port_6 = adapters::port("immutable.get", &[v_item.clone(), crate::lit!("properties")], "item.get")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_port_6, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_6) } }) {
        v_opt_8 = V::Undef;
    } else {
        v_port_7 = adapters::port("immutable.keySeq", &[v_port_6.clone()], "")?;
        v_opt_8 = v_port_7.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_port_6, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_6) } }) {
        v_opt_10 = V::Undef;
    } else {
        v_port_9 = adapters::port("immutable.size", &[v_opt_8.clone()], "")?;
        v_opt_10 = v_port_9.clone();
    }
    v_port_12 = adapters::port("framework.element", &[v_port_1.clone(), obj(vec![("key", v_key.clone())]), v_port_5.clone(), (if truthy(&(match (&v_left_11, &v_opt_10,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < ((*scalar_1) - 1.0_f64))), _ => compare("lt", &v_left_11, &arith("sub", &v_opt_10, &n(1.0_f64))?)? })) { crate::lit!(", ") } else { crate::lit!("") })], "")?;
    return Ok(v_port_12.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRowActionDelete_TableRowActionDelete_lambda_103_lambda_256 (packages/ds-material/src/BaseComponents/Table/TableRowActionDelete.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRowActionDelete.tsx:35#TableRowActionDelete_TableRowActionDelete_lambda_103_lambda_256
pub fn p_TableRowActionDelete_TableRowActionDelete_lambda_103_lambda_256(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_showRows = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_setPage = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    if truthy(&{ let t = V::Bool(truthy(&v_value)); if truthy(&t) { V::Bool(!strict_eq(&v_showRows, &n(-1.0_f64))) } else { t } }) {
        v_called_3 = call_text(&v_setPage, &[proc_value(p_TableRowActionDelete_TableRowActionDelete_lambda_103_lambda_256_lambda_336, vec![v_value.clone(), v_showRows.clone()], "")], "setPage")?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetEngineMemo (made once)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRowRenderer.tsx:23#WidgetEngineMemo (made once)
pub fn p_TableRowRenderer_WidgetEngineMemo_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("TableRowRenderer_WidgetEngineMemo_value"))?) {
        return Ok(property(&v_app, &crate::lit!("TableRowRenderer_WidgetEngineMemo_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("TableRowRenderer_WidgetEngineMemo_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("TableRowRenderer_WidgetEngineMemo_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}


#[inline]
fn native_p_InfoRenderer_InfoRenderer_lambda_114_lambda_257(a0: bool) -> bool {
    (!a0)
}
/// InfoRenderer_InfoRenderer_lambda_114_lambda_257 (packages/ds-material/src/Component/InfoRenderer/InfoRenderer.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Component/InfoRenderer/InfoRenderer.tsx:53#InfoRenderer_InfoRenderer_lambda_114_lambda_257
pub fn p_InfoRenderer_InfoRenderer_lambda_114_lambda_257(bound: &[V], args: &[V]) -> R {
    if bound.is_empty() {
        if let Some(out) = (|| -> Option<bool> {
        let a0: bool = match args.get(0)? { V::Bool(v) => *v, _ => return None };
        Some(native_p_InfoRenderer_InfoRenderer_lambda_114_lambda_257(a0))
        })() { return Ok(V::Bool(out)); }
    }
    let v_o = args.get(0).unwrap_or(&V::Undef);
    return Ok(not(&V::Bool(truthy(v_o))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOptionsFromSchema_flattenSchemaOptions_lambda_258 (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.ts)
/// @origin @ui-schema/ds-material@0.0.0/Utils/useOptionsFromSchema/useOptionsFromSchema.ts:42#useOptionsFromSchema_flattenSchemaOptions_lambda_258
pub fn p_useOptionsFromSchema_flattenSchemaOptions_lambda_258(bound: &[V], args: &[V]) -> R {
    let mut v_subSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_tt = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("ttEnum")], "schema.get")?;
    v_r_2 = p_useOptionsFromSchema_flattenSchemaOptions(&[], &[v_subSchema.clone(), (if truthy(&{ let t = V::Bool(strict_eq(&v_port_1, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_1) } }) { v_tt.clone() } else { v_port_1.clone() })])?;
    return Ok(v_r_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOptionsFromSchema_flattenSchemaOptions_lambda_259 (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.ts)
/// @origin @ui-schema/ds-material@0.0.0/Utils/useOptionsFromSchema/useOptionsFromSchema.ts:50#useOptionsFromSchema_flattenSchemaOptions_lambda_259
pub fn p_useOptionsFromSchema_flattenSchemaOptions_lambda_259(bound: &[V], args: &[V]) -> R {
    let mut v_subSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_tt = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("ttEnum")], "schema.get")?;
    v_r_2 = p_useOptionsFromSchema_flattenSchemaOptions(&[], &[v_subSchema.clone(), (if truthy(&{ let t = V::Bool(strict_eq(&v_port_1, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_1) } }) { v_tt.clone() } else { v_port_1.clone() })])?;
    return Ok(v_r_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Accordions_AccordionStackBase_lambda_260 (packages/ds-material/src/Widgets/Accordions/Accordions.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Accordions/Accordions.tsx:47#Accordions_AccordionStackBase_lambda_260
pub fn p_Accordions_AccordionStackBase_lambda_260(bound: &[V], args: &[V]) -> R {
    let mut v_setOpen = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_ownKey = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setOpen, &[proc_value(p_Accordions_AccordionStackBase_lambda_260_lambda_337, vec![v_ownKey.clone()], "")], "setOpen")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider_NumberSliderRenderer_lambda_261 (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:77#NumberSlider_NumberSliderRenderer_lambda_261
pub fn p_NumberSlider_NumberSliderRenderer_lambda_261(bound: &[V], args: &[V]) -> R {
    let mut v_valueSingle = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_marksLabel = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    if truthy(&not(&V::Bool(truthy(&v_marksLabel)))) {
        return Ok(v_valueSingle.clone());
    } else {
        return Ok(add(&string_of(&v_valueSingle)?, &string_of(&v_marksLabel)?)?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider_NumberSliderRenderer_lambda_262 (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:95#NumberSlider_NumberSliderRenderer_lambda_262
pub fn p_NumberSlider_NumberSliderRenderer_lambda_262(bound: &[V], args: &[V]) -> R {
    let mut v_markValue = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_marks = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_valuetext = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_called_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_called_2 = call_text(&v_valuetext, &[v_markValue.clone()], "valuetext")?;
    v_called_1 = method_call(&v_marks, &crate::lit!("push"), &[obj(vec![("value", v_markValue.clone()), ("label", v_called_2.clone())])], false, false, "marks.push")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ThumbComponent (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:22#ThumbComponent
pub fn p_NumberSlider_ThumbComponent(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_onDelete: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_canDelete: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_p: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_done_8: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_hover: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_setHover: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_left_16: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("onDelete"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("onDelete"))?;
    v_onDelete = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("canDelete"))?;
    v_canDelete = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_4.clone();
    v_port_5 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("onDelete"), crate::lit!("canDelete"), crate::lit!("children")])], "")?;
    v_p = v_port_5.clone();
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
    v_hover = v_part_9.clone();
    v_part_11 = V::Undef;
    if truthy(&not(&v_done_8)) {
        v_port_12 = adapters::port("js.next", &[v_port_7.clone()], "")?;
        if truthy(&member(&v_port_12, &crate::lit!("done"))?) {
            v_done_8 = V::Bool(true);
        } else {
            v_part_11 = member(&v_port_12, &crate::lit!("value"))?;
        }
    }
    v_setHover = v_part_11.clone();
    if truthy(&not(&v_done_8)) {
        v_port_13 = adapters::port("js.iteratorClose", &[v_port_7.clone()], "")?;
    }
    v_port_14 = adapters::port("@mui/material/Slider.value.SliderThumb", &[], "")?;
    v_t_18 = (if truthy(&V::Bool(truthy(&v_onDelete))) { v_canDelete.clone() } else { v_onDelete.clone() });
    if truthy(&V::Bool(truthy(&v_t_18))) {
        v_t_17 = v_hover.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_17)))) {
            v_left_16 = n(-1.0_f64);
            v_port_15 = adapters::port("immutable.indexOf", &[member(&v_p, &crate::lit!("className"))?, crate::lit!("-active")], "p.className.indexOf")?;
            v_t_17 = V::Bool(!strict_eq(&v_left_16, &v_port_15));
        }
        v_t_18 = v_t_17.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_18))) {
        v_port_19 = adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?;
        v_port_20 = adapters::port("@mui/icons-material/Delete.value.Delete", &[], "")?;
        v_port_21 = adapters::port("framework.element", &[v_port_20.clone(), obj(vec![("fontSize", crate::lit!("inherit"))])], "")?;
        v_port_22 = adapters::port("framework.element", &[v_port_19.clone(), obj(vec![("size", crate::lit!("small")), ("style", obj(vec![("position", crate::lit!("absolute")), ("zIndex", n(100.0_f64)), ("bottom", n(-30.0_f64)), ("padding", n(6.0_f64))])), ("onClick", proc_value(p_NumberSlider_ThumbComponent_lambda_342, vec![v_onDelete.clone(), v_p.clone()], ""))]), v_port_21.clone()], "")?;
        v_t_23 = v_port_22.clone();
    } else {
        v_t_23 = V::Null;
    }
    v_port_24 = adapters::port("framework.element", &[v_port_14.clone(), merge_maps(&arr(vec![v_p.clone(), obj(vec![("onFocus", (if truthy(&V::Bool(truthy(&v_onDelete))) { proc_value(p_NumberSlider_ThumbComponent_lambda_338, vec![v_setHover.clone()], "") } else { V::Undef })), ("onBlur", (if truthy(&V::Bool(truthy(&v_onDelete))) { proc_value(p_NumberSlider_ThumbComponent_lambda_339, vec![v_setHover.clone()], "") } else { V::Undef })), ("onMouseEnter", (if truthy(&V::Bool(truthy(&v_onDelete))) { proc_value(p_NumberSlider_ThumbComponent_lambda_340, vec![v_setHover.clone()], "") } else { V::Undef })), ("onMouseLeave", (if truthy(&V::Bool(truthy(&v_onDelete))) { proc_value(p_NumberSlider_ThumbComponent_lambda_341, vec![v_setHover.clone()], "") } else { V::Undef }))])]))?, v_children.clone(), v_t_23.clone()], "")?;
    return Ok(v_port_24.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider_NumberSliderRenderer_lambda_263 (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:139#NumberSlider_NumberSliderRenderer_lambda_263
pub fn p_NumberSlider_NumberSliderRenderer_lambda_263(bound: &[V], args: &[V]) -> R {
    let mut v_index = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", proc_value(p_NumberSlider_NumberSliderRenderer_lambda_263_lambda_343, vec![v_index.clone()], "updater")), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider_NumberSliderRenderer_lambda_264 (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:154#NumberSlider_NumberSliderRenderer_lambda_264
pub fn p_NumberSlider_NumberSliderRenderer_lambda_264(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_newValue = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_listMode = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_onChange = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_required = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 4) };
    let mut v_t_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_field_6: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    v_t_2 = not(&V::Bool(truthy(&v_listMode)));
    if truthy(&v_t_2) {
        v_port_1 = adapters::port("js.isNaN", &[(match (&v_newValue,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) * 1.0_f64)), _ => arith("mul", &v_newValue, &n(1.0_f64))? })], "isNaN")?;
        v_t_2 = v_port_1.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_2))) {
        v_port_3 = adapters::port("js.console.error", &[crate::lit!("Invalid Type: input not a number in:"), member(&v_e, &crate::lit!("target"))?, v_newValue.clone()], "console.error")?;
        return Ok(V::Undef);
    } else {
        v_port_4 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
        if truthy(&V::Bool(truthy(&v_port_4))) {
            return Ok(V::Undef);
        } else {
            v_field_6 = proc_value(p_NumberSlider_NumberSliderRenderer_lambda_264_lambda_344, vec![v_listMode.clone(), v_newValue.clone()], "updater");
            v_called_5 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_6.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider_NumberSliderRenderer_lambda_265 (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:176#NumberSlider_NumberSliderRenderer_lambda_265
pub fn p_NumberSlider_NumberSliderRenderer_lambda_265(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_min = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_defaultVal = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_schema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_required = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 5) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", proc_value(p_NumberSlider_NumberSliderRenderer_lambda_265_lambda_345, vec![v_min.clone(), v_defaultVal.clone()], "updater")), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_125_lambda_266 (packages/ds-material/src/Widgets/OptionsBoolean/OptionsBoolean.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/OptionsBoolean/OptionsBoolean.tsx:58#ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_125_lambda_266
pub fn p_ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_125_lambda_266(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeValue: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("value"))?;
    v_storeValue = v_part_2.clone();
    return Ok(obj(vec![("value", not(&V::Bool(truthy(&v_storeValue))))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// OptionsCheckValuesBase (packages/ds-material/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:55#OptionsCheckValuesBase
pub fn p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_valueSchemas: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_parentSchema: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_disabled: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("valueSchemas"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("valueSchemas"))?;
    v_valueSchemas = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("schema"))?;
    v_parentSchema = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("disabled"))?;
    v_disabled = v_part_9.clone();
    if truthy(&V::Bool(truthy(&v_valueSchemas))) {
        v_port_10 = adapters::port("immutable.map", &[v_valueSchemas.clone(), proc_value(p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346, vec![v_value.clone(), v_disabled.clone(), v_storeKeys.clone(), v_keysToName.clone(), v_onChange.clone(), v_parentSchema.clone(), v_required.clone()], "")], "valueSchemas.map")?;
        v_port_11 = adapters::port("immutable.valueSeq", &[v_port_10.clone()], "")?;
        v_t_12 = v_port_11.clone();
    } else {
        v_t_12 = V::Null;
    }
    return Ok(v_t_12.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_126_lambda_267 (packages/ds-material/src/Widgets/OptionsRadio/OptionsRadio.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/OptionsRadio/OptionsRadio.tsx:54#ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_126_lambda_267
pub fn p_ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_126_lambda_267(bound: &[V], args: &[V]) -> R {
    let mut v_valueSchema = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_value = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_opt_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchema) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_called_1 = method_call(&v_valueSchema, &crate::lit!("get"), &[crate::lit!("readOnly")], true, false, "valueSchema?.get")?;
        v_opt_2 = v_called_1.clone();
    }
    v_t_4 = not(&V::Bool(truthy(&v_opt_2)));
    if truthy(&v_t_4) {
        v_called_3 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_valueSchema.clone()), ("required", v_required.clone()), ("data", obj(vec![("value", v_value.clone())]))])], "onChange")?;
        v_t_4 = v_called_3.clone();
    }
    return Ok(v_t_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_Select_Select_Select_lambda_127_lambda_268 (packages/ds-material/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Select/Select.tsx:48#ds_material_src_Widgets_Select_Select_Select_lambda_127_lambda_268
pub fn p_ds_material_src_Widgets_Select_Select_Select_lambda_127_lambda_268(bound: &[V], args: &[V]) -> R {
    let mut v_oof = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_selected = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok(V::Bool(strict_eq(&member(&v_oof, &crate::lit!("value"))?, &v_selected)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130_lambda_269 (packages/ds-material/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Select/SelectMulti.tsx:56#ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130_lambda_269
pub fn p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130_lambda_269(bound: &[V], args: &[V]) -> R {
    let mut v_s = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_valueSchemas = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_t = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_valueSchema: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_Translated: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchemas) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.find", &[v_valueSchemas.clone(), proc_value(p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130_lambda_269_lambda_347, vec![v_s.clone()], "")], "valueSchemas?.find")?;
        v_opt_2 = v_port_1.clone();
    }
    v_valueSchema = v_opt_2.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchema) } }) {
        v_opt_5 = V::Undef;
    } else if truthy(&{ let t = V::Bool(strict_eq(&member(&v_valueSchema, &crate::lit!("schema"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_valueSchema, &crate::lit!("schema"))?) } }) {
        v_opt_5 = V::Undef;
    } else {
        v_port_4 = adapters::port("immutable.get", &[member(&v_valueSchema, &crate::lit!("schema"))?, crate::lit!("t")], "valueSchema?.schema?.get")?;
        v_opt_5 = v_port_4.clone();
    }
    v_called_3 = call_text(&v_t, &[v_s.clone(), (if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchema) } }) { V::Undef } else { member(&v_valueSchema, &crate::lit!("context"))? }), v_opt_5.clone()], "t")?;
    v_Translated = v_called_3.clone();
    return Ok((if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_Translated), &crate::lit!("string"))); if truthy(&t) { t } else { V::Bool(strict_eq(&type_of(&v_Translated), &crate::lit!("number"))) } }) { v_Translated.clone() } else { (if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchema) } }) { V::Undef } else { member(&v_valueSchema, &crate::lit!("fallback"))? }) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SelectChips_SelectChipsBase_lambda_133_lambda_270 (packages/ds-material/src/Widgets/SelectChips/SelectChips.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/SelectChips/SelectChips.tsx:49#SelectChips_SelectChipsBase_lambda_133_lambda_270
pub fn p_SelectChips_SelectChipsBase_lambda_133_lambda_270(bound: &[V], args: &[V]) -> R {
    let mut v_schema = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_itemSchema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_onChange = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_value = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 5) };
    let mut v_itemValue = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 6) };
    let mut v_port_1: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_opt_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_field_6: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_t_4 = not(&V::Bool(truthy(&v_port_1)));
    if truthy(&v_t_4) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_itemSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_itemSchema) } }) {
            v_opt_3 = V::Undef;
        } else {
            v_port_2 = adapters::port("immutable.get", &[v_itemSchema.clone(), crate::lit!("readOnly")], "itemSchema?.get")?;
            v_opt_3 = v_port_2.clone();
        }
        v_t_4 = not(&V::Bool(truthy(&v_opt_3)));
    }
    if truthy(&V::Bool(truthy(&v_t_4))) {
        v_field_6 = proc_value(p_SelectChips_SelectChipsBase_lambda_133_lambda_270_lambda_349, vec![v_value.clone(), v_itemValue.clone()], "updater");
        v_called_5 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("updater", v_field_6.clone())])], "onChange")?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextFieldIcon_useComputeIcon_lambda_271 (packages/ds-material/src/Widgets/TextFieldIcon/TextFieldIcon.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/TextFieldIcon/TextFieldIcon.tsx:11#TextFieldIcon_useComputeIcon_lambda_271
pub fn p_TextFieldIcon_useComputeIcon_lambda_271(bound: &[V], args: &[V]) -> R {
    let mut v_baseInputProps = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_icon = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_iconEnd = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_inputProps: V = V::Undef;
    let mut v_key_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_key_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_inputProps = (if truthy(&V::Bool(truthy(&v_baseInputProps))) { v_baseInputProps.clone() } else { obj(vec![]) });
    if truthy(&{ let t = V::Bool(truthy(&v_icon)); if truthy(&t) { { let t = { let t = V::Bool(strict_eq(&type_of(&v_iconEnd), &crate::lit!("boolean"))); if truthy(&t) { not(&V::Bool(truthy(&v_iconEnd))) } else { t } }; if truthy(&t) { t } else { not(&V::Bool(strict_eq(&type_of(&v_iconEnd), &crate::lit!("boolean")))) } } } else { t } }) {
        v_key_1 = crate::lit!("startAdornment");
        v_port_2 = adapters::port("@mui/material/InputAdornment.value.InputAdornment", &[], "")?;
        v_port_3 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", add(&crate::lit!("icons."), &v_icon)?)])], "")?;
        v_port_4 = adapters::port("framework.element", &[v_port_2.clone(), obj(vec![("position", crate::lit!("start"))]), v_port_3.clone()], "")?;
        let _ = put(&v_inputProps, &v_key_1, v_port_4.clone()).map(|_| V::Null)?;
    }
    v_t_5 = not(&V::Bool(strict_eq(&type_of(&v_iconEnd), &crate::lit!("boolean"))));
    if truthy(&{ let t = v_t_5.clone(); if truthy(&t) { V::Bool(truthy(&v_iconEnd)) } else { t } }) {
        v_key_6 = crate::lit!("endAdornment");
        v_port_7 = adapters::port("@mui/material/InputAdornment.value.InputAdornment", &[], "")?;
        v_port_8 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", add(&crate::lit!("icons."), &v_iconEnd)?)])], "")?;
        v_port_9 = adapters::port("framework.element", &[v_port_7.clone(), obj(vec![("position", crate::lit!("end"))]), v_port_8.clone()], "")?;
        let _ = put(&v_inputProps, &v_key_6, v_port_9.clone()).map(|_| V::Null)?;
    }
    return Ok(v_inputProps.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MultiOptionsItemsBase (packages/ds-material/src/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx:25#MultiOptionsItemsBase
pub fn p_WidgetOptionsRead_MultiOptionsItemsBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_valueSchemas: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_dense: V = V::Undef;
    let mut v_opt_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_activeValueSchemas: V = V::Undef;
    let mut v_opt_8: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("valueSchemas"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("valueSchemas"))?;
    v_valueSchemas = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("dense"))?;
    v_dense = v_part_4.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_valueSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_valueSchemas) } }) {
        v_opt_6 = V::Undef;
    } else {
        v_port_5 = adapters::port("immutable.filter", &[v_valueSchemas.clone(), proc_value(p_WidgetOptionsRead_MultiOptionsItemsBase_lambda_350, vec![v_value.clone()], "")], "valueSchemas?.filter")?;
        v_opt_6 = v_port_5.clone();
    }
    v_activeValueSchemas = v_opt_6.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_activeValueSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_activeValueSchemas) } }) {
        v_opt_8 = V::Undef;
    } else {
        v_port_7 = adapters::port("immutable.size", &[v_activeValueSchemas.clone()], "")?;
        v_opt_8 = v_port_7.clone();
    }
    if truthy(&V::Bool(truthy(&v_opt_8))) {
        v_port_9 = adapters::port("immutable.map", &[v_activeValueSchemas.clone(), proc_value(p_WidgetOptionsRead_MultiOptionsItemsBase_lambda_351, vec![v_dense.clone(), v_activeValueSchemas.clone()], "")], "activeValueSchemas.map")?;
        v_port_10 = adapters::port("immutable.valueSeq", &[v_port_9.clone()], "")?;
        v_t_13 = v_port_10.clone();
    } else {
        v_port_11 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
        v_port_12 = adapters::port("framework.element", &[v_port_11.clone(), obj(vec![("variant", (if truthy(&V::Bool(truthy(&v_dense))) { crate::lit!("body2") } else { crate::lit!("body1") })), ("style", obj(vec![("opacity", n(0.65_f64))]))]), crate::lit!("-")], "")?;
        v_t_13 = v_port_12.clone();
    }
    return Ok(v_t_13.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetOptionsRead_SingleOptionItem_lambda_272 (packages/ds-material/src/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx:60#WidgetOptionsRead_SingleOptionItem_lambda_272
pub fn p_WidgetOptionsRead_SingleOptionItem_lambda_272(bound: &[V], args: &[V]) -> R {
    let mut v_s = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok(V::Bool(strict_eq(&member(&v_s, &crate::lit!("value"))?, &v_value)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TableRowActionDelete_TableRowActionDelete_lambda_103_lambda_256_lambda_336 (packages/ds-material/src/BaseComponents/Table/TableRowActionDelete.tsx)
/// @origin @ui-schema/ds-material@0.0.0/BaseComponents/Table/TableRowActionDelete.tsx:37#TableRowActionDelete_TableRowActionDelete_lambda_103_lambda_256_lambda_336
pub fn p_TableRowActionDelete_TableRowActionDelete_lambda_103_lambda_256_lambda_336(bound: &[V], args: &[V]) -> R {
    let mut v_p = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_showRows = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_nextPage: V = V::Undef;
    v_port_1 = adapters::port("js.Math.ceil", &[arith("div", &member(&v_value, &crate::lit!("size"))?, &v_showRows)?], "Math.ceil")?;
    v_nextPage = arith("sub", &(if truthy(&V::Bool(truthy(&v_port_1))) { v_port_1.clone() } else { n(1.0_f64) }), &n(1.0_f64))?;
    return Ok((if truthy(&(match (&v_p, &v_nextPage,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &v_p, &v_nextPage)? })) { v_p.clone() } else { v_nextPage.clone() }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Accordions_AccordionStackBase_lambda_260_lambda_337 (packages/ds-material/src/Widgets/Accordions/Accordions.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Accordions/Accordions.tsx:47#Accordions_AccordionStackBase_lambda_260_lambda_337
pub fn p_Accordions_AccordionStackBase_lambda_260_lambda_337(bound: &[V], args: &[V]) -> R {
    let mut v_k = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_ownKey = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok((if truthy(&V::Bool(strict_eq(&v_k, &v_ownKey))) { crate::lit!("") } else { v_ownKey.clone() }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider_ThumbComponent_lambda_338 (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:26#NumberSlider_ThumbComponent_lambda_338
pub fn p_NumberSlider_ThumbComponent_lambda_338(bound: &[V], args: &[V]) -> R {
    let mut v_setHover = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setHover, &[V::Bool(true)], "setHover")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider_ThumbComponent_lambda_339 (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:27#NumberSlider_ThumbComponent_lambda_339
pub fn p_NumberSlider_ThumbComponent_lambda_339(bound: &[V], args: &[V]) -> R {
    let mut v_setHover = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setHover, &[V::Bool(false)], "setHover")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider_ThumbComponent_lambda_340 (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:28#NumberSlider_ThumbComponent_lambda_340
pub fn p_NumberSlider_ThumbComponent_lambda_340(bound: &[V], args: &[V]) -> R {
    let mut v_setHover = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setHover, &[V::Bool(true)], "setHover")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider_ThumbComponent_lambda_341 (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:29#NumberSlider_ThumbComponent_lambda_341
pub fn p_NumberSlider_ThumbComponent_lambda_341(bound: &[V], args: &[V]) -> R {
    let mut v_setHover = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setHover, &[V::Bool(false)], "setHover")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider_ThumbComponent_lambda_342 (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:37#NumberSlider_ThumbComponent_lambda_342
pub fn p_NumberSlider_ThumbComponent_lambda_342(bound: &[V], args: &[V]) -> R {
    let mut v_onDelete = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_p = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onDelete, &[member(&v_p, &crate::lit!("data-index"))?], "onDelete")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider_NumberSliderRenderer_lambda_263_lambda_343 (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:144#NumberSlider_NumberSliderRenderer_lambda_263_lambda_343
pub fn p_NumberSlider_NumberSliderRenderer_lambda_263_lambda_343(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_index = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeValue: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    v_storeValue = v_part_2.clone();
    v_port_3 = adapters::port("immutable.splice", &[v_storeValue.clone(), v_index.clone(), n(1.0_f64)], "storeValue.splice")?;
    return Ok(obj(vec![("value", v_port_3.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider_NumberSliderRenderer_lambda_264_lambda_344 (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:167#NumberSlider_NumberSliderRenderer_lambda_264_lambda_344
pub fn p_NumberSlider_NumberSliderRenderer_lambda_264_lambda_344(bound: &[V], args: &[V]) -> R {
    let mut v_listMode = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_newValue = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    if truthy(&V::Bool(truthy(&v_listMode))) {
        v_port_1 = adapters::port("immutable.List", &[v_newValue.clone()], "List")?;
        v_t_2 = v_port_1.clone();
    } else {
        v_t_2 = (match (&v_newValue,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) * 1.0_f64)), _ => arith("mul", &v_newValue, &n(1.0_f64))? });
    }
    return Ok(obj(vec![("value", v_t_2.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberSlider_NumberSliderRenderer_lambda_265_lambda_345 (packages/ds-material/src/Widgets/NumberSlider/NumberSlider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/NumberSlider/NumberSlider.tsx:182#NumberSlider_NumberSliderRenderer_lambda_265_lambda_345
pub fn p_NumberSlider_NumberSliderRenderer_lambda_265_lambda_345(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_min = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_defaultVal = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeValue: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    v_storeValue = v_part_2.clone();
    if truthy(&V::Bool(truthy(&v_storeValue))) {
        v_port_3 = adapters::port("immutable.push", &[v_storeValue.clone(), v_min.clone()], "storeValue.push")?;
        v_t_6 = v_port_3.clone();
    } else {
        v_port_4 = adapters::port("immutable.List", &[v_defaultVal.clone()], "List")?;
        v_port_5 = adapters::port("immutable.push", &[v_port_4.clone(), v_min.clone()], "")?;
        v_t_6 = v_port_5.clone();
    }
    return Ok(obj(vec![("value", v_t_6.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346 (packages/ds-material/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:62#ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346
pub fn p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_value = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_disabled = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_keysToName = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_onChange = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 4) };
    let mut v_parentSchema = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 5) };
    let mut v_required = if bound.is_empty() { arg(args, 8) } else { bound_arg(bound, 6) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_oneOfVal: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_text: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_fallback: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_context: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_isActive: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_opt_9: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_prop_11: V = V::Undef;
    let mut v_opt_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    v_oneOfVal = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(&v_arg_0, &crate::lit!("text"))?;
    v_text = v_part_4.clone();
    v_part_5 = member(&v_arg_0, &crate::lit!("fallback"))?;
    v_fallback = v_part_5.clone();
    v_part_6 = member(&v_arg_0, &crate::lit!("context"))?;
    v_context = v_part_6.clone();
    v_r_7 = p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_checkActive(&[], &[v_value.clone(), v_oneOfVal.clone()])?;
    v_isActive = v_r_7.clone();
    v_t_10 = v_disabled.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_10)))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_9 = V::Undef;
        } else {
            v_port_8 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema?.get")?;
            v_opt_9 = v_port_8.clone();
        }
        v_t_10 = v_opt_9.clone();
    }
    v_prop_11 = proc_value(p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346_lambda_380, vec![v_onChange.clone(), v_storeKeys.clone(), v_oneOfVal.clone(), v_parentSchema.clone(), v_required.clone()], "");
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_13 = V::Undef;
    } else {
        v_port_12 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("t")], "schema?.get")?;
        v_opt_13 = v_port_12.clone();
    }
    v_port_14 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("schema", v_opt_13.clone()), ("text", v_text.clone()), ("context", v_context.clone()), ("fallback", v_fallback.clone())])], "")?;
    v_port_15 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionCheck, vec![], "OptionCheck"), p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionCheck as ProcFn), obj(vec![("key", v_i.clone()), ("checked", v_isActive.clone()), ("disabled", V::Bool(truthy(&v_t_10))), ("storeKeys", v_storeKeys.clone()), ("keysToName", v_keysToName.clone()), ("onChange", v_prop_11.clone()), ("label", v_port_14.clone())])], "")?;
    return Ok(v_port_15.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130_lambda_269_lambda_347 (packages/ds-material/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/Select/SelectMulti.tsx:57#ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130_lambda_269_lambda_347
pub fn p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130_lambda_269_lambda_347(bound: &[V], args: &[V]) -> R {
    let mut v_oof = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_s = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok(V::Bool(strict_eq(&member(&v_oof, &crate::lit!("value"))?, &v_s)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SelectChips_SelectChipsBase_lambda_133_lambda_270_lambda_349 (packages/ds-material/src/Widgets/SelectChips/SelectChips.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/SelectChips/SelectChips.tsx:60#SelectChips_SelectChipsBase_lambda_133_lambda_270_lambda_349
pub fn p_SelectChips_SelectChipsBase_lambda_133_lambda_270_lambda_349(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_itemValue = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    if truthy(&is_undefined(&v_part_2)) {
        v_port_3 = adapters::port("immutable.List", &[], "List")?;
        v_part_2 = v_port_3.clone();
    }
    v_value = v_part_2.clone();
    v_port_4 = adapters::port("immutable.indexOf", &[v_value.clone(), v_itemValue.clone()], "value.indexOf")?;
    if truthy(&V::Bool(strict_eq(&v_port_4, &n(-1.0_f64)))) {
        v_port_5 = adapters::port("immutable.push", &[v_value.clone(), v_itemValue.clone()], "value.push")?;
        v_r_6 = p_sortScalarList_sortScalarList(&[], &[v_port_5.clone()])?;
        v_t_10 = v_r_6.clone();
    } else {
        v_port_7 = adapters::port("immutable.indexOf", &[v_value.clone(), v_itemValue.clone()], "value.indexOf")?;
        v_port_8 = adapters::port("immutable.splice", &[v_value.clone(), v_port_7.clone(), n(1.0_f64)], "value.splice")?;
        v_r_9 = p_sortScalarList_sortScalarList(&[], &[v_port_8.clone()])?;
        v_t_10 = v_r_9.clone();
    }
    return Ok(obj(vec![("value", v_t_10.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetOptionsRead_MultiOptionsItemsBase_lambda_350 (packages/ds-material/src/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx:30#WidgetOptionsRead_MultiOptionsItemsBase_lambda_350
pub fn p_WidgetOptionsRead_MultiOptionsItemsBase_lambda_350(bound: &[V], args: &[V]) -> R {
    let mut v_v = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_WidgetOptionsRead_checkActive(&[], &[v_value.clone(), member(&v_v, &crate::lit!("value"))?])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetOptionsRead_MultiOptionsItemsBase_lambda_351 (packages/ds-material/src/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx:32#WidgetOptionsRead_MultiOptionsItemsBase_lambda_351
pub fn p_WidgetOptionsRead_MultiOptionsItemsBase_lambda_351(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_dense = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_activeValueSchemas = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_text: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_fallback: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_context: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_left_8: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_opt_10: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_left_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("text"))?;
    v_text = v_part_3.clone();
    v_part_4 = member(&v_arg_0, &crate::lit!("fallback"))?;
    v_fallback = v_part_4.clone();
    v_part_5 = member(&v_arg_0, &crate::lit!("context"))?;
    v_context = v_part_5.clone();
    v_port_6 = adapters::port("@mui/material/Typography.value.Typography", &[], "")?;
    v_left_8 = v_i.clone();
    v_port_7 = adapters::port("immutable.size", &[v_activeValueSchemas.clone()], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_10 = V::Undef;
    } else {
        v_port_9 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("t")], "schema?.get")?;
        v_opt_10 = v_port_9.clone();
    }
    v_port_11 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("schema", v_opt_10.clone()), ("text", v_text.clone()), ("context", v_context.clone()), ("fallback", v_fallback.clone())])], "")?;
    v_left_13 = v_i.clone();
    v_port_12 = adapters::port("immutable.size", &[v_activeValueSchemas.clone()], "")?;
    v_port_14 = adapters::port("framework.element", &[v_port_6.clone(), obj(vec![("variant", (if truthy(&V::Bool(truthy(&v_dense))) { crate::lit!("body2") } else { crate::lit!("body1") })), ("style", obj(vec![("paddingRight", (if truthy(&(match (&v_left_8, &v_port_7,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < ((*scalar_1) - 1.0_f64))), _ => compare("lt", &v_left_8, &arith("sub", &v_port_7, &n(1.0_f64))?)? })) { n(4.0_f64) } else { n(0.0_f64) }))])), ("key", v_i.clone())]), v_port_11.clone(), (if truthy(&(match (&v_left_13, &v_port_12,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < ((*scalar_1) - 1.0_f64))), _ => compare("lt", &v_left_13, &arith("sub", &v_port_12, &n(1.0_f64))?)? })) { crate::lit!(", ") } else { crate::lit!("") })], "")?;
    return Ok(v_port_14.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkActive (packages/ds-material/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:45#checkActive
pub fn p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_checkActive(bound: &[V], args: &[V]) -> R {
    let v_list = args.get(0).unwrap_or(&V::Undef);
    let v_name = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    v_t_2 = (if truthy(&V::Bool(truthy(v_list))) { member(v_list, &crate::lit!("contains"))? } else { (*v_list).clone() });
    if truthy(&V::Bool(truthy(&v_t_2))) {
        v_port_1 = adapters::port("immutable.contains", &[(*v_list).clone(), (*v_name).clone()], "list.contains")?;
        v_t_2 = not(&is_undefined(&v_port_1));
    }
    if truthy(&V::Bool(truthy(&v_t_2))) {
        v_port_3 = adapters::port("immutable.contains", &[(*v_list).clone(), (*v_name).clone()], "list.contains")?;
        v_t_4 = v_port_3.clone();
    } else {
        v_t_4 = V::Bool(false);
    }
    return Ok(v_t_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// OptionCheck (packages/ds-material/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:28#OptionCheck
pub fn p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionCheck(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_disabled: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_checked: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_label: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("disabled"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("disabled"))?;
    v_disabled = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("checked"))?;
    v_checked = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("label"))?;
    v_label = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_7.clone();
    v_port_8 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_8.clone();
    v_port_9 = adapters::port("@mui/material/FormControlLabel.value.FormControlLabel", &[], "")?;
    v_port_10 = adapters::port("@mui/material/Checkbox.value.Checkbox", &[], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_keysToName, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_keysToName) } }) {
        v_called_11 = V::Undef;
    } else {
        v_called_11 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_port_12 = adapters::port("framework.element", &[v_port_10.clone(), obj(vec![("id", add(&crate::lit!("uis-"), &v_uid)?), ("checked", v_checked.clone()), ("onChange", v_onChange.clone()), ("disabled", v_disabled.clone()), ("name", v_called_11.clone())])], "")?;
    v_port_13 = adapters::port("framework.element", &[v_port_9.clone(), obj(vec![("id", add(&crate::lit!("uis-"), &v_uid)?), ("control", v_port_12.clone()), ("disabled", v_disabled.clone()), ("label", v_label.clone())])], "")?;
    return Ok(v_port_13.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346_lambda_380 (packages/ds-material/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:70#ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346_lambda_380
pub fn p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346_lambda_380(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_oneOfVal = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_parentSchema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_field_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_field_2 = proc_value(p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346_lambda_380_lambda_399, vec![v_oneOfVal.clone()], "updater");
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_parentSchema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkActive (packages/ds-material/src/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx)
/// @origin @ui-schema/ds-material@0.0.0/WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx:17#checkActive
pub fn p_WidgetOptionsRead_checkActive(bound: &[V], args: &[V]) -> R {
    let v_list = args.get(0).unwrap_or(&V::Undef);
    let v_name = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    v_t_2 = (if truthy(&V::Bool(truthy(v_list))) { member(v_list, &crate::lit!("contains"))? } else { (*v_list).clone() });
    if truthy(&V::Bool(truthy(&v_t_2))) {
        v_port_1 = adapters::port("immutable.contains", &[(*v_list).clone(), (*v_name).clone()], "list.contains")?;
        v_t_2 = not(&is_undefined(&v_port_1));
    }
    if truthy(&V::Bool(truthy(&v_t_2))) {
        v_port_3 = adapters::port("immutable.contains", &[(*v_list).clone(), (*v_name).clone()], "list.contains")?;
        v_t_4 = v_port_3.clone();
    } else {
        v_t_4 = V::Bool(false);
    }
    return Ok(v_t_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346_lambda_380_lambda_399 (packages/ds-material/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-material@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:75#ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346_lambda_380_lambda_399
pub fn p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346_lambda_380_lambda_399(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_oneOfVal = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_val: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    if truthy(&is_undefined(&v_part_2)) {
        v_port_3 = adapters::port("immutable.List", &[], "List")?;
        v_part_2 = v_port_3.clone();
    }
    v_val = v_part_2.clone();
    v_r_4 = p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_checkActive(&[], &[v_val.clone(), v_oneOfVal.clone()])?;
    if truthy(&V::Bool(truthy(&v_r_4))) {
        v_port_5 = adapters::port("immutable.indexOf", &[v_val.clone(), v_oneOfVal.clone()], "val.indexOf")?;
        v_port_6 = adapters::port("immutable.delete", &[v_val.clone(), v_port_5.clone()], "val.delete")?;
        v_t_8 = v_port_6.clone();
    } else {
        v_port_7 = adapters::port("immutable.push", &[v_val.clone(), v_oneOfVal.clone()], "val.push")?;
        v_t_8 = v_port_7.clone();
    }
    v_r_9 = p_sortScalarList_sortScalarList(&[], &[v_t_8.clone()])?;
    return Ok(obj(vec![("value", v_r_9.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "ds_material_src_GridContainer_GridContainer_GridContainer" => Some((p_ds_material_src_GridContainer_GridContainer_GridContainer as ProcFn, &["arg_0"])),
        "TableContext_TableContext_value" => Some((p_TableContext_TableContext_value as ProcFn, &[])),
        "TableContext_withTable" => Some((p_TableContext_withTable as ProcFn, &["Component"])),
        "TableContext_useTable" => Some((p_TableContext_useTable as ProcFn, &[])),
        "TableFooter_TableFooterErrorsBase" => Some((p_TableFooter_TableFooterErrorsBase as ProcFn, &["arg_0"])),
        "TableFooter_TableFooterErrors_value" => Some((p_TableFooter_TableFooterErrors_value as ProcFn, &[])),
        "TableFooter_TableFooterBase" => Some((p_TableFooter_TableFooterBase as ProcFn, &["arg_0"])),
        "TableFooter_TableFooter_value" => Some((p_TableFooter_TableFooter_value as ProcFn, &[])),
        "TableHeader_TableHeader" => Some((p_TableHeader_TableHeader as ProcFn, &["arg_0"])),
        "TablePaginationActions_TablePaginationActions" => Some((p_TablePaginationActions_TablePaginationActions as ProcFn, &["props"])),
        "TableRenderer_TableRendererBase" => Some((p_TableRenderer_TableRendererBase as ProcFn, &["arg_0"])),
        "TableRenderer_TableRendererBaseMemo_value" => Some((p_TableRenderer_TableRendererBaseMemo_value as ProcFn, &[])),
        "TableRenderer_TableRendererExtractor" => Some((p_TableRenderer_TableRendererExtractor as ProcFn, &["arg_0"])),
        "TableRenderer_TableRendererMemo_value" => Some((p_TableRenderer_TableRendererMemo_value as ProcFn, &[])),
        "TableRenderer_TableRenderer_value" => Some((p_TableRenderer_TableRenderer_value as ProcFn, &[])),
        "TableRowActionDelete_TableRowActionDelete" => Some((p_TableRowActionDelete_TableRowActionDelete as ProcFn, &["arg_0"])),
        "TableRowRenderer_TableRowRenderer" => Some((p_TableRowRenderer_TableRowRenderer as ProcFn, &["arg_0"])),
        "GenericListContent_GenericListContent" => Some((p_GenericListContent_GenericListContent as ProcFn, &["arg_0"])),
        "GenericListFooter_GenericListFooter" => Some((p_GenericListFooter_GenericListFooter as ProcFn, &["arg_0"])),
        "GenericListItem_GenericListItemBase" => Some((p_GenericListItem_GenericListItemBase as ProcFn, &["arg_0"])),
        "GenericListItem_GenericListItem_value" => Some((p_GenericListItem_GenericListItem_value as ProcFn, &[])),
        "GenericListItemMore_GenericListItemMore" => Some((p_GenericListItemMore_GenericListItemMore as ProcFn, &["arg_0"])),
        "GenericListItemPos_GenericListItemPos" => Some((p_GenericListItemPos_GenericListItemPos as ProcFn, &["arg_0"])),
        "ds_material_src_Binding_Components_Components_bindingComponents_value" => Some((p_ds_material_src_Binding_Components_Components_bindingComponents_value as ProcFn, &[])),
        "ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value" => Some((p_ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value as ProcFn, &[])),
        "ds_material_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value" => Some((p_ds_material_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value as ProcFn, &[])),
        "InfoRenderer_InfoRenderer" => Some((p_InfoRenderer_InfoRenderer as ProcFn, &["arg_0"])),
        "ListButton_ListButton" => Some((p_ListButton_ListButton as ProcFn, &["arg_0"])),
        "ds_material_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText" => Some((p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText as ProcFn, &["arg_0"])),
        "ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText" => Some((p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn, &["arg_0"])),
        "TitleBoxRead_TitleBoxRead" => Some((p_TitleBoxRead_TitleBoxRead as ProcFn, &["arg_0"])),
        "Tooltip_AccessTooltipIcon" => Some((p_Tooltip_AccessTooltipIcon as ProcFn, &["arg_0"])),
        "ErrorFallback_ErrorFallback" => Some((p_ErrorFallback_ErrorFallback as ProcFn, &["arg_0"])),
        "ds_material_src_Grid_Grid_SchemaGridItemLegacy" => Some((p_ds_material_src_Grid_Grid_SchemaGridItemLegacy as ProcFn, &["arg_0"])),
        "ds_material_src_Grid_Grid_SchemaGridHandler" => Some((p_ds_material_src_Grid_Grid_SchemaGridHandler as ProcFn, &["props"])),
        "convertStringToNumber_convertStringToNumber" => Some((p_convertStringToNumber_convertStringToNumber as ProcFn, &["value", "type"])),
        "forbidInvalidNumber_forbidInvalidNumber" => Some((p_forbidInvalidNumber_forbidInvalidNumber as ProcFn, &["e", "type"])),
        "useOptionsFromSchema_getOptionsFromSchema" => Some((p_useOptionsFromSchema_getOptionsFromSchema as ProcFn, &["storeKeys", "schema"])),
        "useOptionsFromSchema_useOptionsFromSchema" => Some((p_useOptionsFromSchema_useOptionsFromSchema as ProcFn, &["storeKeys", "schema"])),
        "Accordions_AccordionStack_value" => Some((p_Accordions_AccordionStack_value as ProcFn, &[])),
        "Accordions_AccordionsRendererBase" => Some((p_Accordions_AccordionsRendererBase as ProcFn, &["arg_0"])),
        "Accordions_AccordionsRenderer_value" => Some((p_Accordions_AccordionsRenderer_value as ProcFn, &[])),
        "Card_CardRenderer" => Some((p_Card_CardRenderer as ProcFn, &["props"])),
        "FormGroup_FormGroupBase" => Some((p_FormGroup_FormGroupBase as ProcFn, &["props"])),
        "FormGroup_FormGroup_value" => Some((p_FormGroup_FormGroup_value as ProcFn, &[])),
        "GenericList_GenericListContentMemo_value" => Some((p_GenericList_GenericListContentMemo_value as ProcFn, &[])),
        "GenericList_GenericList" => Some((p_GenericList_GenericList as ProcFn, &["arg_0"])),
        "LabelBox_LabelBox" => Some((p_LabelBox_LabelBox as ProcFn, &["props"])),
        "NumberSlider_NumberSlider" => Some((p_NumberSlider_NumberSlider as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer" => Some((p_ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck" => Some((p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio" => Some((p_ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_Select_Select_Select" => Some((p_ds_material_src_Widgets_Select_Select_Select as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase" => Some((p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_Select_SelectMulti_SelectMulti_value" => Some((p_ds_material_src_Widgets_Select_SelectMulti_SelectMulti_value as ProcFn, &[])),
        "SelectChips_SelectChipsBase" => Some((p_SelectChips_SelectChipsBase as ProcFn, &["arg_0"])),
        "SelectChips_SelectChips_value" => Some((p_SelectChips_SelectChips_value as ProcFn, &[])),
        "ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase" => Some((p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItem_value" => Some((p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItem_value as ProcFn, &[])),
        "ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner" => Some((p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_SimpleList_SimpleList_SimpleListBase_value" => Some((p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListBase_value as ProcFn, &[])),
        "ds_material_src_Widgets_SimpleList_SimpleList_SimpleListWrapper" => Some((p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListWrapper as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_SimpleList_SimpleList_SimpleList_value" => Some((p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleList_value as ProcFn, &[])),
        "Table_Table" => Some((p_Table_Table as ProcFn, &["props"])),
        "TableAdvanced_TableAdvancedBase" => Some((p_TableAdvanced_TableAdvancedBase as ProcFn, &["arg_0"])),
        "TableAdvanced_TableAdvanced_value" => Some((p_TableAdvanced_TableAdvanced_value as ProcFn, &[])),
        "ds_material_src_Widgets_TextField_TextField_StringRenderer" => Some((p_ds_material_src_Widgets_TextField_TextField_StringRenderer as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_TextField_TextField_TextRenderer" => Some((p_ds_material_src_Widgets_TextField_TextField_TextRenderer as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_TextField_TextField_NumberRenderer" => Some((p_ds_material_src_Widgets_TextField_TextField_NumberRenderer as ProcFn, &["props"])),
        "TextFieldCell_StringRendererCell" => Some((p_TextFieldCell_StringRendererCell as ProcFn, &["arg_0"])),
        "TextFieldCell_TextRendererCell" => Some((p_TextFieldCell_TextRendererCell as ProcFn, &["arg_0"])),
        "TextFieldCell_NumberRendererCell" => Some((p_TextFieldCell_NumberRendererCell as ProcFn, &["props"])),
        "TextFieldDebounced_StringRendererDebounced" => Some((p_TextFieldDebounced_StringRendererDebounced as ProcFn, &["arg_0"])),
        "TextFieldDebounced_TextRendererDebounced" => Some((p_TextFieldDebounced_TextRendererDebounced as ProcFn, &["arg_0"])),
        "TextFieldDebounced_NumberRendererDebounced" => Some((p_TextFieldDebounced_NumberRendererDebounced as ProcFn, &["props"])),
        "TextFieldIcon_StringIconRenderer" => Some((p_TextFieldIcon_StringIconRenderer as ProcFn, &["arg_0"])),
        "TextFieldIcon_TextIconRenderer" => Some((p_TextFieldIcon_TextIconRenderer as ProcFn, &["arg_0"])),
        "TextFieldIcon_NumberIconRenderer" => Some((p_TextFieldIcon_NumberIconRenderer as ProcFn, &["arg_0"])),
        "WidgetBooleanRead_WidgetBooleanRead" => Some((p_WidgetBooleanRead_WidgetBooleanRead as ProcFn, &["arg_0"])),
        "WidgetChipsRead_WidgetChipsReadBase" => Some((p_WidgetChipsRead_WidgetChipsReadBase as ProcFn, &["arg_0"])),
        "WidgetChipsRead_WidgetChipsRead_value" => Some((p_WidgetChipsRead_WidgetChipsRead_value as ProcFn, &[])),
        "WidgetOptionsRead_WidgetOptionsRead" => Some((p_WidgetOptionsRead_WidgetOptionsRead as ProcFn, &["arg_0"])),
        "WidgetTextFieldRead_StringRendererRead" => Some((p_WidgetTextFieldRead_StringRendererRead as ProcFn, &["arg_0"])),
        "WidgetTextFieldRead_TextRendererRead" => Some((p_WidgetTextFieldRead_TextRendererRead as ProcFn, &["arg_0"])),
        "WidgetTextFieldRead_NumberRendererRead" => Some((p_WidgetTextFieldRead_NumberRendererRead as ProcFn, &["props"])),
        "GridItemPlugin_SchemaGridItem" => Some((p_GridItemPlugin_SchemaGridItem as ProcFn, &["arg_0"])),
        "GridItemPlugin_GridItemPlugin" => Some((p_GridItemPlugin_GridItemPlugin as ProcFn, &["props"])),
        "GroupRenderer_GroupRenderer" => Some((p_GroupRenderer_GroupRenderer as ProcFn, &["arg_0"])),
        "TableContext_withTable_lambda_87" => Some((p_TableContext_withTable_lambda_87 as ProcFn, &["p", "Component"])),
        "TableFooter_TableFooterBase_lambda_88" => Some((p_TableFooter_TableFooterBase_lambda_88 as ProcFn, &["rows", "setPage", "listSizeCurrent", "onChange", "storeKeys", "schema"])),
        "TableFooter_TableFooterBase_lambda_89" => Some((p_TableFooter_TableFooterBase_lambda_89 as ProcFn, &["_e", "p", "setPage"])),
        "TableFooter_TableFooterBase_lambda_90" => Some((p_TableFooter_TableFooterBase_lambda_90 as ProcFn, &["e", "setPage", "setRows"])),
        "TableFooter_TableFooterBase_lambda_91" => Some((p_TableFooter_TableFooterBase_lambda_91 as ProcFn, &["arg_0", "t"])),
        "TableHeader_TableHeader_lambda_92" => Some((p_TableHeader_TableHeader_lambda_92 as ProcFn, &["key", "scope_8"])),
        "TableHeader_TableHeader_lambda_93" => Some((p_TableHeader_TableHeader_lambda_93 as ProcFn, &["item", "j", "uid", "storeKeys", "schema"])),
        "TablePaginationActions_TablePaginationActions_lambda_94" => Some((p_TablePaginationActions_TablePaginationActions_lambda_94 as ProcFn, &["event", "onPageChange"])),
        "TablePaginationActions_TablePaginationActions_lambda_95" => Some((p_TablePaginationActions_TablePaginationActions_lambda_95 as ProcFn, &["event", "onPageChange", "page"])),
        "TablePaginationActions_TablePaginationActions_lambda_96" => Some((p_TablePaginationActions_TablePaginationActions_lambda_96 as ProcFn, &["event", "onPageChange", "page"])),
        "TablePaginationActions_TablePaginationActions_lambda_97" => Some((p_TablePaginationActions_TablePaginationActions_lambda_97 as ProcFn, &["event", "onPageChange", "count_", "rowsPerPage"])),
        "TableRenderer_TableRendererBase_lambda_98" => Some((p_TableRenderer_TableRendererBase_lambda_98 as ProcFn, &["schema", "resource"])),
        "TableRenderer_TableRendererBase_lambda_99" => Some((p_TableRenderer_TableRendererBase_lambda_99 as ProcFn, &["p"])),
        "TableRenderer_TableRendererBase_lambda_100" => Some((p_TableRenderer_TableRendererBase_lambda_100 as ProcFn, &["p"])),
        "TableRenderer_TableRendererBase_lambda_101" => Some((p_TableRenderer_TableRendererBase_lambda_101 as ProcFn, &["p"])),
        "TableRenderer_TableRendererBase_lambda_102" => Some((p_TableRenderer_TableRendererBase_lambda_102 as ProcFn, &["_val", "i", "currentRowsStartVisible", "currentRows", "TableRowRenderer", "storeKeys", "itemsSchema", "schema", "binding", "setPage", "rows", "required", "uid", "dense"])),
        "TableRowActionDelete_TableRowActionDelete_lambda_103" => Some((p_TableRowActionDelete_TableRowActionDelete_lambda_103 as ProcFn, &["onChange", "storeKeys", "index", "showRows", "setPage", "deleteOnEmpty"])),
        "TableRowRenderer_useStyles" => Some((p_TableRowRenderer_useStyles as ProcFn, &["theme", "arg_1"])),
        "TableRowRenderer_TableRowRenderer_lambda_104" => Some((p_TableRowRenderer_TableRowRenderer_lambda_104 as ProcFn, &["key", "scope_13"])),
        "TableRowRenderer_TableRowRenderer_lambda_105" => Some((p_TableRowRenderer_TableRowRenderer_lambda_105 as ProcFn, &["item", "j", "storeKeys", "schema", "styles", "GroupRenderer", "showValidity", "readOnly", "binding", "uid"])),
        "GenericListContent_GenericListContent_lambda_106" => Some((p_GenericListContent_GenericListContent_lambda_106 as ProcFn, &["_val", "i", "ComponentItem", "listSize", "storeKeys", "schema", "onChange", "required", "deleteBtnSize", "notSortable", "notDeletable", "showValidity", "ComponentItemPos", "ComponentItemMore"])),
        "GenericListFooter_GenericListFooter_lambda_107" => Some((p_GenericListFooter_GenericListFooter_lambda_107 as ProcFn, &["onChange", "storeKeys", "schema", "required"])),
        "GenericListItem_GenericListItemBase_lambda_108" => Some((p_GenericListItem_GenericListItemBase_lambda_108 as ProcFn, &["item", "j", "showValidity", "ownKeys", "schema"])),
        "GenericListItemMore_GenericListItemMore_lambda_109" => Some((p_GenericListItemMore_GenericListItemMore_lambda_109 as ProcFn, &["onChange", "storeKeys", "index", "schema", "listRequired"])),
        "GenericListItemPos_GenericListItemPos_lambda_110" => Some((p_GenericListItemPos_GenericListItemPos_lambda_110 as ProcFn, &["onChange", "storeKeys", "index", "schema", "listRequired"])),
        "GenericListItemPos_GenericListItemPos_lambda_111" => Some((p_GenericListItemPos_GenericListItemPos_lambda_111 as ProcFn, &["onChange", "storeKeys", "index", "schema", "listRequired"])),
        "InfoRenderer_InfoRenderer_lambda_112" => Some((p_InfoRenderer_InfoRenderer_lambda_112 as ProcFn, &["line", "i"])),
        "InfoRenderer_InfoRenderer_lambda_113" => Some((p_InfoRenderer_InfoRenderer_lambda_113 as ProcFn, &["setOpen"])),
        "InfoRenderer_InfoRenderer_lambda_114" => Some((p_InfoRenderer_InfoRenderer_lambda_114 as ProcFn, &["setOpen"])),
        "InfoRenderer_InfoRenderer_lambda_115" => Some((p_InfoRenderer_InfoRenderer_lambda_115 as ProcFn, &["setOpen"])),
        "InfoRenderer_InfoRenderer_lambda_116" => Some((p_InfoRenderer_InfoRenderer_lambda_116 as ProcFn, &["setOpen"])),
        "ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_117" => Some((p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_117 as ProcFn, &["err", "i", "schema"])),
        "ds_material_src_Grid_Grid_SchemaGridHandler_lambda_118" => Some((p_ds_material_src_Grid_Grid_SchemaGridHandler_lambda_118 as ProcFn, &["align"])),
        "forbidInvalidNumber_numberKeys_value" => Some((p_forbidInvalidNumber_numberKeys_value as ProcFn, &[])),
        "useOptionsFromSchema_getOptionsFromSchema_lambda_119" => Some((p_useOptionsFromSchema_getOptionsFromSchema_lambda_119 as ProcFn, &["enumVal", "schema", "storeKeys", "ttEnum"])),
        "useOptionsFromSchema_flattenSchemaOptions" => Some((p_useOptionsFromSchema_flattenSchemaOptions as ProcFn, &["schema", "tt"])),
        "useOptionsFromSchema_getOptionsFromSchema_lambda_120" => Some((p_useOptionsFromSchema_getOptionsFromSchema_lambda_120 as ProcFn, &["o"])),
        "useOptionsFromSchema_getOptionsFromSchema_lambda_121" => Some((p_useOptionsFromSchema_getOptionsFromSchema_lambda_121 as ProcFn, &["group"])),
        "useOptionsFromSchema_getOptionsFromSchema_lambda_122" => Some((p_useOptionsFromSchema_getOptionsFromSchema_lambda_122 as ProcFn, &["vs"])),
        "Accordions_AccordionStackBase" => Some((p_Accordions_AccordionStackBase as ProcFn, &["arg_0"])),
        "Accordions_AccordionsRendererBase_lambda_123" => Some((p_Accordions_AccordionsRendererBase_lambda_123 as ProcFn, &["childSchema", "childKey", "props", "schema", "storeKeys", "open", "setOpen", "showValidity", "store"])),
        "NumberSlider_NumberSlider_lambda_124" => Some((p_NumberSlider_NumberSlider_lambda_124 as ProcFn, &["scope_4"])),
        "NumberSlider_ValueNumberSliderRenderer_value" => Some((p_NumberSlider_ValueNumberSliderRenderer_value as ProcFn, &[])),
        "NumberSlider_NumberSliderRenderer" => Some((p_NumberSlider_NumberSliderRenderer as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_125" => Some((p_ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_125 as ProcFn, &["onChange", "storeKeys", "schema", "required"])),
        "ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValues_value" => Some((p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValues_value as ProcFn, &[])),
        "ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_126" => Some((p_ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_126 as ProcFn, &["arg_0", "i", "schema", "value", "activeValue", "keysToName", "storeKeys", "onChange", "required"])),
        "ds_material_src_Widgets_Select_Select_Select_lambda_127" => Some((p_ds_material_src_Widgets_Select_Select_Select_lambda_127 as ProcFn, &["selected", "valueSchemas", "t"])),
        "ds_material_src_Widgets_Select_Select_Select_lambda_128" => Some((p_ds_material_src_Widgets_Select_Select_Select_lambda_128 as ProcFn, &["e", "schema", "onChange", "storeKeys", "required"])),
        "ds_material_src_Widgets_Select_Select_Select_lambda_129" => Some((p_ds_material_src_Widgets_Select_Select_Select_lambda_129 as ProcFn, &["arg_0", "i", "value", "denseOptions", "schema"])),
        "ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130" => Some((p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130 as ProcFn, &["selected", "valueSchemas", "t"])),
        "ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_131" => Some((p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_131 as ProcFn, &["e", "schema", "onChange", "storeKeys", "required"])),
        "ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_132" => Some((p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_132 as ProcFn, &["arg_0", "i", "value", "denseOptions", "schema", "currentValue"])),
        "SelectChips_SelectChipsBase_lambda_133" => Some((p_SelectChips_SelectChipsBase_lambda_133 as ProcFn, &["arg_0", "schema", "currentValue", "onChange", "storeKeys", "required", "value"])),
        "ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase_lambda_134" => Some((p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase_lambda_134 as ProcFn, &["onChange", "storeKeys", "index", "schema", "required"])),
        "ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner_lambda_135" => Some((p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner_lambda_135 as ProcFn, &["onChange", "storeKeys", "schema", "required"])),
        "Table_TableRowRendererMemo_value" => Some((p_Table_TableRowRendererMemo_value as ProcFn, &[])),
        "Table_TableHeaderMemo_value" => Some((p_Table_TableHeaderMemo_value as ProcFn, &[])),
        "Table_rowsPerPageDefault_value" => Some((p_Table_rowsPerPageDefault_value as ProcFn, &[])),
        "ds_material_src_Widgets_TextField_TextField_StringRenderer_lambda_136" => Some((p_ds_material_src_Widgets_TextField_TextField_StringRenderer_lambda_136 as ProcFn, &["e", "schema"])),
        "ds_material_src_Widgets_TextField_TextField_StringRenderer_lambda_137" => Some((p_ds_material_src_Widgets_TextField_TextField_StringRenderer_lambda_137 as ProcFn, &["e", "schema", "onChange", "storeKeys", "required"])),
        "ds_material_src_Widgets_TextField_TextField_NumberRenderer_lambda_138" => Some((p_ds_material_src_Widgets_TextField_TextField_NumberRenderer_lambda_138 as ProcFn, &["schemaType", "inputPropsProps", "steps"])),
        "TextFieldCell_StringRendererCell_lambda_139" => Some((p_TextFieldCell_StringRendererCell_lambda_139 as ProcFn, &["e", "schema"])),
        "TextFieldCell_StringRendererCell_lambda_140" => Some((p_TextFieldCell_StringRendererCell_lambda_140 as ProcFn, &["e", "schema", "onChange", "storeKeys", "required"])),
        "TextFieldDebounced_StringRendererDebounced_lambda_141" => Some((p_TextFieldDebounced_StringRendererDebounced_lambda_141 as ProcFn, &["newVal", "onChange", "storeKeys", "schema", "required"])),
        "TextFieldDebounced_StringRendererDebounced_lambda_142" => Some((p_TextFieldDebounced_StringRendererDebounced_lambda_142 as ProcFn, &["bubbleBounce", "value"])),
        "TextFieldDebounced_StringRendererDebounced_lambda_143" => Some((p_TextFieldDebounced_StringRendererDebounced_lambda_143 as ProcFn, &["e", "schema"])),
        "TextFieldDebounced_StringRendererDebounced_lambda_144" => Some((p_TextFieldDebounced_StringRendererDebounced_lambda_144 as ProcFn, &["e", "schema", "setBounceVal"])),
        "TextFieldDebounced_NumberRendererDebounced_lambda_145" => Some((p_TextFieldDebounced_NumberRendererDebounced_lambda_145 as ProcFn, &["schemaType", "inputPropsProps", "steps"])),
        "TextFieldIcon_useComputeIcon" => Some((p_TextFieldIcon_useComputeIcon as ProcFn, &["schema", "baseInputProps"])),
        "WidgetChipsRead_WidgetChipsReadBase_lambda_146" => Some((p_WidgetChipsRead_WidgetChipsReadBase_lambda_146 as ProcFn, &["v", "currentValue"])),
        "WidgetChipsRead_WidgetChipsReadBase_lambda_147" => Some((p_WidgetChipsRead_WidgetChipsReadBase_lambda_147 as ProcFn, &["oneOfSchema", "readDense", "schema"])),
        "WidgetOptionsRead_MultiOptionsItems_value" => Some((p_WidgetOptionsRead_MultiOptionsItems_value as ProcFn, &[])),
        "WidgetOptionsRead_SingleOptionItem" => Some((p_WidgetOptionsRead_SingleOptionItem as ProcFn, &["arg_0"])),
        "WidgetTextFieldRead_StringRendererRead_lambda_148" => Some((p_WidgetTextFieldRead_StringRendererRead_lambda_148 as ProcFn, &["line", "i", "lines", "readDense"])),
        "GridItemPlugin_GridItemPlugin_lambda_149" => Some((p_GridItemPlugin_GridItemPlugin_lambda_149 as ProcFn, &["align"])),
        "TableHeader_TableHeader_lambda_93_lambda_255" => Some((p_TableHeader_TableHeader_lambda_93_lambda_255 as ProcFn, &["key", "i", "item", "storeKeys", "j"])),
        "TableRowActionDelete_TableRowActionDelete_lambda_103_lambda_256" => Some((p_TableRowActionDelete_TableRowActionDelete_lambda_103_lambda_256 as ProcFn, &["arg_0", "showRows", "setPage"])),
        "TableRowRenderer_WidgetEngineMemo_value" => Some((p_TableRowRenderer_WidgetEngineMemo_value as ProcFn, &[])),
        "InfoRenderer_InfoRenderer_lambda_114_lambda_257" => Some((p_InfoRenderer_InfoRenderer_lambda_114_lambda_257 as ProcFn, &["o"])),
        "useOptionsFromSchema_flattenSchemaOptions_lambda_258" => Some((p_useOptionsFromSchema_flattenSchemaOptions_lambda_258 as ProcFn, &["subSchema", "schema", "tt"])),
        "useOptionsFromSchema_flattenSchemaOptions_lambda_259" => Some((p_useOptionsFromSchema_flattenSchemaOptions_lambda_259 as ProcFn, &["subSchema", "schema", "tt"])),
        "Accordions_AccordionStackBase_lambda_260" => Some((p_Accordions_AccordionStackBase_lambda_260 as ProcFn, &["setOpen", "ownKey"])),
        "NumberSlider_NumberSliderRenderer_lambda_261" => Some((p_NumberSlider_NumberSliderRenderer_lambda_261 as ProcFn, &["valueSingle", "marksLabel"])),
        "NumberSlider_NumberSliderRenderer_lambda_262" => Some((p_NumberSlider_NumberSliderRenderer_lambda_262 as ProcFn, &["markValue", "marks", "valuetext"])),
        "NumberSlider_ThumbComponent" => Some((p_NumberSlider_ThumbComponent as ProcFn, &["arg_0"])),
        "NumberSlider_NumberSliderRenderer_lambda_263" => Some((p_NumberSlider_NumberSliderRenderer_lambda_263 as ProcFn, &["index", "onChange", "storeKeys", "schema", "required"])),
        "NumberSlider_NumberSliderRenderer_lambda_264" => Some((p_NumberSlider_NumberSliderRenderer_lambda_264 as ProcFn, &["e", "newValue", "listMode", "schema", "onChange", "storeKeys", "required"])),
        "NumberSlider_NumberSliderRenderer_lambda_265" => Some((p_NumberSlider_NumberSliderRenderer_lambda_265 as ProcFn, &["onChange", "storeKeys", "min", "defaultVal", "schema", "required"])),
        "ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_125_lambda_266" => Some((p_ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_125_lambda_266 as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase" => Some((p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_126_lambda_267" => Some((p_ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_126_lambda_267 as ProcFn, &["valueSchema", "onChange", "storeKeys", "required", "value"])),
        "ds_material_src_Widgets_Select_Select_Select_lambda_127_lambda_268" => Some((p_ds_material_src_Widgets_Select_Select_Select_lambda_127_lambda_268 as ProcFn, &["oof", "selected"])),
        "ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130_lambda_269" => Some((p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130_lambda_269 as ProcFn, &["s", "valueSchemas", "t"])),
        "SelectChips_SelectChipsBase_lambda_133_lambda_270" => Some((p_SelectChips_SelectChipsBase_lambda_133_lambda_270 as ProcFn, &["schema", "itemSchema", "onChange", "storeKeys", "required", "value", "itemValue"])),
        "TextFieldIcon_useComputeIcon_lambda_271" => Some((p_TextFieldIcon_useComputeIcon_lambda_271 as ProcFn, &["baseInputProps", "icon", "iconEnd"])),
        "WidgetOptionsRead_MultiOptionsItemsBase" => Some((p_WidgetOptionsRead_MultiOptionsItemsBase as ProcFn, &["arg_0"])),
        "WidgetOptionsRead_SingleOptionItem_lambda_272" => Some((p_WidgetOptionsRead_SingleOptionItem_lambda_272 as ProcFn, &["s", "value"])),
        "TableRowActionDelete_TableRowActionDelete_lambda_103_lambda_256_lambda_336" => Some((p_TableRowActionDelete_TableRowActionDelete_lambda_103_lambda_256_lambda_336 as ProcFn, &["p", "value", "showRows"])),
        "Accordions_AccordionStackBase_lambda_260_lambda_337" => Some((p_Accordions_AccordionStackBase_lambda_260_lambda_337 as ProcFn, &["k", "ownKey"])),
        "NumberSlider_ThumbComponent_lambda_338" => Some((p_NumberSlider_ThumbComponent_lambda_338 as ProcFn, &["setHover"])),
        "NumberSlider_ThumbComponent_lambda_339" => Some((p_NumberSlider_ThumbComponent_lambda_339 as ProcFn, &["setHover"])),
        "NumberSlider_ThumbComponent_lambda_340" => Some((p_NumberSlider_ThumbComponent_lambda_340 as ProcFn, &["setHover"])),
        "NumberSlider_ThumbComponent_lambda_341" => Some((p_NumberSlider_ThumbComponent_lambda_341 as ProcFn, &["setHover"])),
        "NumberSlider_ThumbComponent_lambda_342" => Some((p_NumberSlider_ThumbComponent_lambda_342 as ProcFn, &["onDelete", "p"])),
        "NumberSlider_NumberSliderRenderer_lambda_263_lambda_343" => Some((p_NumberSlider_NumberSliderRenderer_lambda_263_lambda_343 as ProcFn, &["arg_0", "index"])),
        "NumberSlider_NumberSliderRenderer_lambda_264_lambda_344" => Some((p_NumberSlider_NumberSliderRenderer_lambda_264_lambda_344 as ProcFn, &["listMode", "newValue"])),
        "NumberSlider_NumberSliderRenderer_lambda_265_lambda_345" => Some((p_NumberSlider_NumberSliderRenderer_lambda_265_lambda_345 as ProcFn, &["arg_0", "min", "defaultVal"])),
        "ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346" => Some((p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346 as ProcFn, &["arg_0", "i", "value", "disabled", "storeKeys", "keysToName", "onChange", "parentSchema", "required"])),
        "ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130_lambda_269_lambda_347" => Some((p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase_lambda_130_lambda_269_lambda_347 as ProcFn, &["oof", "s"])),
        "SelectChips_SelectChipsBase_lambda_133_lambda_270_lambda_349" => Some((p_SelectChips_SelectChipsBase_lambda_133_lambda_270_lambda_349 as ProcFn, &["arg_0", "value", "itemValue"])),
        "WidgetOptionsRead_MultiOptionsItemsBase_lambda_350" => Some((p_WidgetOptionsRead_MultiOptionsItemsBase_lambda_350 as ProcFn, &["v", "value"])),
        "WidgetOptionsRead_MultiOptionsItemsBase_lambda_351" => Some((p_WidgetOptionsRead_MultiOptionsItemsBase_lambda_351 as ProcFn, &["arg_0", "i", "dense", "activeValueSchemas"])),
        "ds_material_src_Widgets_OptionsCheck_OptionsCheck_checkActive" => Some((p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_checkActive as ProcFn, &["list", "name"])),
        "ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionCheck" => Some((p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionCheck as ProcFn, &["arg_0"])),
        "ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346_lambda_380" => Some((p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346_lambda_380 as ProcFn, &["onChange", "storeKeys", "oneOfVal", "parentSchema", "required"])),
        "WidgetOptionsRead_checkActive" => Some((p_WidgetOptionsRead_checkActive as ProcFn, &["list", "name"])),
        "ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346_lambda_380_lambda_399" => Some((p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValuesBase_lambda_346_lambda_380_lambda_399 as ProcFn, &["arg_0", "oneOfVal"])),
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
