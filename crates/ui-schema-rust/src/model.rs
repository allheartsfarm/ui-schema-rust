// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/json-pointer@0.5.0-alpha.2 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_json_pointer::model::*;

/// isSomeSchema (packages/ui-schema/src/CommonTypings/CommonTypings.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/CommonTypings/CommonTypings.ts:23#isSomeSchema
pub fn p_CommonTypings_isSomeSchema(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::port("immutable.Map.isMap", &[(*v_schema).clone()], "Map.isMap")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// fromJSOrderedStrict (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:27#fromJSOrderedStrict
pub fn p_createMap_fromJSOrderedStrict(bound: &[V], args: &[V]) -> R {
    let v_js = args.get(0).unwrap_or(&V::Undef);
    return Ok((traced("createMap_fromJSOrdered", &[(*v_js).clone()], p_createMap_fromJSOrdered)?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createOrderedStrict (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:39#createOrderedStrict
pub fn p_createMap_createOrderedStrict(bound: &[V], args: &[V]) -> R {
    let v_data = args.get(0).unwrap_or(&V::Undef);
    return Ok((traced("createMap_createOrdered", &[(*v_data).clone()], p_createMap_createOrdered)?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createOrderedMapStrict (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:45#createOrderedMapStrict
pub fn p_createMap_createOrderedMapStrict(bound: &[V], args: &[V]) -> R {
    let v_data = args.get(0).unwrap_or(&V::Undef);
    return Ok((traced("createMap_createOrderedMap", &[(*v_data).clone()], p_createMap_createOrderedMap)?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createMapStrict (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:51#createMapStrict
pub fn p_createMap_createMapStrict(bound: &[V], args: &[V]) -> R {
    let v_data = args.get(0).unwrap_or(&V::Undef);
    return Ok((traced("createMap_createMap", &[(*v_data).clone()], p_createMap_createMap)?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// fromJSOrdered (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:58#fromJSOrdered
pub fn p_createMap_fromJSOrdered(bound: &[V], args: &[V]) -> R {
    let v_js = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_8: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    if (!(type_is(v_js, "object")) || (strict_eq(v_js, &V::Null))) {
        v_t_8 = (*v_js).clone();
    } else {
        if (kind_is(v_js, "list")) {
            v_t_7 = (adapters::lib_method("immutable.toList", &[(adapters::lib_method("immutable.map", &[(adapters::port("immutable.Seq", &[(*v_js).clone()], "Seq")?), declared_value(export_value(p_createMap_fromJSOrdered, "fromJSOrdered", "createMap_fromJSOrdered"), p_createMap_fromJSOrdered as ProcFn)], "")?)], "")?);
        } else {
            v_t_7 = (adapters::lib_method("immutable.toOrderedMap", &[(adapters::lib_method("immutable.map", &[(adapters::port("immutable.Seq", &[(*v_js).clone()], "Seq")?), declared_value(export_value(p_createMap_fromJSOrdered, "fromJSOrdered", "createMap_fromJSOrdered"), p_createMap_fromJSOrdered as ProcFn)], "")?)], "")?);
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
    let v_data = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_5: V = V::Undef;
    if (kind_is(v_data, "list")) {
        v_t_5 = (adapters::port("immutable.List", &[(traced("createMap_fromJSOrdered", &[(*v_data).clone()], p_createMap_fromJSOrdered)?)], "List")?);
    } else {
        v_t_5 = (adapters::port("immutable.OrderedMap", &[(traced("createMap_fromJSOrdered", &[(*v_data).clone()], p_createMap_fromJSOrdered)?)], "OrderedMap")?);
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createOrderedMap (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:73#createOrderedMap
pub fn p_createMap_createOrderedMap(bound: &[V], args: &[V]) -> R {
    let v_data = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::port("immutable.OrderedMap", &[(traced("createMap_fromJSOrdered", &[(*v_data).clone()], p_createMap_fromJSOrdered)?)], "OrderedMap")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createMap (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:76#createMap
pub fn p_createMap_createMap(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call({ static SITE: u8 = 0; &SITE as *const u8 as usize }, bound, args, usize::MAX, "", p_createMap_createMap_run)
}
fn p_createMap_createMap_run(bound: &[V], args: &[V]) -> R {
    let v_data = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::port("immutable.Map", &[(adapters::port("immutable.fromJS", &[(*v_data).clone()], "fromJS")?)], "Map")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getTranslatableEnum (packages/ui-schema/src/getTranslatableEnum/getTranslatableEnum.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getTranslatableEnum/getTranslatableEnum.ts:9#getTranslatableEnum
pub fn p_getTranslatableEnum_getTranslatableEnum(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    return Ok((if (type_is(v_value, "boolean")) { (if (truthy(v_value)) { crate::lit!("yes") } else { crate::lit!("no") }) } else { (if (strict_eq(v_value, &V::Null)) { crate::lit!("null") } else { (*v_value).clone() }) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// matchWidget (packages/ui-schema/src/matchWidget/matchWidget.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/matchWidget/matchWidget.ts:12#matchWidget
pub fn p_matchWidget_matchWidget(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_widgetName: V = V::Undef;
    let mut v_schemaType: V = V::Undef;
    let mut v_widgets: V = V::Undef;
    let mut v_widgetMatch: V = V::Undef;
    let mut v_distinctInputType: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("widgetName"), &V::Null)?;
    v_widgetName = (member(v_arg_0, &crate::lit!("widgetName"))?);
    v_schemaType = (member(v_arg_0, &crate::lit!("schemaType"))?);
    v_widgets = (member(v_arg_0, &crate::lit!("widgets"))?);
    v_widgetMatch = V::Null;
    if (truthy(&v_widgetName)) {
        if ((truthy(&v_widgets)) && (truthy(&member(&v_widgets, &v_widgetName)?))) {
            v_widgetMatch = obj_lit(vec![("Widget", member(&v_widgets, &v_widgetName)?), ("id", v_widgetName.clone()), ("scope", crate::lit!("custom"))]);
        } else {
            return Err((class_new(class_ErrorNoWidgetMatches_ErrorNoWidgetMatches(), &[crate::lit!("custom"), v_widgetName.clone()])?));
        }
    } else if (truthy(&v_schemaType)) {
        v_distinctInputType = (traced("schemaTypeToDistinct_schemaTypeToDistinct", &[v_schemaType.clone(), V::Undef], p_schemaTypeToDistinct_schemaTypeToDistinct)?);
        if (truthy(&v_distinctInputType)) {
            if (truthy(&(if ((strict_eq(&v_widgets, &V::Null)) || matches!(v_widgets, V::Undef)) { V::Undef } else { member(&v_widgets, &v_distinctInputType)? }))) {
                v_widgetMatch = obj_lit(vec![("Widget", member(&v_widgets, &v_distinctInputType)?), ("id", v_distinctInputType.clone()), ("scope", crate::lit!("type"))]);
            } else if (strict_eq(&v_distinctInputType, &crate::lit!("null"))) {
                v_widgetMatch = obj_lit(vec![("Widget", V::Null), ("scope", crate::lit!("type")), ("id", v_distinctInputType.clone())]);
            } else {
                return Err((class_new(class_ErrorNoWidgetMatches_ErrorNoWidgetMatches(), &[crate::lit!("type"), v_distinctInputType.clone()])?));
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
    let v_scope = args.get(0).unwrap_or(&V::Undef);
    let v_widgetId = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("js.JSON.stringify", &[(*v_scope).clone()], "JSON.stringify")?;
    v_port_2 = adapters::port("js.JSON.stringify", &[(*v_widgetId).clone()], "JSON.stringify")?;
    return Ok(arr(vec![add(&add(&add(&crate::lit!("No widget matches for scope: "), &string_of(&v_port_1)?)?, &crate::lit!(" and id: "))?, &string_of(&v_port_2)?)?]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ErrorNoWidgetMatches (a new one)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/matchWidget/ErrorNoWidgetMatches.ts:5#ErrorNoWidgetMatches (a new one)
pub fn p_ErrorNoWidgetMatches_ErrorNoWidgetMatches_init(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let v_scope = args.get(1).unwrap_or(&V::Undef);
    let v_widgetId = args.get(2).unwrap_or(&V::Undef);
    let _ = put(v_this, &crate::lit!("scope"), V::Undef).map(|_| V::Null)?;
    let _ = put(v_this, &crate::lit!("widgetId"), V::Undef).map(|_| V::Null)?;
    let _ = put(v_this, &crate::lit!("scope"), (*v_scope).clone()).map(|_| V::Null)?;
    let _ = put(v_this, &crate::lit!("widgetId"), (*v_widgetId).clone()).map(|_| V::Null)?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaPluginStack (packages/ui-schema/src/SchemaPluginStack/SchemaPluginStack.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaPluginStack/SchemaPluginStack.ts:3#SchemaPluginStack
pub fn p_SchemaPluginStack_SchemaPluginStack(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let v_schemaPlugins = args.get(1).unwrap_or(&V::Undef);
    let mut v_scope_1: V = V::Undef;
    let mut v_acc_3: V = V::Undef;
    let mut v_i_2: V = V::Undef;
    let mut v_propsPlugin: V = V::Undef;
    let mut v_ret_5: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_partialProps: V = V::Undef;
    v_scope_1 = obj(vec![]);
    let _ = put(&v_scope_1, &crate::lit!("props"), (*v_props).clone()).map(|_| V::Null)?;
    if (!(kind_is(v_schemaPlugins, "list")) && !(kind_is(&property(v_schemaPlugins, &crate::lit!("forEach"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("schemaPlugins.forEach is not a function")], "schemaPlugins.forEach")?));
    } else {
        v_acc_3 = V::Null;
        v_i_2 = n(1.0_f64);
        while truthy(&compare("le", &v_i_2, &count(&coalesce(v_schemaPlugins, &arr(vec![])))?)?) {
            v_propsPlugin = at(v_schemaPlugins, &v_i_2)?;
            v_ret_5 = V::Null;
            if (true) {
                if !(type_is(&member_lit(&v_propsPlugin, "handle")?, "function")) {
                    v_ret_5 = V::Undef;
                } else if (type_is(&member_lit(&v_propsPlugin, "should")?, "function")) {
                    if !(truthy(&(method_call(&v_propsPlugin, &crate::lit!("should"), &[member_lit(&v_scope_1, "props")?], false, false, "propsPlugin.should")?))) {
                        if (type_is(&member_lit(&v_propsPlugin, "noHandle")?, "function")) {
                            v_called_7 = method_call(&v_propsPlugin, &crate::lit!("noHandle"), &[member_lit(&v_scope_1, "props")?], false, false, "propsPlugin.noHandle")?;
                            let _ = put(&v_scope_1, &crate::lit!("props"), merge_list(&[member_lit(&v_scope_1, "props")?, v_called_7.clone()])?).map(|_| V::Null)?;
                        }
                        v_ret_5 = V::Undef;
                    } else {
                        v_called_8 = method_call(&v_propsPlugin, &crate::lit!("handle"), &[member_lit(&v_scope_1, "props")?], false, false, "propsPlugin.handle")?;
                        v_partialProps = v_called_8.clone();
                        if (truthy(&v_partialProps)) {
                            let _ = put(&v_scope_1, &crate::lit!("props"), merge_list(&[member_lit(&v_scope_1, "props")?, v_partialProps.clone()])?).map(|_| V::Null)?;
                        }
                    }
                } else {
                    v_called_8 = method_call(&v_propsPlugin, &crate::lit!("handle"), &[member_lit(&v_scope_1, "props")?], false, false, "propsPlugin.handle")?;
                    v_partialProps = v_called_8.clone();
                    if (truthy(&v_partialProps)) {
                        let _ = put(&v_scope_1, &crate::lit!("props"), merge_list(&[member_lit(&v_scope_1, "props")?, v_partialProps.clone()])?).map(|_| V::Null)?;
                    }
                }
            }
            v_i_2 = add(&v_i_2, &n(1.0_f64))?;
        }
        return Ok(member_lit(&v_scope_1, "props")?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// findBranch (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:46#findBranch
pub fn p_SchemaResource_findBranch(bound: &[V], args: &[V]) -> R {
    let v_schemaLocationPointer = args.get(0).unwrap_or(&V::Undef);
    let v_branch = args.get(1).unwrap_or(&V::Undef);
    return Ok((traced("walkPointer_walkPointer", &[(*v_schemaLocationPointer).clone(), (*v_branch).clone(), proc_value(p_SchemaResource_findBranch_lambda_1, vec![], "")], p_walkPointer_walkPointer)?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resourceFromSchema (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:79#resourceFromSchema
pub fn p_SchemaResource_resourceFromSchema(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let mut v_context = arg(args, 1);
    let mut v_scope_1: V = V::Undef;
    let mut v_refs: V = V::Undef;
    let mut v_rootSchema: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_getSchema: V = V::Undef;
    let mut v_open: V = V::Undef;
    let mut v_currentBranch: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_obj_7: V = V::Undef;
    let mut v_key_8: V = V::Undef;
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
    if matches!(v_context, V::Undef) {
        v_context = obj(vec![]);
    }
    v_scope_1 = obj(vec![]);
    v_refs = obj(vec![]);
    v_rootSchema = (*v_schema).clone();
    v_called_2 = method_call(&v_rootSchema, &crate::lit!("get"), &[crate::lit!("$schema")], false, false, "rootSchema.get")?;
    v_r_3 = traced("Canonical_makeCanonical", &[obj_lit(vec![("schema", v_rootSchema.clone()), ("location", arr(vec![])), ("ancestorCanonical", V::Undef), ("ancestorLocation", V::Undef), ("retrievalUri", (if ((strict_eq(&v_context, &V::Null)) || matches!(v_context, V::Undef)) { V::Undef } else { member_lit(&v_context, "retrievalUri")? }))])], p_Canonical_makeCanonical)?;
    if (kind_is(&v_r_3, "error")) {
        return Ok(v_r_3.clone());
    } else {
        let _ = put(&v_scope_1, &crate::lit!("schemaBranch"), obj_lit(vec![("type", crate::lit!("schema")), ("value", proc_value(p_SchemaResource_resourceFromSchema_lambda_2, vec![v_rootSchema.clone()], "value")), ("ancestor", V::Undef), ("dialect", (if (truthy(&v_called_2)) { v_called_2.clone() } else { (if ((strict_eq(&v_context, &V::Null)) || matches!(v_context, V::Undef)) { V::Undef } else { member_lit(&v_context, "dialect")? }) })), ("location", arr(vec![])), ("instanceLocation", arr(vec![])), ("root", proc_value(p_SchemaResource_resourceFromSchema_lambda_3, vec![v_scope_1.clone()], "root")), ("canonical", v_r_3.clone())])).map(|_| V::Null)?;
        v_getSchema = proc_value(p_SchemaResource_resourceFromSchema_lambda_4, vec![v_context.clone(), v_scope_1.clone()], "getSchema");
        let _ = put(&v_scope_1, &crate::lit!("resource"), obj_lit(vec![("branch", member_lit(&v_scope_1, "schemaBranch")?), ("schemas", obj(vec![])), ("refs", obj(vec![])), ("findRef", proc_value(p_SchemaResource_resourceFromSchema_lambda_5, vec![v_getSchema.clone(), v_scope_1.clone()], "findRef"))])).map(|_| V::Null)?;
        v_open = arr(vec![member_lit(&v_scope_1, "schemaBranch")?]);
        while (true) {
            if !(truthy(&length_of(&v_open))) {
            } else {
                v_currentBranch = (method_call(&v_open, &crate::lit!("pop"), &[], false, false, "open.pop")?);
                v_r_5 = traced("walkBranch_walkBranch", &[v_currentBranch.clone(), merge_then(&[v_context.clone()], vec![("dialect", member_lit(&v_currentBranch, "dialect")?)])?, obj_lit(vec![("onSchema", proc_value(p_SchemaResource_resourceFromSchema_lambda_6, vec![v_open.clone()], "onSchema")), ("onRef", proc_value(p_SchemaResource_resourceFromSchema_lambda_7, vec![v_currentBranch.clone(), v_refs.clone()], "onRef"))])], p_walkBranch_walkBranch)?;
                if (kind_is(&v_r_5, "error")) {
                } else {
                    if (truthy(&member(&member_lit(&member_lit(&v_scope_1, "resource")?, "schemas")?, &member_lit(&member_lit(&v_currentBranch, "canonical")?, "canonical")?)?)) {
                    } else {
                        v_obj_7 = member_lit(&member_lit(&v_scope_1, "resource")?, "schemas")?;
                        v_key_8 = member_lit(&member_lit(&v_currentBranch, "canonical")?, "canonical")?;
                        let _ = put(&v_obj_7, &v_key_8, v_currentBranch.clone()).map(|_| V::Null)?;
                        continue;
                    }
                    return Err((adapters::port("js.new.Error", &[add(&add(&add(&add(&add(&crate::lit!("Duplicate schema resource with canonical: "), &string_of(&member_lit(&member_lit(&v_currentBranch, "canonical")?, "canonical")?)?)?, &crate::lit!("\nfound in: "))?, &string_of(&member_lit(&member_lit(&v_currentBranch, "canonical")?, "canonicalLocation")?)?)?, &crate::lit!("\nalready found in: "))?, &string_of(&member_lit(&member_lit(&member(&member_lit(&member_lit(&v_scope_1, "resource")?, "schemas")?, &member_lit(&member_lit(&v_currentBranch, "canonical")?, "canonical")?)?, "canonical")?, "canonicalLocation")?)?)?], "")?));
                }
                return Ok(v_r_5.clone());
            }
            break;
        }
        v_keys_9 = keys_in(&v_refs)?;
        v_i_10 = n(1.0_f64);
        while truthy(&compare("le", &v_i_10, &count(&v_keys_9)?)?) {
            v_canonicalRef = at(&v_keys_9, &v_i_10)?;
            v_called_11 = method_call(&member_lit(&v_scope_1, "resource")?, &crate::lit!("findRef"), &[v_canonicalRef.clone()], false, false, "resource.findRef")?;
            let _ = put(&v_scope_1, &crate::lit!("refBranch"), v_called_11.clone()).map(|_| V::Null)?;
            if (truthy(&member_lit(&v_scope_1, "refBranch")?)) {
                v_obj_12 = member_lit(&member_lit(&v_scope_1, "resource")?, "refs")?;
                v_was_13 = member(&v_obj_12, &v_canonicalRef)?;
                if !(truthy(&v_was_13)) {
                    v_was_13 = arr(vec![]);
                    let _ = put(&v_obj_12, &v_canonicalRef, v_was_13.clone()).map(|_| V::Null)?;
                }
                v_called_14 = method_call(&member(&v_refs, &v_canonicalRef)?, &crate::lit!("forEach"), &[proc_value(p_SchemaResource_resourceFromSchema_lambda_8, vec![v_canonicalRef.clone(), v_scope_1.clone()], "")], false, false, "")?;
            } else {
                v_obj_15 = member_lit(&v_scope_1, "resource")?;
                v_was_16 = member_lit(&v_obj_15, "unresolved")?;
                if !(truthy(&v_was_16)) {
                    v_was_16 = obj(vec![]);
                    let _ = put(&v_obj_15, &crate::lit!("unresolved"), v_was_16.clone()).map(|_| V::Null)?;
                }
                v_obj_17 = member_lit(&member_lit(&v_scope_1, "resource")?, "unresolved")?;
                let _ = put(&v_obj_17, &v_canonicalRef, member(&v_refs, &v_canonicalRef)?).map(|_| V::Null)?;
            }
            v_i_10 = add(&v_i_10, &n(1.0_f64))?;
        }
        return Ok(member_lit(&v_scope_1, "resource")?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getBaseUrl (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:53#getBaseUrl
pub fn p_Canonical_getBaseUrl(bound: &[V], args: &[V]) -> R {
    let v_url = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_1: V = V::Undef;
    let mut v_caught_2: V = V::Undef;
    let mut v_exit_3: V = V::Undef;
    let mut v_returned_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_currentRootUrl: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_e: V = V::Undef;
    v_t_1 = V::Bool(strict_eq(v_url, &crate::lit!("")));
    if (truthy(&v_t_1.clone()) || (truthy(&starts_with(v_url, &crate::lit!("#"))?))) {
        return Ok(crate::lit!(""));
    } else {
        v_caught_2 = V::Null;
        v_exit_3 = V::Null;
        v_returned_4 = V::Undef;
        if (true) {
            match adapters::port("js.new.URL", &[(*v_url).clone()], "") { Ok(x) => { v_port_5 = x; } Err(e) => { v_caught_2 = e; } }
            if (!strict_eq(&v_caught_2, &V::Null)) {
            } else {
                v_currentRootUrl = v_port_5.clone();
                match adapters::port("js.origin", &[v_currentRootUrl.clone()], "") { Ok(x) => { v_port_6 = x; } Err(e) => { v_caught_2 = e; } }
                if (!strict_eq(&v_caught_2, &V::Null)) {
                } else {
                    match adapters::port("js.pathname", &[v_currentRootUrl.clone()], "") { Ok(x) => { v_port_7 = x; } Err(e) => { v_caught_2 = e; } }
                    if (!strict_eq(&v_caught_2, &V::Null)) {
                    } else {
                        v_exit_3 = crate::lit!("return");
                        v_returned_4 = add(&v_port_6, &v_port_7)?;
                    }
                }
            }
        }
        if (!strict_eq(&v_caught_2, &V::Null)) {
            v_e = (if (kind_is(&v_caught_2, "error")) { get(&v_caught_2, "value")? } else { v_caught_2.clone() });
            return Ok(add(&(if (truthy(&starts_with(v_url, &crate::lit!("/"))?)) { crate::lit!("") } else { crate::lit!("/") }), &member(&split(v_url, &crate::lit!("[?#]"))?, &n(0.0_f64))?)?);
        } else if (strict_eq(&v_exit_3, &crate::lit!("return"))) {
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
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_id: V = V::Undef;
    let mut v_parent: V = V::Undef;
    let mut v_retrievalUri: V = V::Undef;
    let mut v_canonical: V = V::Undef;
    let mut v_protoPos: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_left_7: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("id"), &V::Null)?;
    v_id = (member(v_arg_0, &crate::lit!("id"))?);
    v_parent = (member(v_arg_0, &crate::lit!("parent"))?);
    v_retrievalUri = (member(v_arg_0, &crate::lit!("retrievalUri"))?);
    v_canonical = V::Undef;
    v_protoPos = (method_call(&v_id, &crate::lit!("indexOf"), &[crate::lit!("://")], false, false, "id.indexOf")?);
    v_t_8 = (match (&v_protoPos,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) != -1.0_f64)), _ => V::Bool(!strict_eq(&v_protoPos, &n(-1.0_f64))) });
    if truthy(&v_t_8) {
        v_left_7 = v_protoPos.clone();
        v_called_6 = method_call(&v_id, &crate::lit!("indexOf"), &[crate::lit!("/")], false, false, "id.indexOf")?;
        v_t_8 = (match (&v_left_7, &v_called_6,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &v_left_7, &v_called_6)? });
    }
    if (truthy(&v_t_8)) {
        v_canonical = v_id.clone();
    } else {
        if (truthy(&(if ((strict_eq(&v_parent, &V::Null)) || matches!(v_parent, V::Undef)) { V::Undef } else { member_lit(&v_parent, "canonical")? }))) {
            v_t_12 = (p_Canonical_resolveUri(&[], &[member_lit(&v_parent, "canonical")?, v_id.clone()])?);
        } else {
            if (truthy(&v_retrievalUri)) {
                v_t_11 = (p_Canonical_resolveUri(&[], &[v_retrievalUri.clone(), v_id.clone()])?);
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
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_ancestorCanonical: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_ancestorLocation: V = V::Undef;
    let mut v_location: V = V::Undef;
    let mut v_retrievalUri: V = V::Undef;
    let mut v_canonical: V = V::Undef;
    let mut v_canonicalLocation: V = V::Undef;
    let mut v_anchor: V = V::Undef;
    let mut v_relId: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_isRoot: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_r_21: V = V::Undef;
    let mut v_r_22: V = V::Undef;
    let mut v_r_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_r_28: V = V::Undef;
    let mut v_r_29: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_ancestorCanonical = (member(v_arg_0, &crate::lit!("ancestorCanonical"))?);
    v_part_4 = member(v_arg_0, &crate::lit!("ancestorLocation"))?;
    if matches!(v_part_4, V::Undef) {
        v_part_4 = arr(vec![]);
    }
    v_ancestorLocation = v_part_4.clone();
    v_location = (member(v_arg_0, &crate::lit!("location"))?);
    v_retrievalUri = (member(v_arg_0, &crate::lit!("retrievalUri"))?);
    v_canonical = V::Undef;
    v_canonicalLocation = V::Undef;
    v_anchor = V::Undef;
    if (truthy(&(method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("$id")], false, false, "schema.get")?))) {
        v_canonical = (traced("Canonical_resolveCanonicalId", &[obj_lit(vec![("id", (method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("$id")], false, false, "schema.get")?)), ("parent", v_ancestorCanonical.clone()), ("retrievalUri", v_retrievalUri.clone())])], p_Canonical_resolveCanonicalId)?);
        v_relId = (p_Canonical_getHashPortion(&[], &[v_canonical.clone()])?);
        if (truthy(&v_relId)) {
            v_anchor = v_relId.clone();
        }
    } else {
        v_port_11 = adapters::loop_port("items", &[v_ancestorLocation.clone()], "ancestorLocation")?;
        v_port_12 = adapters::loop_port("items", &[v_location.clone()], "location")?;
        v_r_13 = p_Canonical_resolveCanonicalLocation(&[], &[obj_lit(vec![("parent", v_ancestorCanonical.clone()), ("location", concatenate(&[v_port_11.clone(), v_port_12.clone()])), ("retrievalUri", v_retrievalUri.clone())])])?;
        if (kind_is(&v_r_13, "error")) {
            return Ok(v_r_13.clone());
        } else {
            v_canonicalLocation = v_r_13.clone();
            v_canonical = v_canonicalLocation.clone();
        }
    }
    if (truthy(&(method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?))) {
        if (truthy(&starts_with(&(method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?), &crate::lit!("#"))?)) {
            return Err((adapters::port("js.new.Error", &[add(&crate::lit!("Invalid $anchor, must not start with hashtag: "), &string_of(&(method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?))?)?], "")?));
        } else {
            v_canonical = (traced("Canonical_resolveCanonicalId", &[obj_lit(vec![("id", add(&crate::lit!("#"), &(method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?))?), ("parent", obj_lit(vec![("canonical", v_canonical.clone())])), ("retrievalUri", v_retrievalUri.clone())])], p_Canonical_resolveCanonicalId)?);
            v_anchor = (method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?);
        }
    }
    v_isRoot = V::Undef;
    if (truthy(&(if ((strict_eq(&v_ancestorCanonical, &V::Null)) || matches!(v_ancestorCanonical, V::Undef)) { V::Undef } else { member_lit(&v_ancestorCanonical, "canonical")? }))) {
        v_t_24 = V::Bool(strict_eq(&v_canonical, &member_lit(&v_ancestorCanonical, "canonical")?));
        if truthy(&not(&v_t_24)) {
            v_r_21 = traced("Canonical_getBaseUrl", &[member_lit(&v_ancestorCanonical, "canonical")?], p_Canonical_getBaseUrl)?;
            v_r_22 = traced("Canonical_getBaseUrl", &[v_canonical.clone()], p_Canonical_getBaseUrl)?;
            v_t_24 = not(&V::Bool(truthy(&(p_Canonical_areSameBase(&[], &[v_r_21.clone(), v_r_22.clone()])?))));
        }
        if (truthy(&v_t_24)) {
            v_isRoot = V::Bool(true);
            v_r_25 = p_Canonical_resolveCanonicalLocation(&[], &[obj_lit(vec![("parent", obj_lit(vec![("canonical", v_canonical.clone())])), ("location", arr(vec![])), ("retrievalUri", v_retrievalUri.clone())])])?;
            if (kind_is(&v_r_25, "error")) {
                return Ok(v_r_25.clone());
            } else {
                v_canonicalLocation = v_r_25.clone();
            }
        } else {
            v_port_26 = adapters::loop_port("items", &[v_ancestorLocation.clone()], "ancestorLocation")?;
            v_port_27 = adapters::loop_port("items", &[v_location.clone()], "location")?;
            v_r_28 = p_Canonical_resolveCanonicalLocation(&[], &[obj_lit(vec![("parent", v_ancestorCanonical.clone()), ("location", concatenate(&[v_port_26.clone(), v_port_27.clone()])), ("retrievalUri", v_retrievalUri.clone())])])?;
            if (kind_is(&v_r_28, "error")) {
                return Ok(v_r_28.clone());
            } else {
                v_canonicalLocation = v_r_28.clone();
            }
        }
    } else {
        v_isRoot = V::Bool(true);
        v_r_29 = p_Canonical_resolveCanonicalLocation(&[], &[obj_lit(vec![("parent", obj_lit(vec![("canonical", v_canonical.clone())])), ("location", arr(vec![])), ("retrievalUri", v_retrievalUri.clone())])])?;
        if (kind_is(&v_r_29, "error")) {
            return Ok(v_r_29.clone());
        } else {
            v_canonicalLocation = v_r_29.clone();
        }
    }
    return Ok(obj_lit(vec![("canonical", v_canonical.clone()), ("canonicalLocation", v_canonicalLocation.clone()), ("anchor", v_anchor.clone()), ("isRoot", v_isRoot.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaTypeIs (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeIs/schemaTypeIs.ts:13#schemaTypeIs
pub fn p_schemaTypeIs_schemaTypeIs(bound: &[V], args: &[V]) -> R {
    let v_isType = args.get(0).unwrap_or(&V::Undef);
    let v_expectedType = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_3: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    v_t_3 = not(&is_undefined(v_isType));
    if truthy(&v_t_3) {
        if (type_is(v_isType, "string")) {
            v_t_2 = V::Bool(strict_eq(v_isType, v_expectedType));
        } else {
            v_t_2 = (adapters::lib_method("immutable.includes", &[(*v_isType).clone(), (*v_expectedType).clone()], "isType.includes")?);
        }
        v_t_3 = v_t_2.clone();
    }
    return Ok(V::Bool(truthy(&v_t_3)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaTypeIsNumeric (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeIs/schemaTypeIs.ts:24#schemaTypeIsNumeric
pub fn p_schemaTypeIs_schemaTypeIsNumeric(bound: &[V], args: &[V]) -> R {
    let v_type = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_3: V = V::Undef;
    v_t_3 = (traced("schemaTypeIs_schemaTypeIs", &[(*v_type).clone(), crate::lit!("number")], p_schemaTypeIs_schemaTypeIs)?);
    if !(truthy(&v_t_3)) {
        v_t_3 = (traced("schemaTypeIs_schemaTypeIs", &[(*v_type).clone(), crate::lit!("integer")], p_schemaTypeIs_schemaTypeIs)?);
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaTypeIsAny (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeIs/schemaTypeIs.ts:36#schemaTypeIsAny
pub fn p_schemaTypeIs_schemaTypeIsAny(bound: &[V], args: &[V]) -> R {
    let v_isType = args.get(0).unwrap_or(&V::Undef);
    let v_expectedTypes = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_3: V = V::Undef;
    let mut v_c: V = V::Undef;
    let mut v_i_4: V = V::Undef;
    let mut v_v: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    if truthy(&is_undefined(v_isType)) {
        return Ok(V::Bool(false));
    } else if (type_is(v_isType, "string")) {
        return Ok((method_call(v_expectedTypes, &crate::lit!("includes"), &[(*v_isType).clone()], false, false, "expectedTypes.includes")?));
    } else {
        v_t_3 = V::Bool(kind_is(v_isType, "list"));
        if truthy(&not(&v_t_3)) {
            v_t_3 = (adapters::port("immutable.List.isList", &[(*v_isType).clone()], "List.isList")?);
        }
        if (truthy(&v_t_3)) {
            v_c = V::Bool(false);
            v_i_4 = n(1.0_f64);
            while truthy(&compare("le", &v_i_4, &count(&coalesce(v_expectedTypes, &arr(vec![])))?)?) {
                v_v = at(v_expectedTypes, &v_i_4)?;
                v_t_6 = v_c.clone();
                if !(truthy(&v_t_6)) {
                    v_t_6 = (adapters::lib_method("immutable.includes", &[(*v_isType).clone(), v_v.clone()], "")?);
                }
                v_c = v_t_6.clone();
                v_i_4 = add(&v_i_4, &n(1.0_f64))?;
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
    let v_isType = args.get(0).unwrap_or(&V::Undef);
    let v_expectedType = args.get(1).unwrap_or(&V::Undef);
    let mut v_ignoreTypes = arg(args, 2);
    let mut v_t_3: V = V::Undef;
    let mut v_foundExpectedType: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_opt_7: V = V::Undef;
    if matches!(v_ignoreTypes, V::Undef) {
        v_ignoreTypes = (p_schemaTypeIsDistinct_ignoreTypesDefault_value(&[], &[])?);
    }
    if (type_is(v_isType, "string")) {
        return Ok(V::Bool(strict_eq(v_isType, v_expectedType)));
    } else {
        v_t_3 = V::Bool(kind_is(v_isType, "list"));
        if truthy(&not(&v_t_3)) {
            v_t_3 = (adapters::port("immutable.List.isList", &[(*v_isType).clone()], "List.isList")?);
        }
        if (truthy(&v_t_3)) {
            v_foundExpectedType = V::Bool(false);
            let mut ao_it_port_4 = adapters::for_of(&[(*v_isType).clone()], "isType")?;
            while let Some(ao_x) = ao_it_port_4.next_value()? {
                v_type = ao_x;
                if (match (&v_type, v_expectedType,) { (V::Str(scalar_0), V::Str(scalar_1),) => (scalar_0 == scalar_1), _ => (strict_eq(&v_type, v_expectedType)) }) {
                    v_foundExpectedType = V::Bool(true);
                    continue;
                }
                if ((strict_eq(&v_ignoreTypes, &V::Null)) || matches!(v_ignoreTypes, V::Undef)) {
                    v_opt_7 = V::Undef;
                } else {
                    v_opt_7 = (adapters::lib_method("immutable.has", &[v_ignoreTypes.clone(), v_type.clone()], "ignoreTypes?.has")?);
                }
                if !(truthy(&v_opt_7)) {
                } else {
                    continue;
                }
                return Ok(V::Bool(false));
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
    let v_schemaType = args.get(0).unwrap_or(&V::Undef);
    let mut v_noInputTypes = arg(args, 1);
    let mut v_distinctInputType: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    if matches!(v_noInputTypes, V::Undef) {
        v_noInputTypes = arr(vec![crate::lit!("null")]);
    }
    v_distinctInputType = V::Undef;
    if !(truthy(v_schemaType)) {
        return Ok(v_distinctInputType.clone());
    } else {
        if (type_is(v_schemaType, "string")) {
            v_distinctInputType = (*v_schemaType).clone();
        } else if ((kind_is(v_schemaType, "list")) && (strict_eq(&member(v_schemaType, &crate::lit!("length"))?, &n(1.0_f64)))) {
            v_distinctInputType = member(v_schemaType, &n(0.0_f64))?;
        } else {
            if ((truthy(&(adapters::port("immutable.List.isList", &[(*v_schemaType).clone()], "List.isList")?))) && (strict_eq(&member(v_schemaType, &crate::lit!("size"))?, &n(1.0_f64)))) {
                v_distinctInputType = (adapters::lib_method("immutable.get", &[(*v_schemaType).clone(), n(0.0_f64)], "")?);
            } else {
                v_t_3 = V::Bool(kind_is(v_schemaType, "list"));
                v_t_5 = (if truthy(&v_t_3) { member(v_schemaType, &crate::lit!("length"))? } else { v_t_3.clone() });
                if !(truthy(&v_t_5)) {
                    v_port_4 = adapters::port("immutable.List.isList", &[(*v_schemaType).clone()], "List.isList")?;
                    v_t_5 = (if (truthy(&v_port_4)) { member(v_schemaType, &crate::lit!("size"))? } else { v_port_4.clone() });
                }
                if (truthy(&v_t_5)) {
                    v_distinctInputType = (adapters::lib_method("immutable.join", &[(adapters::lib_method("immutable.sort", &[((adapters::lib_method("immutable.reduce", &[(*v_schemaType).clone(), proc_value(p_schemaTypeToDistinct_schemaTypeToDistinct_lambda_9, vec![v_noInputTypes.clone()], ""), arr(vec![])], "")?))], "reducedTypes.sort")?), crate::lit!("+")], "")?);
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
    let v_dictionary = args.get(0).unwrap_or(&V::Undef);
    let mut v_locale = arg(args, 1);
    if matches!(v_locale, V::Undef) {
        v_locale = crate::lit!("");
    }
    return Ok(proc_value(p_makeTranslator_makeTranslator_lambda_10, vec![v_locale.clone(), (*v_dictionary).clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getSchemaTranslationRelative (packages/ui-schema/src/TranslatorRelative/TranslatorRelative.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/TranslatorRelative/TranslatorRelative.ts:4#getSchemaTranslationRelative
pub fn p_TranslatorRelative_getSchemaTranslationRelative(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_context = args.get(1).unwrap_or(&V::Undef);
    let v_locale = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_relSchema: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_schemaT: V = V::Undef;
    v_port_1 = adapters::port("immutable.Map.isMap", &[(*v_schema).clone()], "Map.isMap")?;
    v_t_3 = (if (truthy(&v_port_1)) { (*v_context).clone() } else { v_port_1.clone() });
    if (truthy(&v_t_3)) {
        v_t_3 = (adapters::lib_method("immutable.get", &[(*v_context).clone(), crate::lit!("relative")], "context.get")?);
    }
    if (truthy(&v_t_3)) {
        if (truthy(v_locale)) {
            v_t_5 = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), (*v_locale).clone()], "schema.get")?);
        } else {
            v_t_5 = (*v_schema).clone();
        }
        v_relSchema = v_t_5.clone();
        if (truthy(&(adapters::port("immutable.Map.isMap", &[v_relSchema.clone()], "Map.isMap")?))) {
            v_port_7 = adapters::lib_method("immutable.get", &[(*v_context).clone(), crate::lit!("relative")], "context.get")?;
            v_schemaT = (adapters::lib_method("immutable.getIn", &[v_relSchema.clone(), v_port_7.clone()], "relSchema.getIn")?);
            if (truthy(&not(&is_undefined(&v_schemaT))) && (!strict_eq(&v_schemaT, &V::Null))) {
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
    let v__text = args.get(0).unwrap_or(&V::Undef);
    let v_context = args.get(1).unwrap_or(&V::Undef);
    let mut v_schema = arg(args, 2);
    if matches!(v_schema, V::Undef) {
        v_schema = V::Undef;
    }
    return Ok((traced("TranslatorRelative_getSchemaTranslationRelative", &[v_schema.clone(), (*v_context).clone(), V::Undef], p_TranslatorRelative_getSchemaTranslationRelative)?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// beautifyKey (packages/ui-schema/src/Utils/beautify/beautify.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/beautify/beautify.ts:62#beautifyKey
pub fn p_beautify_beautifyKey(bound: &[V], args: &[V]) -> R {
    let v_name = args.get(0).unwrap_or(&V::Undef);
    let mut v_tt = arg(args, 1);
    let mut v_t_2: V = V::Undef;
    if matches!(v_tt, V::Undef) {
        v_tt = V::Bool(true);
    }
    if !(truthy(&v_tt)) {
        if (type_is(v_name, "number")) {
            v_t_2 = (adapters::port("js.String", &[(*v_name).clone()], "String")?);
        } else {
            v_t_2 = (*v_name).clone();
        }
        return Ok(v_t_2.clone());
    } else if (type_is(&v_tt, "string")) {
        return Ok((p_beautify_textTransform(&[], &[(*v_name).clone(), v_tt.clone()])?));
    } else {
        return Ok((p_beautify_beauty(&[], &[(*v_name).clone(), V::Undef])?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getSchemaId (packages/ui-schema/src/Utils/getSchema/getSchema.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/getSchema/getSchema.ts:3#getSchemaId
pub fn p_getSchema_getSchemaId(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_id: V = V::Undef;
    if ((strict_eq(v_schema, &V::Null)) || truthy(&is_undefined(v_schema))) {
        v_opt_2 = V::Undef;
    } else {
        v_opt_2 = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("$id")], "schema?.get")?);
    }
    v_t_5 = v_opt_2.clone();
    if !(truthy(&v_t_5)) {
        if ((strict_eq(v_schema, &V::Null)) || truthy(&is_undefined(v_schema))) {
            v_opt_4 = V::Undef;
        } else {
            v_opt_4 = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("id")], "schema?.get")?);
        }
        v_t_5 = v_opt_4.clone();
    }
    v_id = v_t_5.clone();
    return Ok((if (type_is(&v_id, "string")) { v_id.clone() } else { V::Undef }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isEqual (packages/ui-schema/src/Utils/isEqual/isEqual.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isEqual/isEqual.ts:6#isEqual
pub fn p_isEqual_isEqual(bound: &[V], args: &[V]) -> R {
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let v_b = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_3: V = V::Undef;
    v_t_3 = (adapters::port("immutable.isImmutable", &[(*v_b).clone()], "isImmutable")?);
    if !(truthy(&v_t_3)) {
        v_t_3 = (adapters::port("immutable.Record.isRecord", &[(*v_b).clone()], "Record.isRecord")?);
    }
    if (truthy(&v_t_3)) {
        return Ok((adapters::lib_method("immutable.equals", &[(*v_b).clone(), (*v_a).clone()], "b.equals")?));
    } else if (kind_is(v_b, "list")) {
        return Ok(V::Bool(strict_eq(v_a, v_b)));
    } else if (type_is(v_b, "object")) {
        return Ok(V::Bool(same_value(v_a, v_b)));
    } else {
        return Ok(V::Bool(strict_eq(v_a, v_b)));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isEqualObject (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isEqualObject/isEqualObject.ts:6#isEqualObject
pub fn p_isEqualObject_isEqualObject(bound: &[V], args: &[V]) -> R {
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let v_b = args.get(1).unwrap_or(&V::Undef);
    let mut v_prevKeys: V = V::Undef;
    let mut v_nextKeys: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_holds_2: V = V::Undef;
    let mut v_i_1: V = V::Undef;
    let mut v_keys_6: V = V::Undef;
    let mut v_i_7: V = V::Undef;
    let mut v_next: V = V::Undef;
    v_prevKeys = keys_of(v_a)?;
    v_nextKeys = keys_of(v_b)?;
    v_t_5 = V::Bool(!strict_eq(&length_of(&v_prevKeys), &length_of(&v_nextKeys)));
    if truthy(&not(&v_t_5)) {
        if (!(kind_is(&v_prevKeys, "list")) && !(kind_is(&property(&v_prevKeys, &crate::lit!("every"))?, "function"))) {
            return Err((adapters::port("js.new.TypeError", &[crate::lit!("prevKeys.every is not a function")], "prevKeys.every")?));
        } else {
            v_holds_2 = V::Bool(true);
            v_i_1 = n(1.0_f64);
            while truthy(&compare("le", &v_i_1, &count(&coalesce(&v_prevKeys, &arr(vec![])))?)?) {
                if !(truthy(&(method_call(&v_nextKeys, &crate::lit!("includes"), &[(at(&v_prevKeys, &v_i_1)?)], false, false, "nextKeys.includes")?))) {
                    v_holds_2 = V::Bool(false);
                } else {
                    v_i_1 = add(&v_i_1, &n(1.0_f64))?;
                    continue;
                }
                break;
            }
            v_t_5 = not(&v_holds_2);
        }
    }
    if (truthy(&v_t_5)) {
        return Ok(V::Bool(false));
    } else {
        v_keys_6 = keys_in(v_b)?;
        v_i_7 = n(1.0_f64);
        while truthy(&compare("le", &v_i_7, &count(&v_keys_6)?)?) {
            v_next = at(&v_keys_6, &v_i_7)?;
            if !(truthy(&(traced("isEqual_isEqual", &[member(v_a, &v_next)?, member(v_b, &v_next)?], p_isEqual_isEqual)?))) {
            } else {
                v_i_7 = add(&v_i_7, &n(1.0_f64))?;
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
    let v_maybeImmutable = args.get(0).unwrap_or(&V::Undef);
    let mut v_curr = arg(args, 1);
    let mut v_scope_1: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    if matches!(v_curr, V::Undef) {
        v_curr = V::Bool(true);
    }
    v_scope_1 = obj(vec![]);
    let _ = put(&v_scope_1, &crate::lit!("curr"), v_curr.clone()).map(|_| V::Null)?;
    if (!(type_is(v_maybeImmutable, "object")) || (strict_eq(v_maybeImmutable, &V::Null))) {
        if truthy(&{ let t = { let t = not(&V::Bool(type_is(v_maybeImmutable, "string"))); if truthy(&t) { not(&V::Bool(type_is(v_maybeImmutable, "boolean"))) } else { t } }; if truthy(&t) { not(&V::Bool(type_is(v_maybeImmutable, "number"))) } else { t } }) {
            if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                v_port_3 = adapters::port("js.console.warn", &[crate::lit!("is immutable, non convertible found"), (*v_maybeImmutable).clone()], "console.warn")?;
            }
            let _ = put(&v_scope_1, &crate::lit!("curr"), V::Bool(false)).map(|_| V::Null)?;
        }
    } else {
        if (truthy(&(adapters::port("immutable.List.isList", &[(*v_maybeImmutable).clone()], "List.isList")?))) {
            v_port_6 = adapters::lib_method("immutable.forEach", &[(adapters::port("immutable.Seq", &[(*v_maybeImmutable).clone()], "Seq")?), proc_value(p_isImmutableDeep_isImmutableDeep_lambda_11, vec![v_scope_1.clone()], "")], "")?;
        } else {
            if (truthy(&(adapters::port("immutable.Map.isMap", &[(*v_maybeImmutable).clone()], "Map.isMap")?))) {
                v_port_9 = adapters::lib_method("immutable.forEach", &[(adapters::port("immutable.Seq", &[(*v_maybeImmutable).clone()], "Seq")?), proc_value(p_isImmutableDeep_isImmutableDeep_lambda_12, vec![v_scope_1.clone()], "")], "")?;
            } else {
                if (truthy(&(adapters::port("immutable.Record.isRecord", &[(*v_maybeImmutable).clone()], "Record.isRecord")?))) {
                    v_port_12 = adapters::lib_method("immutable.forEach", &[(adapters::port("immutable.Seq", &[(*v_maybeImmutable).clone()], "Seq")?), proc_value(p_isImmutableDeep_isImmutableDeep_lambda_13, vec![v_scope_1.clone()], "")], "")?;
                } else {
                    if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                        v_port_14 = adapters::port("js.console.warn", &[crate::lit!("is immutable, not converted found"), (*v_maybeImmutable).clone()], "console.warn")?;
                    }
                    let _ = put(&v_scope_1, &crate::lit!("curr"), V::Bool(false)).map(|_| V::Null)?;
                }
            }
        }
    }
    return Ok(member_lit(&v_scope_1, "curr")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// keysToName (packages/ui-schema/src/Utils/keysToName/keysToName.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/keysToName/keysToName.ts:8#keysToName
pub fn p_keysToName_keysToName(bound: &[V], args: &[V]) -> R {
    let v_keys = args.get(0).unwrap_or(&V::Undef);
    let mut v_rootName = arg(args, 1);
    let mut v_t_2: V = V::Undef;
    let mut v_name: V = V::Undef;
    let mut v_k: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_encoded: V = V::Undef;
    if matches!(v_rootName, V::Undef) {
        v_rootName = crate::lit!("__root");
    }
    if (kind_is(v_keys, "list")) {
        v_t_2 = not(&V::Bool(truthy(&length_of(v_keys))));
    } else {
        v_t_2 = not(&V::Bool(truthy(&(adapters::port("immutable.size", &[(*v_keys).clone()], "")?))));
    }
    if (truthy(&v_t_2)) {
        return Ok(v_rootName.clone());
    } else {
        v_name = crate::lit!("");
        let mut ao_it_port_3 = adapters::for_of(&[(*v_keys).clone()], "keys")?;
        while let Some(ao_x) = ao_it_port_3.next_value()? {
            v_k = ao_x;
            if (type_is(&v_k, "string")) {
                v_t_6 = encode_uri_component(&v_k)?;
            } else {
                v_t_6 = (adapters::port("js.String", &[v_k.clone()], "String")?);
            }
            v_encoded = v_t_6.clone();
            if (truthy(&v_name)) {
                v_name = add(&v_name, &add(&add(&crate::lit!("["), &string_of(&v_encoded)?)?, &crate::lit!("]"))?)?;
            } else {
                v_name = add(&v_name, &v_encoded)?;
            }
            continue;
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
    let mut v_port_5: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_r_18: V = V::Undef;
    let mut v_aOneOf: V = V::Undef;
    let mut v_bOneOf: V = V::Undef;
    let mut v_opt_25: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_bSchemaTmp: V = V::Undef;
    if matches!(v_bSchema, V::Undef) {
        v_bSchema = (adapters::port("immutable.Map", &[], "Map")?);
    }
    if (truthy(&(adapters::lib_method("immutable.get", &[v_bSchema.clone(), crate::lit!("properties")], "bSchema.get")?))) {
        if (truthy(&(adapters::lib_method("immutable.get", &[v_aSchema.clone(), crate::lit!("properties")], "aSchema.get")?))) {
            v_aSchema = (adapters::lib_method("immutable.update", &[v_aSchema.clone(), crate::lit!("properties"), proc_value(p_mergeSchema_mergeSchema_lambda_14, vec![v_bSchema.clone()], "")], "aSchema.update")?);
        } else {
            v_port_5 = adapters::lib_method("immutable.get", &[v_bSchema.clone(), crate::lit!("properties")], "bSchema.get")?;
            v_aSchema = (adapters::lib_method("immutable.set", &[v_aSchema.clone(), crate::lit!("properties"), v_port_5.clone()], "aSchema.set")?);
        }
    }
    if (truthy(&(adapters::lib_method("immutable.get", &[v_bSchema.clone(), crate::lit!("required")], "bSchema.get")?))) {
        if (truthy(&(adapters::lib_method("immutable.get", &[v_aSchema.clone(), crate::lit!("required")], "aSchema.get")?))) {
            v_port_9 = adapters::lib_method("immutable.get", &[v_aSchema.clone(), crate::lit!("required")], "aSchema.get")?;
            v_port_10 = adapters::lib_method("immutable.get", &[v_bSchema.clone(), crate::lit!("required")], "bSchema.get")?;
            v_r_11 = p_mergeSchema_mergeListUnique(&[], &[v_port_9.clone(), v_port_10.clone()])?;
            v_aSchema = (adapters::lib_method("immutable.set", &[v_aSchema.clone(), crate::lit!("required"), v_r_11.clone()], "aSchema.set")?);
        } else {
            v_port_13 = adapters::lib_method("immutable.get", &[v_bSchema.clone(), crate::lit!("required")], "bSchema.get")?;
            v_aSchema = (adapters::lib_method("immutable.set", &[v_aSchema.clone(), crate::lit!("required"), v_port_13.clone()], "aSchema.set")?);
        }
    }
    if (truthy(&(adapters::lib_method("immutable.get", &[v_bSchema.clone(), crate::lit!("enum")], "bSchema.get")?))) {
        v_port_16 = adapters::lib_method("immutable.get", &[v_aSchema.clone(), crate::lit!("enum")], "aSchema.get")?;
        v_port_17 = adapters::lib_method("immutable.get", &[v_bSchema.clone(), crate::lit!("enum")], "bSchema.get")?;
        v_r_18 = p_mergeSchema_mergeListUnique(&[], &[v_port_16.clone(), v_port_17.clone()])?;
        v_aSchema = (adapters::lib_method("immutable.set", &[v_aSchema.clone(), crate::lit!("enum"), v_r_18.clone()], "aSchema.set")?);
    }
    if (truthy(&(adapters::lib_method("immutable.get", &[v_bSchema.clone(), crate::lit!("oneOf")], "bSchema.get")?))) {
        v_aOneOf = (adapters::lib_method("immutable.get", &[v_aSchema.clone(), crate::lit!("oneOf")], "aSchema.get")?);
        v_bOneOf = (adapters::lib_method("immutable.get", &[v_bSchema.clone(), crate::lit!("oneOf")], "bSchema.get")?);
        if (truthy(&(adapters::port("immutable.List.isList", &[v_aOneOf.clone()], "List.isList")?))) {
            if ((strict_eq(&v_aOneOf, &V::Null)) || matches!(v_aOneOf, V::Undef)) {
                v_opt_25 = V::Undef;
            } else {
                v_opt_25 = (adapters::lib_method("immutable.concat", &[v_aOneOf.clone(), v_bOneOf.clone()], "aOneOf?.concat")?);
            }
            v_t_26 = v_opt_25.clone();
        } else {
            v_t_26 = v_bOneOf.clone();
        }
        v_aSchema = (adapters::lib_method("immutable.set", &[v_aSchema.clone(), crate::lit!("oneOf"), v_t_26.clone()], "aSchema.set")?);
    }
    v_bSchemaTmp = v_bSchema.clone();
    v_bSchemaTmp = (adapters::lib_method("immutable.deleteAll", &[v_bSchemaTmp.clone(), arr(vec![crate::lit!("properties"), crate::lit!("required"), crate::lit!("enum"), crate::lit!("oneOf")])], "bSchemaTmp.deleteAll")?);
    v_aSchema = (adapters::lib_method("immutable.mergeDeep", &[v_aSchema.clone(), v_bSchemaTmp.clone()], "aSchema.mergeDeep")?);
    return Ok(v_aSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// moveItem (packages/ui-schema/src/Utils/moveItem/moveItem.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/moveItem/moveItem.ts:6#moveItem
pub fn p_moveItem_moveItem(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_oldI = args.get(1).unwrap_or(&V::Undef);
    let v_newI = args.get(2).unwrap_or(&V::Undef);
    let mut v_t_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_srcItem: V = V::Undef;
    v_t_2 = { let t = not(&V::Bool(truthy(v_value))); if truthy(&t) { t } else { (match (v_newI,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) < 0.0_f64)), _ => compare("lt", v_newI, &n(0.0_f64))? }) } };
    if truthy(&not(&v_t_2)) {
        v_port_1 = adapters::port("immutable.size", &[(*v_value).clone()], "")?;
        v_t_2 = (match (&v_port_1, v_newI,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) <= (*scalar_1))), _ => compare("le", &v_port_1, v_newI)? });
    }
    v_t_4 = (if (truthy(&v_t_2)) { v_t_2.clone() } else { (match (v_oldI,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) < 0.0_f64)), _ => compare("lt", v_oldI, &n(0.0_f64))? }) });
    if !(truthy(&v_t_4)) {
        v_port_3 = adapters::port("immutable.size", &[(*v_value).clone()], "")?;
        v_t_4 = (match (&v_port_3, v_oldI,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) <= (*scalar_1))), _ => compare("le", &v_port_3, v_oldI)? });
    }
    if (truthy(&v_t_4)) {
        return Ok((*v_value).clone());
    } else {
        if (truthy(&(adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?))) {
            v_srcItem = (adapters::lib_method("immutable.get", &[(*v_value).clone(), (*v_oldI).clone()], "value.get")?);
            return Ok((adapters::lib_method("immutable.splice", &[(adapters::lib_method("immutable.splice", &[(*v_value).clone(), (*v_oldI).clone(), n(1.0_f64)], "value.splice")?), (*v_newI).clone(), n(0.0_f64), v_srcItem.clone()], "")?));
        } else {
            return Ok((*v_value).clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// sortScalarList (packages/ui-schema/src/Utils/sortScalarList/sortScalarList.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/sortScalarList/sortScalarList.ts:3#sortScalarList
pub fn p_sortScalarList_sortScalarList(bound: &[V], args: &[V]) -> R {
    let v_list = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::lib_method("immutable.sort", &[(*v_list).clone(), proc_value(p_sortScalarList_sortScalarList_lambda_15, vec![], "")], "list.sort")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorOutput.addError (packages/ui-schema/src/ValidatorOutput/ValidatorOutput.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/ValidatorOutput/ValidatorOutput.ts:62#ValidatorOutput.addError
pub fn p_ValidatorOutput_ValidatorOutput_addError(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let v_error_ = args.get(1).unwrap_or(&V::Undef);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&member(v_this, &crate::lit!("errors"))?, &crate::lit!("push"), &[(if (type_is(v_error_, "string")) { obj_lit(vec![("error", (*v_error_).clone())]) } else { (*v_error_).clone() })], false, false, "this.errors.push")?;
    let _ = put(v_this, &crate::lit!("errCount"), increment(&to_numeric(&member(v_this, &crate::lit!("errCount"))?)?)?).map(|_| V::Null)?;
    return Ok((*v_this).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorOutput (a new one)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/ValidatorOutput/ValidatorOutput.ts:57#ValidatorOutput (a new one)
pub fn p_ValidatorOutput_ValidatorOutput_init(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let _ = put(v_this, &crate::lit!("errCount"), n(0.0_f64)).map(|_| V::Null)?;
    let _ = put(v_this, &crate::lit!("errors"), arr(vec![])).map(|_| V::Null)?;
    let _ = put(v_this, &crate::lit!("annotations"), arr(vec![])).map(|_| V::Null)?;
    return Ok((*v_this).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:83#walkBranch
pub fn p_walkBranch_walkBranch(bound: &[V], args: &[V]) -> R {
    let v_branch = args.get(0).unwrap_or(&V::Undef);
    let v_context = args.get(1).unwrap_or(&V::Undef);
    let v_arg_2 = args.get(2).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_onSchema: V = V::Undef;
    let mut v_onRef: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_collectionBranch: V = V::Undef;
    let mut v_was_7: V = V::Undef;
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
    let mut v_was_24: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_done_31: V = V::Undef;
    let mut v_part_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_part_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_r_37: V = V::Undef;
    let mut v_called_38: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_canonicalRef: V = V::Undef;
    let mut v_called_42: V = V::Undef;
    let mut v_was_45: V = V::Undef;
    let mut v_port_51: V = V::Undef;
    let mut v_done_52: V = V::Undef;
    let mut v_part_53: V = V::Undef;
    let mut v_port_54: V = V::Undef;
    let mut v_part_55: V = V::Undef;
    let mut v_port_56: V = V::Undef;
    let mut v_port_57: V = V::Undef;
    let mut v_r_58: V = V::Undef;
    let mut v_called_59: V = V::Undef;
    let mut v_was_62: V = V::Undef;
    let mut v_port_68: V = V::Undef;
    let mut v_done_69: V = V::Undef;
    let mut v_part_70: V = V::Undef;
    let mut v_port_71: V = V::Undef;
    let mut v_part_72: V = V::Undef;
    let mut v_port_73: V = V::Undef;
    let mut v_port_74: V = V::Undef;
    let mut v_r_75: V = V::Undef;
    let mut v_called_76: V = V::Undef;
    let mut v_was_81: V = V::Undef;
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
    let mut v_port_99: V = V::Undef;
    let mut v_r_100: V = V::Undef;
    let mut v_called_101: V = V::Undef;
    let mut v_was_104: V = V::Undef;
    let mut v_port_111: V = V::Undef;
    let mut v_done_112: V = V::Undef;
    let mut v_part_113: V = V::Undef;
    let mut v_port_114: V = V::Undef;
    let mut v_part_115: V = V::Undef;
    let mut v_port_116: V = V::Undef;
    let mut v_port_117: V = V::Undef;
    let mut v_r_118: V = V::Undef;
    let mut v_called_119: V = V::Undef;
    let mut v_port_120: V = V::Undef;
    let mut v_port_121: V = V::Undef;
    v_check_1 = destructure(v_arg_2, &crate::lit!("onSchema"), &V::Null)?;
    v_onSchema = (member(v_arg_2, &crate::lit!("onSchema"))?);
    v_onRef = (member(v_arg_2, &crate::lit!("onRef"))?);
    v_schema = (method_call(v_branch, &crate::lit!("value"), &[], false, false, "branch.value")?);
    if (truthy(&(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("$defs")], "schema.get")?))) {
        v_collectionBranch = (p_walkBranch_addBranch(&[], &[(*v_branch).clone(), crate::lit!("$defs"), arr(vec![])])?);
        v_was_7 = member_lit(&v_collectionBranch, "children")?;
        if !(truthy(&v_was_7)) {
            v_was_7 = (adapters::port("js.new.Map", &[], "")?);
            let _ = put(&v_collectionBranch, &crate::lit!("children"), v_was_7.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_10 = adapters::for_of(&[(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("$defs")], "schema.get")?)], "schema.get")?;
        while let Some(ao_x) = ao_it_port_10.next_value()? {
            v_port_13 = adapters::loop_port("iterator", &[(ao_x)], "")?;
            v_done_14 = V::Bool(false);
            v_part_15 = V::Undef;
            if truthy(&not(&v_done_14)) {
                v_port_16 = adapters::loop_port("next", &[v_port_13.clone()], "")?;
                if truthy(&member_lit(&v_port_16, "done")?) {
                    v_done_14 = V::Bool(true);
                } else {
                    v_part_15 = member_lit(&v_port_16, "value")?;
                }
            }
            v_nestedKey = v_part_15.clone();
            v_part_17 = V::Undef;
            if truthy(&not(&v_done_14)) {
                v_port_18 = adapters::loop_port("next", &[v_port_13.clone()], "")?;
                if truthy(&member_lit(&v_port_18, "done")?) {
                    v_done_14 = V::Bool(true);
                } else {
                    v_part_17 = member_lit(&v_port_18, "value")?;
                }
            }
            v_nestedSchema = v_part_17.clone();
            if truthy(&not(&v_done_14)) {
                v_port_19 = adapters::port("js.iteratorClose", &[v_port_13.clone()], "")?;
            }
            v_r_20 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(v_branch, &crate::lit!("canonical"))?, v_nestedKey.clone(), arr(vec![]), v_nestedSchema.clone(), (*v_context).clone()])?;
            if (kind_is(&v_r_20, "error")) {
            } else {
                v_childBranch = v_r_20.clone();
                v_called_21 = call_text(&v_onSchema, &[v_childBranch.clone()], "onSchema")?;
                continue;
            }
            return Ok(v_r_20.clone());
            break;
        }
    }
    if (truthy(&(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("definitions")], "schema.get")?))) {
        v_collectionBranch = (p_walkBranch_addBranch(&[], &[(*v_branch).clone(), crate::lit!("definitions"), arr(vec![])])?);
        v_was_24 = member_lit(&v_collectionBranch, "children")?;
        if !(truthy(&v_was_24)) {
            v_was_24 = (adapters::port("js.new.Map", &[], "")?);
            let _ = put(&v_collectionBranch, &crate::lit!("children"), v_was_24.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_27 = adapters::for_of(&[(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("definitions")], "schema.get")?)], "schema.get")?;
        while let Some(ao_x) = ao_it_port_27.next_value()? {
            v_port_30 = adapters::loop_port("iterator", &[(ao_x)], "")?;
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
            v_nestedKey = v_part_32.clone();
            v_part_34 = V::Undef;
            if truthy(&not(&v_done_31)) {
                v_port_35 = adapters::loop_port("next", &[v_port_30.clone()], "")?;
                if truthy(&member_lit(&v_port_35, "done")?) {
                    v_done_31 = V::Bool(true);
                } else {
                    v_part_34 = member_lit(&v_port_35, "value")?;
                }
            }
            v_nestedSchema = v_part_34.clone();
            if truthy(&not(&v_done_31)) {
                v_port_36 = adapters::port("js.iteratorClose", &[v_port_30.clone()], "")?;
            }
            v_r_37 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(v_branch, &crate::lit!("canonical"))?, v_nestedKey.clone(), arr(vec![]), v_nestedSchema.clone(), (*v_context).clone()])?;
            if (kind_is(&v_r_37, "error")) {
            } else {
                v_childBranch = v_r_37.clone();
                v_called_38 = call_text(&v_onSchema, &[v_childBranch.clone()], "onSchema")?;
                continue;
            }
            return Ok(v_r_37.clone());
            break;
        }
    }
    if (truthy(&(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("$ref")], "schema.get")?))) {
        v_port_40 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("$ref")], "schema.get")?;
        v_canonicalRef = (traced("Canonical_resolveCanonicalId", &[obj_lit(vec![("id", v_port_40.clone()), ("parent", member(v_branch, &crate::lit!("canonical"))?), ("retrievalUri", (if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) { V::Undef } else { member(v_context, &crate::lit!("retrievalUri"))? }))])], p_Canonical_resolveCanonicalId)?);
        v_called_42 = call_text(&v_onRef, &[v_canonicalRef.clone()], "onRef")?;
        let _ = put(v_branch, &crate::lit!("value"), proc_value(p_walkBranch_walkBranch_lambda_16, vec![v_schema.clone(), v_canonicalRef.clone()], "")).map(|_| V::Null)?;
    }
    if (truthy(&(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("properties")], "schema.get")?))) {
        v_collectionBranch = (p_walkBranch_addBranch(&[], &[(*v_branch).clone(), crate::lit!("properties"), arr(vec![])])?);
        v_was_45 = member_lit(&v_collectionBranch, "children")?;
        if !(truthy(&v_was_45)) {
            v_was_45 = (adapters::port("js.new.Map", &[], "")?);
            let _ = put(&v_collectionBranch, &crate::lit!("children"), v_was_45.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_48 = adapters::for_of(&[(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("properties")], "schema.get")?)], "schema.get")?;
        while let Some(ao_x) = ao_it_port_48.next_value()? {
            v_port_51 = adapters::loop_port("iterator", &[(ao_x)], "")?;
            v_done_52 = V::Bool(false);
            v_part_53 = V::Undef;
            if truthy(&not(&v_done_52)) {
                v_port_54 = adapters::loop_port("next", &[v_port_51.clone()], "")?;
                if truthy(&member_lit(&v_port_54, "done")?) {
                    v_done_52 = V::Bool(true);
                } else {
                    v_part_53 = member_lit(&v_port_54, "value")?;
                }
            }
            v_nestedKey = v_part_53.clone();
            v_part_55 = V::Undef;
            if truthy(&not(&v_done_52)) {
                v_port_56 = adapters::loop_port("next", &[v_port_51.clone()], "")?;
                if truthy(&member_lit(&v_port_56, "done")?) {
                    v_done_52 = V::Bool(true);
                } else {
                    v_part_55 = member_lit(&v_port_56, "value")?;
                }
            }
            v_nestedSchema = v_part_55.clone();
            if truthy(&not(&v_done_52)) {
                v_port_57 = adapters::port("js.iteratorClose", &[v_port_51.clone()], "")?;
            }
            v_r_58 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(v_branch, &crate::lit!("canonical"))?, v_nestedKey.clone(), arr(vec![obj_lit(vec![("type", crate::lit!("property")), ("key", v_nestedKey.clone())])]), v_nestedSchema.clone(), (*v_context).clone()])?;
            if (kind_is(&v_r_58, "error")) {
            } else {
                v_childBranch = v_r_58.clone();
                v_called_59 = call_text(&v_onSchema, &[v_childBranch.clone()], "onSchema")?;
                continue;
            }
            return Ok(v_r_58.clone());
            break;
        }
    }
    if (truthy(&(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("patternProperties")], "schema.get")?))) {
        v_collectionBranch = (p_walkBranch_addBranch(&[], &[(*v_branch).clone(), crate::lit!("patternProperties"), arr(vec![])])?);
        v_was_62 = member_lit(&v_collectionBranch, "children")?;
        if !(truthy(&v_was_62)) {
            v_was_62 = (adapters::port("js.new.Map", &[], "")?);
            let _ = put(&v_collectionBranch, &crate::lit!("children"), v_was_62.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_65 = adapters::for_of(&[(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("patternProperties")], "schema.get")?)], "schema.get")?;
        while let Some(ao_x) = ao_it_port_65.next_value()? {
            v_port_68 = adapters::loop_port("iterator", &[(ao_x)], "")?;
            v_done_69 = V::Bool(false);
            v_part_70 = V::Undef;
            if truthy(&not(&v_done_69)) {
                v_port_71 = adapters::loop_port("next", &[v_port_68.clone()], "")?;
                if truthy(&member_lit(&v_port_71, "done")?) {
                    v_done_69 = V::Bool(true);
                } else {
                    v_part_70 = member_lit(&v_port_71, "value")?;
                }
            }
            v_nestedKey = v_part_70.clone();
            v_part_72 = V::Undef;
            if truthy(&not(&v_done_69)) {
                v_port_73 = adapters::loop_port("next", &[v_port_68.clone()], "")?;
                if truthy(&member_lit(&v_port_73, "done")?) {
                    v_done_69 = V::Bool(true);
                } else {
                    v_part_72 = member_lit(&v_port_73, "value")?;
                }
            }
            v_nestedSchema = v_part_72.clone();
            if truthy(&not(&v_done_69)) {
                v_port_74 = adapters::port("js.iteratorClose", &[v_port_68.clone()], "")?;
            }
            v_r_75 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(v_branch, &crate::lit!("canonical"))?, v_nestedKey.clone(), arr(vec![obj_lit(vec![("type", crate::lit!("patternProperty")), ("key", v_nestedKey.clone())])]), v_nestedSchema.clone(), (*v_context).clone()])?;
            if (kind_is(&v_r_75, "error")) {
            } else {
                v_childBranch = v_r_75.clone();
                v_called_76 = call_text(&v_onSchema, &[v_childBranch.clone()], "onSchema")?;
                continue;
            }
            return Ok(v_r_75.clone());
            break;
        }
    }
    if (truthy(&(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?))) {
        if (truthy(&(adapters::port("immutable.List.isList", &[(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?)], "List.isList")?))) {
            v_collectionBranch = (p_walkBranch_addBranch(&[], &[(*v_branch).clone(), crate::lit!("items"), arr(vec![])])?);
            v_was_81 = member_lit(&v_collectionBranch, "children")?;
            if !(truthy(&v_was_81)) {
                v_was_81 = (adapters::port("js.new.Map", &[], "")?);
                let _ = put(&v_collectionBranch, &crate::lit!("children"), v_was_81.clone()).map(|_| V::Null)?;
            }
            let mut ao_it_port_85 = adapters::for_of(&[(or_not_iterable(adapters::lib_method("immutable.entries", &[(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?)], ""))?)], "")?;
            while let Some(ao_x) = ao_it_port_85.next_value()? {
                v_port_88 = adapters::loop_port("iterator", &[(ao_x)], "")?;
                v_done_89 = V::Bool(false);
                v_part_90 = V::Undef;
                if truthy(&not(&v_done_89)) {
                    v_port_91 = adapters::loop_port("next", &[v_port_88.clone()], "")?;
                    if truthy(&member_lit(&v_port_91, "done")?) {
                        v_done_89 = V::Bool(true);
                    } else {
                        v_part_90 = member_lit(&v_port_91, "value")?;
                    }
                }
                v_nestedKey = v_part_90.clone();
                v_part_92 = V::Undef;
                if truthy(&not(&v_done_89)) {
                    v_port_93 = adapters::loop_port("next", &[v_port_88.clone()], "")?;
                    if truthy(&member_lit(&v_port_93, "done")?) {
                        v_done_89 = V::Bool(true);
                    } else {
                        v_part_92 = member_lit(&v_port_93, "value")?;
                    }
                }
                v_nestedSchema = v_part_92.clone();
                if truthy(&not(&v_done_89)) {
                    v_port_94 = adapters::port("js.iteratorClose", &[v_port_88.clone()], "")?;
                }
                v_r_95 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(v_branch, &crate::lit!("canonical"))?, v_nestedKey.clone(), arr(vec![obj_lit(vec![("type", crate::lit!("prefixItem")), ("key", v_nestedKey.clone())])]), v_nestedSchema.clone(), (*v_context).clone()])?;
                if (kind_is(&v_r_95, "error")) {
                } else {
                    v_childBranch = v_r_95.clone();
                    v_called_96 = call_text(&v_onSchema, &[v_childBranch.clone()], "onSchema")?;
                    continue;
                }
                return Ok(v_r_95.clone());
                break;
            }
        } else {
            v_was_97 = member(v_branch, &crate::lit!("children"))?;
            if !(truthy(&v_was_97)) {
                v_was_97 = (adapters::port("js.new.Map", &[], "")?);
                let _ = put(v_branch, &crate::lit!("children"), v_was_97.clone()).map(|_| V::Null)?;
            }
            v_port_99 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?;
            v_r_100 = p_walkBranch_addSchemaBranch(&[], &[(*v_branch).clone(), member(v_branch, &crate::lit!("canonical"))?, crate::lit!("items"), arr(vec![obj_lit(vec![("type", crate::lit!("item"))])]), v_port_99.clone(), (*v_context).clone()])?;
            if (kind_is(&v_r_100, "error")) {
                return Ok(v_r_100.clone());
            } else {
                v_childBranch = v_r_100.clone();
                v_called_101 = call_text(&v_onSchema, &[v_childBranch.clone()], "onSchema")?;
            }
        }
    }
    if (truthy(&(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("prefixItems")], "schema.get")?))) {
        v_collectionBranch = (p_walkBranch_addBranch(&[], &[(*v_branch).clone(), crate::lit!("prefixItems"), arr(vec![])])?);
        v_was_104 = member_lit(&v_collectionBranch, "children")?;
        if !(truthy(&v_was_104)) {
            v_was_104 = (adapters::port("js.new.Map", &[], "")?);
            let _ = put(&v_collectionBranch, &crate::lit!("children"), v_was_104.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_108 = adapters::for_of(&[(or_not_iterable(adapters::lib_method("immutable.entries", &[(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("prefixItems")], "schema.get")?)], ""))?)], "")?;
        while let Some(ao_x) = ao_it_port_108.next_value()? {
            v_port_111 = adapters::loop_port("iterator", &[(ao_x)], "")?;
            v_done_112 = V::Bool(false);
            v_part_113 = V::Undef;
            if truthy(&not(&v_done_112)) {
                v_port_114 = adapters::loop_port("next", &[v_port_111.clone()], "")?;
                if truthy(&member_lit(&v_port_114, "done")?) {
                    v_done_112 = V::Bool(true);
                } else {
                    v_part_113 = member_lit(&v_port_114, "value")?;
                }
            }
            v_nestedKey = v_part_113.clone();
            v_part_115 = V::Undef;
            if truthy(&not(&v_done_112)) {
                v_port_116 = adapters::loop_port("next", &[v_port_111.clone()], "")?;
                if truthy(&member_lit(&v_port_116, "done")?) {
                    v_done_112 = V::Bool(true);
                } else {
                    v_part_115 = member_lit(&v_port_116, "value")?;
                }
            }
            v_nestedSchema = v_part_115.clone();
            if truthy(&not(&v_done_112)) {
                v_port_117 = adapters::port("js.iteratorClose", &[v_port_111.clone()], "")?;
            }
            v_r_118 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(v_branch, &crate::lit!("canonical"))?, v_nestedKey.clone(), arr(vec![obj_lit(vec![("type", crate::lit!("prefixItem")), ("key", v_nestedKey.clone())])]), v_nestedSchema.clone(), (*v_context).clone()])?;
            if (kind_is(&v_r_118, "error")) {
            } else {
                v_childBranch = v_r_118.clone();
                v_called_119 = call_text(&v_onSchema, &[v_childBranch.clone()], "onSchema")?;
                continue;
            }
            return Ok(v_r_118.clone());
            break;
        }
    }
    v_port_120 = adapters::lib_method("immutable.forEach", &[(arr(vec![crate::lit!("oneOf"), crate::lit!("anyOf"), crate::lit!("allOf")])), proc_value(p_walkBranch_walkBranch_lambda_17, vec![v_schema.clone(), (*v_branch).clone(), (*v_context).clone(), v_onSchema.clone()], "")], "compositionKeywords.forEach")?;
    v_port_121 = adapters::lib_method("immutable.forEach", &[(arr(vec![crate::lit!("if"), crate::lit!("then"), crate::lit!("else"), crate::lit!("not"), crate::lit!("propertyNames"), crate::lit!("additionalProperties"), crate::lit!("additionalItems")])), proc_value(p_walkBranch_walkBranch_lambda_18, vec![v_schema.clone(), (*v_branch).clone(), (*v_context).clone(), v_onSchema.clone()], "")], "nestedSchemaKeyword.forEach")?;
    return Ok((*v_branch).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isEqualObjectContents (packages/ui-schema/src/Utils/isEqualObjectContents/isEqualObjectContents.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isEqualObjectContents/isEqualObjectContents.ts:4#isEqualObjectContents
pub fn p_isEqualObjectContents_isEqualObjectContents(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call({ static SITE: u8 = 0; &SITE as *const u8 as usize }, bound, args, usize::MAX, "", p_isEqualObjectContents_isEqualObjectContents_run)
}
fn p_isEqualObjectContents_isEqualObjectContents_run(bound: &[V], args: &[V]) -> R {
    let v_lastObject = args.get(0).unwrap_or(&V::Undef);
    let v_currentObject = args.get(1).unwrap_or(&V::Undef);
    let mut v_isEqual = arg(args, 2);
    let mut v_keys_1: V = V::Undef;
    let mut v_i_2: V = V::Undef;
    let mut v_key: V = V::Undef;
    let mut v_keys_4: V = V::Undef;
    let mut v_i_5: V = V::Undef;
    if matches!(v_isEqual, V::Undef) {
        v_isEqual = proc_value(p_isEqualObjectContents_isEqualObjectContents_lambda_19, vec![], "");
    }
    v_keys_1 = keys_in(v_currentObject)?;
    v_i_2 = n(1.0_f64);
    while truthy(&compare("le", &v_i_2, &count(&v_keys_1)?)?) {
        v_key = at(&v_keys_1, &v_i_2)?;
        if !(truthy(&(call_text(&v_isEqual, &[member(v_currentObject, &v_key)?, member(v_lastObject, &v_key)?], "isEqual")?))) {
        } else {
            v_i_2 = add(&v_i_2, &n(1.0_f64))?;
            continue;
        }
        return Ok(V::Bool(false));
    }
    v_keys_4 = keys_in(v_lastObject)?;
    v_i_5 = n(1.0_f64);
    while truthy(&compare("le", &v_i_5, &count(&v_keys_4)?)?) {
        v_key = at(&v_keys_4, &v_i_5)?;
        if truthy(&not(&has_own(v_currentObject, &v_key)?)) {
        } else {
            v_i_5 = add(&v_i_5, &n(1.0_f64))?;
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
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_options = args.get(1).unwrap_or(&V::Undef);
    let mut v_scope_1: V = V::Undef;
    let mut v_itemsTmp: V = V::Undef;
    let mut v_prefixItemsTmp: V = V::Undef;
    let mut v_additionalItemsTmp: V = V::Undef;
    let mut v_propertiesTmp: V = V::Undef;
    let mut v_patternPropertiesTmp: V = V::Undef;
    let mut v_additionalPropertiesTmp: V = V::Undef;
    let mut v_propertyNamesTmp: V = V::Undef;
    let mut v_field_17: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_itemsTmp = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("items")], "schema.get")?);
    v_prefixItemsTmp = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("prefixItems")], "schema.get")?);
    v_additionalItemsTmp = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("additionalItems")], "schema.get")?);
    v_propertiesTmp = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("properties")], "schema.get")?);
    v_patternPropertiesTmp = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("patternProperties")], "schema.get")?);
    v_additionalPropertiesTmp = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("additionalProperties")], "schema.get")?);
    v_propertyNamesTmp = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("propertyNames")], "schema.get")?);
    let _ = put(&v_scope_1, &crate::lit!("prefixItems"), V::Undef).map(|_| V::Null)?;
    let _ = put(&v_scope_1, &crate::lit!("items"), V::Undef).map(|_| V::Null)?;
    let _ = put(&v_scope_1, &crate::lit!("additionalItems"), V::Bool(true)).map(|_| V::Null)?;
    if truthy(&not(&is_undefined(&v_prefixItemsTmp))) {
        let _ = put(&v_scope_1, &crate::lit!("prefixItems"), v_prefixItemsTmp.clone()).map(|_| V::Null)?;
        if (strict_eq(&v_itemsTmp, &V::Bool(false))) {
            let _ = put(&v_scope_1, &crate::lit!("additionalItems"), V::Bool(false)).map(|_| V::Null)?;
        } else {
            if (truthy(&(adapters::port("immutable.Map.isMap", &[v_itemsTmp.clone()], "Map.isMap")?))) {
                let _ = put(&v_scope_1, &crate::lit!("items"), v_itemsTmp.clone()).map(|_| V::Null)?;
            }
        }
    } else {
        if (truthy(&(adapters::port("immutable.List.isList", &[v_itemsTmp.clone()], "List.isList")?))) {
            let _ = put(&v_scope_1, &crate::lit!("prefixItems"), v_itemsTmp.clone()).map(|_| V::Null)?;
            if (strict_eq(&v_additionalItemsTmp, &V::Bool(false))) {
                let _ = put(&v_scope_1, &crate::lit!("additionalItems"), V::Bool(false)).map(|_| V::Null)?;
            } else {
                if (truthy(&(adapters::port("immutable.Map.isMap", &[v_additionalItemsTmp.clone()], "Map.isMap")?))) {
                    let _ = put(&v_scope_1, &crate::lit!("items"), v_additionalItemsTmp.clone()).map(|_| V::Null)?;
                }
            }
        } else if (strict_eq(&v_itemsTmp, &V::Bool(false))) {
            let _ = put(&v_scope_1, &crate::lit!("additionalItems"), V::Bool(false)).map(|_| V::Null)?;
        } else {
            if (truthy(&(adapters::port("immutable.Map.isMap", &[v_itemsTmp.clone()], "Map.isMap")?))) {
                let _ = put(&v_scope_1, &crate::lit!("items"), v_itemsTmp.clone()).map(|_| V::Null)?;
            }
        }
    }
    let _ = put(&v_scope_1, &crate::lit!("properties"), V::Undef).map(|_| V::Null)?;
    let _ = put(&v_scope_1, &crate::lit!("patternProperties"), V::Undef).map(|_| V::Null)?;
    let _ = put(&v_scope_1, &crate::lit!("propertyNames"), V::Undef).map(|_| V::Null)?;
    let _ = put(&v_scope_1, &crate::lit!("additionalProperties"), V::Bool(true)).map(|_| V::Null)?;
    let _ = put(&v_scope_1, &crate::lit!("additionalPropertiesSchema"), V::Undef).map(|_| V::Null)?;
    if (truthy(&(adapters::port("immutable.Map.isMap", &[v_propertiesTmp.clone()], "Map.isMap")?))) {
        let _ = put(&v_scope_1, &crate::lit!("properties"), v_propertiesTmp.clone()).map(|_| V::Null)?;
    }
    if (strict_eq(&v_additionalPropertiesTmp, &V::Bool(false))) {
        let _ = put(&v_scope_1, &crate::lit!("additionalProperties"), V::Bool(false)).map(|_| V::Null)?;
    } else {
        if (truthy(&(adapters::port("immutable.Map.isMap", &[v_additionalPropertiesTmp.clone()], "Map.isMap")?))) {
            let _ = put(&v_scope_1, &crate::lit!("additionalPropertiesSchema"), v_additionalPropertiesTmp.clone()).map(|_| V::Null)?;
        }
    }
    if (truthy(&(adapters::port("immutable.Map.isMap", &[v_patternPropertiesTmp.clone()], "Map.isMap")?))) {
        let _ = put(&v_scope_1, &crate::lit!("patternProperties"), v_patternPropertiesTmp.clone()).map(|_| V::Null)?;
    }
    if (truthy(&(adapters::port("immutable.Map.isMap", &[v_propertyNamesTmp.clone()], "Map.isMap")?))) {
        let _ = put(&v_scope_1, &crate::lit!("propertyNames"), v_propertyNamesTmp.clone()).map(|_| V::Null)?;
    }
    v_field_17 = proc_value(p_getFields_getFields_lambda_21, vec![(*v_options).clone(), (*v_schema).clone(), v_scope_1.clone()], "getStaticChildren");
    return Ok(obj_lit(vec![("items", member_lit(&v_scope_1, "items")?), ("prefixItems", member_lit(&v_scope_1, "prefixItems")?), ("additionalItems", member_lit(&v_scope_1, "additionalItems")?), ("properties", member_lit(&v_scope_1, "properties")?), ("patternProperties", member_lit(&v_scope_1, "patternProperties")?), ("additionalProperties", member_lit(&v_scope_1, "additionalProperties")?), ("additionalPropertiesSchema", member_lit(&v_scope_1, "additionalPropertiesSchema")?), ("propertyNames", member_lit(&v_scope_1, "propertyNames")?), ("getStaticSchema", proc_value(p_getFields_getFields_lambda_20, vec![(*v_schema).clone(), (*v_options).clone(), v_scope_1.clone()], "getStaticSchema")), ("getStaticChildren", v_field_17.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resolveSchema (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:252#resolveSchema
pub fn p_getFields_resolveSchema(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_options = args.get(1).unwrap_or(&V::Undef);
    let mut v_scope_1: V = V::Undef;
    let mut v_allOfSchemas: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_opt_10: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_refSchema: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_resolvedRefSchema: V = V::Undef;
    let mut v_r_14: V = V::Undef;
    v_scope_1 = obj(vec![]);
    let _ = put(&v_scope_1, &crate::lit!("schema"), (*v_schema).clone()).map(|_| V::Null)?;
    if (truthy(&(adapters::lib_method("immutable.has", &[member_lit(&v_scope_1, "schema")?, crate::lit!("allOf")], "schema.has")?))) {
        v_allOfSchemas = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "schema")?, crate::lit!("allOf")], "schema.get")?);
        v_port_4 = adapters::lib_method("immutable.delete", &[member_lit(&v_scope_1, "schema")?, crate::lit!("allOf")], "schema.delete")?;
        let _ = put(&v_scope_1, &crate::lit!("schema"), v_port_4.clone()).map(|_| V::Null)?;
        if (truthy(&(adapters::port("immutable.List.isList", &[v_allOfSchemas.clone()], "List.isList")?))) {
            v_port_6 = adapters::lib_method("immutable.forEach", &[v_allOfSchemas.clone(), proc_value(p_getFields_resolveSchema_lambda_22, vec![(*v_options).clone(), v_scope_1.clone()], "")], "allOfSchemas.forEach")?;
        }
    }
    if (truthy(&(adapters::lib_method("immutable.has", &[member_lit(&v_scope_1, "schema")?, crate::lit!("$ref")], "schema.has")?))) {
        if ((strict_eq(v_options, &V::Null)) || truthy(&is_undefined(v_options))) {
            v_opt_10 = V::Undef;
        } else if ((strict_eq(&member(v_options, &crate::lit!("resource"))?, &V::Null)) || matches!(member(v_options, &crate::lit!("resource"))?, V::Undef)) {
            v_opt_10 = V::Undef;
        } else {
            v_port_9 = adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "schema")?, crate::lit!("$ref")], "schema.get")?;
            v_opt_10 = (method_call(&member(v_options, &crate::lit!("resource"))?, &crate::lit!("findRef"), &[v_port_9.clone()], true, false, "options?.resource?.findRef")?);
        }
        v_refSchema = v_opt_10.clone();
        v_port_11 = adapters::lib_method("immutable.delete", &[member_lit(&v_scope_1, "schema")?, crate::lit!("$ref")], "schema.delete")?;
        let _ = put(&v_scope_1, &crate::lit!("schema"), v_port_11.clone()).map(|_| V::Null)?;
        if (truthy(&v_refSchema)) {
            v_r_13 = traced("getFields_resolveSchema", &[(method_call(&v_refSchema, &crate::lit!("value"), &[], false, false, "refSchema.value")?), (*v_options).clone()], p_getFields_resolveSchema)?;
            if (kind_is(&v_r_13, "error")) {
                return Ok(v_r_13.clone());
            } else {
                v_resolvedRefSchema = v_r_13.clone();
                v_r_14 = traced("getFields_combineSchema", &[member_lit(&v_scope_1, "schema")?, v_resolvedRefSchema.clone(), V::Undef, V::Bool(true)], p_getFields_combineSchema)?;
                let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_14.clone()).map(|_| V::Null)?;
            }
        }
    }
    return Ok(member_lit(&v_scope_1, "schema")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// combineSchema (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:308#combineSchema
pub fn p_getFields_combineSchema(bound: &[V], args: &[V]) -> R {
    let v_baseSchema = args.get(0).unwrap_or(&V::Undef);
    let v_subSchema = args.get(1).unwrap_or(&V::Undef);
    let mut v_hoistKeywords = arg(args, 2);
    let mut v_fallback = arg(args, 3);
    let mut v_scope_2: V = V::Undef;
    let mut v_allOfPart: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    if matches!(v_hoistKeywords, V::Undef) {
        v_hoistKeywords = (p_getFields_defaultHoistKeywords_value(&[], &[])?);
    }
    if matches!(v_fallback, V::Undef) {
        v_fallback = V::Bool(false);
    }
    v_scope_2 = obj(vec![]);
    let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), (*v_baseSchema).clone()).map(|_| V::Null)?;
    v_allOfPart = (adapters::lib_method("immutable.asMutable", &[(adapters::port("immutable.OrderedMap", &[], "OrderedMap")?)], "")?);
    v_port_5 = adapters::lib_method("immutable.forEach", &[(*v_subSchema).clone(), proc_value(p_getFields_combineSchema_lambda_23, vec![v_allOfPart.clone(), v_hoistKeywords.clone(), v_fallback.clone(), v_scope_2.clone()], "")], "subSchema.forEach")?;
    if (truthy(&(adapters::port("immutable.size", &[v_allOfPart.clone()], "")?))) {
        v_port_7 = adapters::lib_method("immutable.update", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("allOf"), proc_value(p_getFields_combineSchema_lambda_24, vec![v_allOfPart.clone()], "")], "mergedSchema.update")?;
        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_7.clone()).map(|_| V::Null)?;
    }
    return Ok(member_lit(&v_scope_2, "mergedSchema")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaRulesToNative (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaRulesToNative/schemaRulesToNative.ts:20#schemaRulesToNative
pub fn p_schemaRulesToNative_schemaRulesToNative(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let mut v_inputProps: V = V::Undef;
    let mut v_key_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_key_5: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_key_11: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_key_13: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_key_16: V = V::Undef;
    let mut v_called_17: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_key_22: V = V::Undef;
    let mut v_called_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_key_25: V = V::Undef;
    let mut v_called_26: V = V::Undef;
    let mut v_key_28: V = V::Undef;
    let mut v_called_29: V = V::Undef;
    let mut v_key_31: V = V::Undef;
    let mut v_called_32: V = V::Undef;
    let mut v_key_34: V = V::Undef;
    let mut v_called_35: V = V::Undef;
    v_inputProps = obj(vec![]);
    if (type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minLength")], false, false, "schema.get")?), "number")) {
        v_key_2 = crate::lit!("minLength");
        v_called_3 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minLength")], false, false, "schema.get")?;
        let _ = put(&v_inputProps, &v_key_2, v_called_3.clone()).map(|_| V::Null)?;
    }
    if (type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maxLength")], false, false, "schema.get")?), "number")) {
        v_key_5 = crate::lit!("maxLength");
        v_called_6 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maxLength")], false, false, "schema.get")?;
        let _ = put(&v_inputProps, &v_key_5, v_called_6.clone()).map(|_| V::Null)?;
    }
    if (type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minimum")], false, false, "schema.get")?), "number")) {
        v_t_10 = V::Bool(type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMinimum")], false, false, "schema.get")?), "boolean"));
        if truthy(&v_t_10) {
            v_t_10 = (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMinimum")], false, false, "schema.get")?);
        }
        if (truthy(&v_t_10)) {
            v_key_11 = crate::lit!("min");
            v_called_12 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minimum")], false, false, "schema.get")?;
            let _ = put(&v_inputProps, &v_key_11, add(&v_called_12, &n(1.0_f64))?).map(|_| V::Null)?;
        } else {
            v_key_13 = crate::lit!("min");
            v_called_14 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minimum")], false, false, "schema.get")?;
            let _ = put(&v_inputProps, &v_key_13, v_called_14.clone()).map(|_| V::Null)?;
        }
    } else {
        if (type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMinimum")], false, false, "schema.get")?), "number")) {
            v_key_16 = crate::lit!("min");
            v_called_17 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMinimum")], false, false, "schema.get")?;
            let _ = put(&v_inputProps, &v_key_16, add(&v_called_17, &n(1.0_f64))?).map(|_| V::Null)?;
        }
    }
    if (type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maximum")], false, false, "schema.get")?), "number")) {
        v_t_21 = V::Bool(type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMaximum")], false, false, "schema.get")?), "boolean"));
        if truthy(&v_t_21) {
            v_t_21 = (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMaximum")], false, false, "schema.get")?);
        }
        if (truthy(&v_t_21)) {
            v_key_22 = crate::lit!("max");
            v_called_23 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maximum")], false, false, "schema.get")?;
            v_port_24 = adapters::port("js.String", &[(match (&v_called_23,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_called_23, &n(1.0_f64))? })], "String")?;
            let _ = put(&v_inputProps, &v_key_22, v_port_24.clone()).map(|_| V::Null)?;
        } else {
            v_key_25 = crate::lit!("max");
            v_called_26 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maximum")], false, false, "schema.get")?;
            let _ = put(&v_inputProps, &v_key_25, v_called_26.clone()).map(|_| V::Null)?;
        }
    } else {
        if (type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMaximum")], false, false, "schema.get")?), "number")) {
            v_key_28 = crate::lit!("max");
            v_called_29 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMaximum")], false, false, "schema.get")?;
            let _ = put(&v_inputProps, &v_key_28, (match (&v_called_29,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_called_29, &n(1.0_f64))? })).map(|_| V::Null)?;
        }
    }
    if (type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("multipleOf")], false, false, "schema.get")?), "number")) {
        v_key_31 = crate::lit!("step");
        v_called_32 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("multipleOf")], false, false, "schema.get")?;
        let _ = put(&v_inputProps, &v_key_31, v_called_32.clone()).map(|_| V::Null)?;
    }
    if (truthy(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("pattern")], false, false, "schema.get")?))) {
        v_key_34 = crate::lit!("pattern");
        v_called_35 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("pattern")], false, false, "schema.get")?;
        let _ = put(&v_inputProps, &v_key_34, v_called_35.clone()).map(|_| V::Null)?;
    }
    return Ok(v_inputProps.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_findBranch_lambda_1 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:52#SchemaResource_findBranch_lambda_1
pub fn p_SchemaResource_findBranch_lambda_1(bound: &[V], args: &[V]) -> R {
    let v_branch = args.get(0).unwrap_or(&V::Undef);
    let v_key = args.get(1).unwrap_or(&V::Undef);
    let mut v_b: V = V::Undef;
    v_b = (*v_branch).clone();
    if (!(type_is(&v_b, "object")) || !(truthy(&(if ((strict_eq(&v_b, &V::Null)) || matches!(v_b, V::Undef)) { V::Undef } else { member_lit(&v_b, "children")? })))) {
        return Ok(V::Undef);
    } else {
        return Ok((method_call(&member_lit(&v_b, "children")?, &crate::lit!("get"), &[(*v_key).clone()], false, false, "b.children.get")?));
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
    return Ok(member_lit(&v_scope_1, "schemaBranch")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_4 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:107#SchemaResource_resourceFromSchema_lambda_4
pub fn p_SchemaResource_resourceFromSchema_lambda_4(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_canonical: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_context = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_opt_2: V = V::Undef;
    if truthy(&has_property(&member_lit(&member_lit(&v_scope_1, "resource")?, "schemas")?, &v_canonical)?) {
        return Ok(member(&member_lit(&member_lit(&v_scope_1, "resource")?, "schemas")?, &v_canonical)?);
    } else {
        if ((truthy(&(member_lit(&v_context, "resources")?))) && truthy(&has_property(&member_lit(&v_context, "resources")?, &v_canonical)?)) {
            v_opt_2 = member(&member_lit(&v_context, "resources")?, &v_canonical)?;
            return Ok((if ((strict_eq(&v_opt_2, &V::Null)) || matches!(v_opt_2, V::Undef)) { V::Undef } else { member_lit(&v_opt_2, "branch")? }));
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
    let ao_undef = V::Undef;
    let v_canonicalRef: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_getSchema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_refBranch_1: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_baseBranch: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    v_refBranch_1 = (call_text(&v_getSchema, &[v_canonicalRef.clone()], "getSchema")?);
    if !(truthy(&v_refBranch_1)) {
        v_r_3 = traced("Canonical_getBaseUrl", &[v_canonicalRef.clone()], p_Canonical_getBaseUrl)?;
        v_baseBranch = (call_text(&v_getSchema, &[((if (truthy(&v_r_3)) { v_r_3.clone() } else { crate::lit!("#") }))], "getSchema")?);
        if (truthy(&v_baseBranch)) {
            v_t_5 = (if ((strict_eq(&split(&v_canonicalRef, &crate::lit!("#"))?, &V::Null)) || matches!(split(&v_canonicalRef, &crate::lit!("#"))?, V::Undef)) { V::Undef } else { (if ((strict_eq(&member(&split(&v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, &V::Null)) || matches!(member(&split(&v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, V::Undef)) { V::Undef } else { member(&split(&member(&split(&v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, &crate::lit!("\\?"))?, &n(0.0_f64))? }) });
            v_refBranch_1 = (traced("SchemaResource_findBranch", &[((if (truthy(&v_t_5)) { v_t_5.clone() } else { crate::lit!("") })), v_baseBranch.clone()], p_SchemaResource_findBranch)?);
        }
    }
    return Ok(v_refBranch_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_6 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:149#SchemaResource_resourceFromSchema_lambda_6
pub fn p_SchemaResource_resourceFromSchema_lambda_6(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_locBranch: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_open = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_open, &crate::lit!("push"), &[v_locBranch.clone()], false, false, "open.push")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_7 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:152#SchemaResource_resourceFromSchema_lambda_7
pub fn p_SchemaResource_resourceFromSchema_lambda_7(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_canonicalRef: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_currentBranch = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_refs = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_reverseKeys: V = V::Undef;
    let mut v_keys: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_selfBranch: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_opt_12: V = V::Undef;
    let mut v_ancestorSchema: V = V::Undef;
    let mut v_opt_14: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_was_15: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    v_reverseKeys = (method_call(&(method_call(&member_lit(&v_currentBranch, "location")?, &crate::lit!("slice"), &[], false, false, "currentBranch.location.slice")?), &crate::lit!("reverse"), &[], false, false, "")?);
    v_keys = arr(vec![]);
    if ((strict_eq(&member_lit(&v_currentBranch, "ancestor")?, &V::Null)) || matches!(member_lit(&v_currentBranch, "ancestor")?, V::Undef)) {
        v_called_3 = V::Undef;
    } else {
        v_called_3 = method_call(&v_currentBranch, &crate::lit!("ancestor"), &[], false, true, "currentBranch.ancestor")?;
    }
    v_selfBranch = v_called_3.clone();
    let mut ao_it_port_4 = adapters::for_of(&[v_reverseKeys.clone()], "reverseKeys")?;
    while let Some(ao_x) = ao_it_port_4.next_value()? {
        v_called_6 = method_call(&v_keys, &crate::lit!("push"), &[(ao_x)], false, false, "keys.push")?;
        if (strict_eq(&(if ((strict_eq(&v_selfBranch, &V::Null)) || matches!(v_selfBranch, V::Undef)) { V::Undef } else { member_lit(&v_selfBranch, "type")? }), &crate::lit!("schema"))) {
            if ((strict_eq(&member_lit(&v_selfBranch, "value")?, &V::Null)) || matches!(member_lit(&v_selfBranch, "value")?, V::Undef)) {
                v_called_7 = V::Undef;
            } else {
                v_called_7 = method_call(&v_selfBranch, &crate::lit!("value"), &[], false, true, "selfBranch.value")?;
            }
            if ((strict_eq(&v_called_7, &V::Null)) || matches!(v_called_7, V::Undef)) {
                v_opt_12 = V::Undef;
            } else {
                v_opt_12 = (method_call(&v_called_7, &crate::lit!("setIn"), &[concat_then(&[(adapters::loop_port("items", &[(or_not_iterable(method_call(&(method_call(&v_keys, &crate::lit!("slice"), &[], false, false, "keys.slice")?), &crate::lit!("reverse"), &[], false, false, ""))?)], "")?)], vec![crate::lit!("$ref")]), v_canonicalRef.clone()], true, false, "")?);
            }
            v_ancestorSchema = v_opt_12.clone();
            if (truthy(&v_ancestorSchema)) {
                let _ = put(&v_selfBranch, &crate::lit!("value"), proc_value(p_SchemaResource_resourceFromSchema_lambda_7_lambda_25, vec![v_ancestorSchema.clone()], "")).map(|_| V::Null)?;
            }
        }
        if ((strict_eq(&v_selfBranch, &V::Null)) || matches!(v_selfBranch, V::Undef)) {
            v_opt_14 = V::Undef;
        } else {
            if ((strict_eq(&member_lit(&v_selfBranch, "ancestor")?, &V::Null)) || matches!(member_lit(&v_selfBranch, "ancestor")?, V::Undef)) {
                v_called_13 = V::Undef;
            } else {
                v_called_13 = method_call(&v_selfBranch, &crate::lit!("ancestor"), &[], true, true, "selfBranch?.ancestor")?;
            }
            v_opt_14 = v_called_13.clone();
        }
        v_selfBranch = v_opt_14.clone();
        continue;
    }
    v_was_15 = member(&v_refs, &v_canonicalRef)?;
    if !(truthy(&v_was_15)) {
        v_was_15 = arr(vec![]);
        let _ = put(&v_refs, &v_canonicalRef, v_was_15.clone()).map(|_| V::Null)?;
    }
    v_called_16 = method_call(&member(&v_refs, &v_canonicalRef)?, &crate::lit!("push"), &[v_currentBranch.clone()], false, false, "")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_8 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:193#SchemaResource_resourceFromSchema_lambda_8
pub fn p_SchemaResource_resourceFromSchema_lambda_8(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_dependentBranch: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_canonicalRef = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    let _ = put(&v_dependentBranch, &crate::lit!("reference"), proc_value(p_SchemaResource_resourceFromSchema_lambda_8_lambda_26, vec![v_scope_1.clone()], "")).map(|_| V::Null)?;
    v_called_1 = method_call(&member(&member_lit(&member_lit(&v_scope_1, "resource")?, "refs")?, &v_canonicalRef)?, &crate::lit!("push"), &[v_dependentBranch.clone()], false, false, "")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resolveUri (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:8#resolveUri
pub fn p_Canonical_resolveUri(bound: &[V], args: &[V]) -> R {
    let mut v_base = arg(args, 0);
    let v_relative = args.get(1).unwrap_or(&V::Undef);
    let mut v_pathPos: V = V::Undef;
    let mut v_hashPos: V = V::Undef;
    let mut v_origin: V = V::Undef;
    let mut v_path: V = V::Undef;
    let mut v_relativeParts: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_nextPath: V = V::Undef;
    if (truthy(&ends_with(&v_base, &crate::lit!("/"))?)) {
        v_base = (method_call(&v_base, &crate::lit!("slice"), &[n(0.0_f64), n(-1.0_f64)], false, false, "base.slice")?);
    }
    if truthy(&matches_re(v_relative, &crate::lit!("^[a-zA-Z][a-zA-Z\\d+\\-.]*:"), &V::Undef)?) {
        return Ok((*v_relative).clone());
    } else if (truthy(&starts_with(&v_base, &crate::lit!("#"))?)) {
        return Ok((*v_relative).clone());
    } else {
        v_pathPos = (method_call(&v_base, &crate::lit!("indexOf"), &[crate::lit!("/"), add(&(method_call(&v_base, &crate::lit!("indexOf"), &[crate::lit!("://")], false, false, "base.indexOf")?), &n(3.0_f64))?], false, false, "base.indexOf")?);
        v_hashPos = (method_call(&v_base, &crate::lit!("indexOf"), &[crate::lit!("#"), (if truthy(&(match (&v_pathPos,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == -1.0_f64)), _ => V::Bool(strict_eq(&v_pathPos, &n(-1.0_f64))) })) { V::Undef } else { v_pathPos.clone() })], false, false, "base.indexOf")?);
        v_origin = (method_call(&v_base, &crate::lit!("slice"), &[n(0.0_f64), (if truthy(&(match (&v_pathPos,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == -1.0_f64)), _ => V::Bool(strict_eq(&v_pathPos, &n(-1.0_f64))) })) { (if truthy(&(match (&v_hashPos,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == -1.0_f64)), _ => V::Bool(strict_eq(&v_hashPos, &n(-1.0_f64))) })) { V::Undef } else { v_hashPos.clone() }) } else { v_pathPos.clone() })], false, false, "base.slice")?);
        v_path = (method_call(&v_base, &crate::lit!("slice"), &[(if truthy(&(match (&v_pathPos,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == -1.0_f64)), _ => V::Bool(strict_eq(&v_pathPos, &n(-1.0_f64))) })) { member_lit(&v_origin, "length")? } else { v_pathPos.clone() }), (if truthy(&(match (&v_hashPos,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == -1.0_f64)), _ => V::Bool(strict_eq(&v_hashPos, &n(-1.0_f64))) })) { V::Undef } else { v_hashPos.clone() })], false, false, "base.slice")?);
        if (truthy(&starts_with(v_relative, &crate::lit!("#"))?)) {
            return Ok(add(&add(&string_of(&v_origin)?, &string_of(&v_path)?)?, &string_of(&(if (strict_eq(v_relative, &crate::lit!("#"))) { crate::lit!("") } else { (*v_relative).clone() }))?)?);
        } else {
            v_relativeParts = split(&(if (truthy(&starts_with(v_relative, &crate::lit!("/"))?)) { substring(v_relative, &n(2.0_f64), &V::Undef)? } else { (*v_relative).clone() }), &crate::lit!("/"))?;
            while (true) {
                if !(strict_eq(&member(&v_relativeParts, &n(0.0_f64))?, &crate::lit!(".."))) {
                } else {
                    v_called_7 = method_call(&v_relativeParts, &crate::lit!("shift"), &[], false, false, "relativeParts.shift")?;
                    continue;
                }
                break;
            }
            while (true) {
                if !(strict_eq(&member(&v_relativeParts, &n(0.0_f64))?, &crate::lit!("."))) {
                } else {
                    v_called_8 = method_call(&v_relativeParts, &crate::lit!("shift"), &[], false, false, "relativeParts.shift")?;
                    continue;
                }
                break;
            }
            v_nextPath = string_join(&v_relativeParts, &crate::lit!("/"))?;
            return Ok(add(&string_of(&v_origin)?, &string_of(&(if (truthy(&starts_with(&v_nextPath, &crate::lit!("/"))?)) { v_nextPath.clone() } else { add(&crate::lit!("/"), &v_nextPath)? }))?)?);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getHashPortion (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:95#getHashPortion
pub fn p_Canonical_getHashPortion(bound: &[V], args: &[V]) -> R {
    let v_testUri = args.get(0).unwrap_or(&V::Undef);
    let mut v_hashIndex: V = V::Undef;
    let mut v_hashPart: V = V::Undef;
    v_hashIndex = (method_call(v_testUri, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "testUri.indexOf")?);
    if (match (&v_hashIndex,) { (V::Num(scalar_0),) => ((*scalar_0) == -1.0_f64), _ => (strict_eq(&v_hashIndex, &n(-1.0_f64))) }) {
        return Ok(V::Null);
    } else {
        v_hashPart = (method_call(v_testUri, &crate::lit!("substring"), &[(match (&v_hashIndex,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) + 1.0_f64)), _ => add(&v_hashIndex, &n(1.0_f64))? })], false, false, "testUri.substring")?);
        return Ok((if (truthy(&v_hashPart)) { v_hashPart.clone() } else { crate::lit!("") }));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resolveCanonicalLocation (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:74#resolveCanonicalLocation
pub fn p_Canonical_resolveCanonicalLocation(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_parent: V = V::Undef;
    let mut v_location: V = V::Undef;
    let mut v_retrievalUri: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("parent"), &V::Null)?;
    v_parent = (member(v_arg_0, &crate::lit!("parent"))?);
    v_location = (member(v_arg_0, &crate::lit!("location"))?);
    v_retrievalUri = (member(v_arg_0, &crate::lit!("retrievalUri"))?);
    if (truthy(&(if ((strict_eq(&v_parent, &V::Null)) || matches!(v_parent, V::Undef)) { V::Undef } else { member_lit(&v_parent, "canonical")? }))) {
        v_r_5 = traced("toPointer_toPointer", &[v_location.clone()], p_toPointer_toPointer)?;
        if (kind_is(&v_r_5, "error")) {
            return Ok(v_r_5.clone());
        } else {
            v_t_11 = (p_Canonical_resolveUri(&[], &[member_lit(&v_parent, "canonical")?, add(&crate::lit!("#"), &v_r_5)?])?);
        }
    } else {
        if (truthy(&v_retrievalUri)) {
            v_r_7 = traced("toPointer_toPointer", &[v_location.clone()], p_toPointer_toPointer)?;
            if (kind_is(&v_r_7, "error")) {
                return Ok(v_r_7.clone());
            } else {
                v_t_10 = (p_Canonical_resolveUri(&[], &[v_retrievalUri.clone(), add(&crate::lit!("#"), &v_r_7)?])?);
            }
        } else {
            v_r_9 = traced("toPointer_toPointer", &[v_location.clone()], p_toPointer_toPointer)?;
            if (kind_is(&v_r_9, "error")) {
                return Ok(v_r_9.clone());
            } else {
                v_t_10 = add(&crate::lit!("#"), &v_r_9)?;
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
    let v_branchUri = args.get(0).unwrap_or(&V::Undef);
    let v_testUri = args.get(1).unwrap_or(&V::Undef);
    let mut v_currentRoot: V = V::Undef;
    let mut v_nextRoot: V = V::Undef;
    v_currentRoot = (traced("Canonical_getBaseUrl", &[(*v_branchUri).clone()], p_Canonical_getBaseUrl)?);
    v_nextRoot = (traced("Canonical_getBaseUrl", &[(*v_testUri).clone()], p_Canonical_getBaseUrl)?);
    return Ok((match (&v_currentRoot, &v_nextRoot,) { (V::Str(scalar_0), V::Str(scalar_1),) => V::Bool((scalar_0 == scalar_1)), _ => V::Bool(strict_eq(&v_currentRoot, &v_nextRoot)) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ignoreTypesDefault (made once)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeIsDistinct/schemaTypeIsDistinct.ts:43#ignoreTypesDefault (made once)
pub fn p_schemaTypeIsDistinct_ignoreTypesDefault_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("schemaTypeIsDistinct_ignoreTypesDefault_value"))?) {
        return Ok(property(&v_app, &crate::lit!("schemaTypeIsDistinct_ignoreTypesDefault_value"))?);
    } else {
        v_port_1 = adapters::port("js.new.Set", &[arr(vec![crate::lit!("null")])], "")?;
        let _ = put(&v_app, &crate::lit!("schemaTypeIsDistinct_ignoreTypesDefault_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("schemaTypeIsDistinct_ignoreTypesDefault_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaTypeToDistinct_schemaTypeToDistinct_lambda_9 (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeToDistinct/schemaTypeToDistinct.ts:62#schemaTypeToDistinct_schemaTypeToDistinct_lambda_9
pub fn p_schemaTypeToDistinct_schemaTypeToDistinct_lambda_9(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_c: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_v: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_noInputTypes = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_port_2: V = V::Undef;
    if (truthy(&(method_call(&v_noInputTypes, &crate::lit!("includes"), &[v_v.clone()], false, false, "noInputTypes.includes")?))) {
        return Ok(v_c.clone());
    } else {
        v_port_2 = adapters::lib_method("immutable.push", &[v_c.clone(), v_v.clone()], "c.push")?;
        return Ok(v_c.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// makeTranslator_makeTranslator_lambda_10 (packages/ui-schema/src/Translator/makeTranslator.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Translator/makeTranslator.ts:22#makeTranslator_makeTranslator_lambda_10
pub fn p_makeTranslator_makeTranslator_lambda_10(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_text: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_context = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut v_locale = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_dictionary = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 1) };
    let mut v_schemaT: V = V::Undef;
    let mut v_translation: V = V::Undef;
    if matches!(v_context, V::Undef) {
        v_context = (adapters::port("immutable.Map", &[], "Map")?);
    }
    if matches!(v_schema, V::Undef) {
        v_schema = V::Undef;
    }
    v_schemaT = (traced("TranslatorRelative_getSchemaTranslationRelative", &[v_schema.clone(), v_context.clone(), v_locale.clone()], p_TranslatorRelative_getSchemaTranslationRelative)?);
    if (truthy(&not(&is_undefined(&v_schemaT))) && (!strict_eq(&v_schemaT, &V::Null))) {
        return Ok(v_schemaT.clone());
    } else if !(type_is(&v_text, "string")) {
        return Ok(V::Undef);
    } else {
        v_translation = (adapters::lib_method("immutable.getIn", &[v_dictionary.clone(), split(&v_text, &crate::lit!("\\."))?], "dictionary.getIn")?);
        if (type_is(&v_translation, "function")) {
            return Ok((call_text(&v_translation, &[v_context.clone(), v_locale.clone()], "translation")?));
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
    let v_name = args.get(0).unwrap_or(&V::Undef);
    let v_tt = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_5: V = V::Undef;
    let mut v_lastIndex: V = V::Undef;
    if (strict_eq(v_tt, &crate::lit!("ol"))) {
        if (type_is(v_name, "number")) {
            return Ok(add(&add(v_name, &n(1.0_f64))?, &crate::lit!("."))?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("upper"))) {
        if (type_is(v_name, "string")) {
            return Ok(upper(v_name)?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("lower"))) {
        if (type_is(v_name, "string")) {
            return Ok(lower(v_name)?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("upper-beauty"))) {
        if (type_is(v_name, "string")) {
            return Ok(upper(&(p_beautify_beauty(&[], &[(*v_name).clone(), V::Undef])?))?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("lower-beauty"))) {
        if (type_is(v_name, "string")) {
            return Ok(lower(&(p_beautify_beauty(&[], &[(*v_name).clone(), V::Undef])?))?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("beauty-text"))) {
        v_t_5 = V::Bool(type_is(v_name, "string"));
        if truthy(&v_t_5) {
            v_t_5 = (adapters::port("js.isNaN", &[(adapters::port("js.Number", &[(*v_name).clone()], "Number")?)], "isNaN")?);
        }
        if (truthy(&v_t_5)) {
            return Ok((p_beautify_beauty(&[], &[(*v_name).clone(), V::Undef])?));
        }
    } else if (strict_eq(v_tt, &crate::lit!("beauty-igno-lead"))) {
        if (type_is(v_name, "string")) {
            v_lastIndex = n(0.0_f64);
            while (true) {
                if (strict_eq(&(adapters::port("js.exec", &[(adapters::port("js.new.RegExp", &[(adapters::port("js.new.RegExp", &[crate::lit!("[.\\-_]"), crate::lit!("g")], "")?)], "")?), member(v_name, &v_lastIndex)?], "")?), &V::Null)) {
                } else {
                    v_lastIndex = increment(&to_numeric(&v_lastIndex)?)?;
                    if truthy(&not(&compare("lt", &v_lastIndex, &member(v_name, &crate::lit!("length"))?)?)) {
                    } else {
                        continue;
                    }
                }
                break;
            }
            return Ok(add(&(method_call(v_name, &crate::lit!("slice"), &[n(0.0_f64), v_lastIndex.clone()], false, false, "name.slice")?), &(p_beautify_beauty(&[], &[(method_call(v_name, &crate::lit!("slice"), &[v_lastIndex.clone()], false, false, "name.slice")?), V::Undef])?))?);
        }
    }
    return Ok((*v_name).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// beauty (packages/ui-schema/src/Utils/beautify/beautify.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/beautify/beautify.ts:40#beauty
pub fn p_beautify_beauty(bound: &[V], args: &[V]) -> R {
    let v_name = args.get(0).unwrap_or(&V::Undef);
    let v_beautified = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_2: V = V::Undef;
    let mut v_tmp: V = V::Undef;
    let mut v_beauty: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if !(type_is(v_name, "string")) {
        return Ok((*v_name).clone());
    } else {
        if ((strict_eq(v_beautified, &V::Null)) || truthy(&is_undefined(v_beautified))) {
            v_opt_2 = V::Undef;
        } else {
            v_opt_2 = (method_call(v_beautified, &crate::lit!("get"), &[(*v_name).clone()], true, false, "beautified?.get")?);
        }
        v_tmp = v_opt_2.clone();
        if truthy(&not(&is_undefined(&v_tmp))) {
            return Ok(v_tmp.clone());
        } else {
            v_beauty = string_join(&(method_call(&split(&regex_replace(v_name, &crate::lit!("[_.\\-\\s]+"), &crate::lit!(" "))?, &crate::lit!(" "))?, &crate::lit!("map"), &[proc_value(p_beautify_beauty_lambda_27, vec![], "")], false, false, "")?), &crate::lit!(" "))?;
            if (truthy(v_beautified)) {
                v_called_4 = method_call(v_beautified, &crate::lit!("set"), &[(*v_name).clone(), v_beauty.clone()], false, false, "beautified.set")?;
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
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_scope_1 = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("isImmutableDeep_isImmutableDeep", &[v_e.clone(), member_lit(&v_scope_1, "curr")?], p_isImmutableDeep_isImmutableDeep)?;
    let _ = put(&v_scope_1, &crate::lit!("curr"), v_r_1.clone()).map(|_| V::Null)?;
    return Ok(property(&v_scope_1, &crate::lit!("curr"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isImmutableDeep_isImmutableDeep_lambda_12 (packages/ui-schema/src/Utils/isImmutableDeep/isImmutableDeep.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isImmutableDeep/isImmutableDeep.ts:15#isImmutableDeep_isImmutableDeep_lambda_12
pub fn p_isImmutableDeep_isImmutableDeep_lambda_12(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_scope_1 = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("isImmutableDeep_isImmutableDeep", &[v_e.clone(), member_lit(&v_scope_1, "curr")?], p_isImmutableDeep_isImmutableDeep)?;
    let _ = put(&v_scope_1, &crate::lit!("curr"), v_r_1.clone()).map(|_| V::Null)?;
    return Ok(property(&v_scope_1, &crate::lit!("curr"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isImmutableDeep_isImmutableDeep_lambda_13 (packages/ui-schema/src/Utils/isImmutableDeep/isImmutableDeep.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isImmutableDeep/isImmutableDeep.ts:17#isImmutableDeep_isImmutableDeep_lambda_13
pub fn p_isImmutableDeep_isImmutableDeep_lambda_13(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_scope_1 = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("isImmutableDeep_isImmutableDeep", &[v_e.clone(), member_lit(&v_scope_1, "curr")?], p_isImmutableDeep_isImmutableDeep)?;
    let _ = put(&v_scope_1, &crate::lit!("curr"), v_r_1.clone()).map(|_| V::Null)?;
    return Ok(property(&v_scope_1, &crate::lit!("curr"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// mergeSchema_mergeSchema_lambda_14 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/mergeSchema/mergeSchema.ts:13#mergeSchema_mergeSchema_lambda_14
pub fn p_mergeSchema_mergeSchema_lambda_14(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_properties: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_bSchema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_bProperties: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_aProperties: V = V::Undef;
    let mut v_opt_6: V = V::Undef;
    v_bProperties = (adapters::lib_method("immutable.get", &[v_bSchema.clone(), crate::lit!("properties")], "bSchema.get")?);
    v_t_4 = not(&V::Bool(truthy(&(adapters::port("immutable.Map.isMap", &[v_properties.clone()], "Map.isMap")?))));
    if truthy(&not(&v_t_4)) {
        v_t_4 = not(&V::Bool(truthy(&(adapters::port("immutable.Map.isMap", &[v_bProperties.clone()], "Map.isMap")?))));
    }
    if (truthy(&v_t_4)) {
        return Ok(v_properties.clone());
    } else {
        v_aProperties = v_properties.clone();
        if ((strict_eq(&v_bProperties, &V::Null)) || matches!(v_bProperties, V::Undef)) {
            v_opt_6 = V::Undef;
        } else {
            v_opt_6 = (adapters::lib_method("immutable.map", &[v_bProperties.clone(), proc_value(p_mergeSchema_mergeSchema_lambda_14_lambda_28, vec![v_aProperties.clone()], "")], "bProperties?.map")?);
        }
        return Ok((adapters::lib_method("immutable.merge", &[v_aProperties.clone(), v_opt_6.clone()], "aProperties.merge")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// mergeListUnique (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/mergeSchema/mergeSchema.ts:70#mergeListUnique
pub fn p_mergeSchema_mergeListUnique(bound: &[V], args: &[V]) -> R {
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let v_b = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_3: V = V::Undef;
    v_t_3 = not(&V::Bool(truthy(&(adapters::port("immutable.List.isList", &[(*v_a).clone()], "List.isList")?))));
    if truthy(&not(&v_t_3)) {
        v_t_3 = not(&V::Bool(truthy(&(adapters::port("immutable.List.isList", &[(*v_b).clone()], "List.isList")?))));
    }
    if (truthy(&v_t_3)) {
        return Ok((*v_b).clone());
    } else {
        return Ok((adapters::lib_method("immutable.toList", &[(adapters::lib_method("immutable.toSet", &[(adapters::lib_method("immutable.concat", &[(*v_a).clone(), (*v_b).clone()], "a.concat")?)], "")?)], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// sortScalarList_sortScalarList_lambda_15 (packages/ui-schema/src/Utils/sortScalarList/sortScalarList.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/sortScalarList/sortScalarList.ts:5#sortScalarList_sortScalarList_lambda_15
pub fn p_sortScalarList_sortScalarList_lambda_15(bound: &[V], args: &[V]) -> R {
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let mut v_b = arg(args, 1);
    let mut v_t_2: V = V::Undef;
    if matches!(v_b, V::Undef) {
        v_b = crate::lit!("");
    }
    if (type_is(v_a, "string")) {
        v_t_2 = (method_call(v_a, &crate::lit!("localeCompare"), &[v_b.clone()], false, false, "a.localeCompare")?);
    } else {
        v_t_2 = (if (type_is(v_a, "number")) { (if truthy(&(match (v_a, &v_b,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) > (*scalar_1))), _ => compare("gt", v_a, &v_b)? })) { n(1.0_f64) } else { (if truthy(&(match (v_a, &v_b,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", v_a, &v_b)? })) { n(-1.0_f64) } else { n(0.0_f64) }) }) } else { n(1.0_f64) });
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// addBranch (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:28#addBranch
pub fn p_walkBranch_addBranch(bound: &[V], args: &[V]) -> R {
    let v_ancestor = args.get(0).unwrap_or(&V::Undef);
    let v_nestedKey = args.get(1).unwrap_or(&V::Undef);
    let v_instanceLocation = args.get(2).unwrap_or(&V::Undef);
    let mut v_childBranch: V = V::Undef;
    let mut v_was_2: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_childBranch = (p_walkBranch_makeBranch(&[], &[(*v_ancestor).clone(), (*v_nestedKey).clone(), (*v_instanceLocation).clone()])?);
    v_was_2 = member(v_ancestor, &crate::lit!("children"))?;
    if !(truthy(&v_was_2)) {
        v_was_2 = (adapters::port("js.new.Map", &[], "")?);
        let _ = put(v_ancestor, &crate::lit!("children"), v_was_2.clone()).map(|_| V::Null)?;
    }
    v_port_4 = adapters::lib_method("immutable.set", &[member(v_ancestor, &crate::lit!("children"))?, (*v_nestedKey).clone(), v_childBranch.clone()], "ancestor.children.set")?;
    return Ok(v_childBranch.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// addSchemaBranch (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:39#addSchemaBranch
pub fn p_walkBranch_addSchemaBranch(bound: &[V], args: &[V]) -> R {
    let v_ancestor = args.get(0).unwrap_or(&V::Undef);
    let v_ancestorCanonical = args.get(1).unwrap_or(&V::Undef);
    let v_nestedKey = args.get(2).unwrap_or(&V::Undef);
    let v_instanceLocation = args.get(3).unwrap_or(&V::Undef);
    let v_schema = args.get(4).unwrap_or(&V::Undef);
    let v_context = args.get(5).unwrap_or(&V::Undef);
    let mut v_childBranch: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_childBranch = (p_walkBranch_makeBranch(&[], &[(*v_ancestor).clone(), (*v_nestedKey).clone(), (*v_instanceLocation).clone()])?);
    let _ = put(&v_childBranch, &crate::lit!("type"), crate::lit!("schema")).map(|_| V::Null)?;
    let _ = put(&v_childBranch, &crate::lit!("value"), proc_value(p_walkBranch_addSchemaBranch_lambda_29, vec![(*v_schema).clone()], "")).map(|_| V::Null)?;
    v_r_2 = traced("Canonical_makeCanonical", &[obj_lit(vec![("schema", (*v_schema).clone()), ("location", arr(vec![(*v_nestedKey).clone()])), ("ancestorLocation", member(v_ancestor, &crate::lit!("location"))?), ("ancestorCanonical", (*v_ancestorCanonical).clone()), ("retrievalUri", (if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) { V::Undef } else { member(v_context, &crate::lit!("retrievalUri"))? }))])], p_Canonical_makeCanonical)?;
    if (kind_is(&v_r_2, "error")) {
        return Ok(v_r_2.clone());
    } else {
        let _ = put(&v_childBranch, &crate::lit!("canonical"), v_r_2.clone()).map(|_| V::Null)?;
        v_port_3 = adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("$schema"), (if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) { V::Undef } else { member(v_context, &crate::lit!("dialect"))? })], "schema.get")?;
        let _ = put(&v_childBranch, &crate::lit!("dialect"), v_port_3.clone()).map(|_| V::Null)?;
        if (truthy(&member_lit(&member_lit(&v_childBranch, "canonical")?, "isRoot")?)) {
            let _ = put(&v_childBranch, &crate::lit!("location"), arr(vec![])).map(|_| V::Null)?;
        }
        v_port_4 = adapters::lib_method("immutable.set", &[member(v_ancestor, &crate::lit!("children"))?, (*v_nestedKey).clone(), v_childBranch.clone()], "")?;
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
    return Ok((adapters::lib_method("immutable.set", &[v_schema.clone(), crate::lit!("$ref"), v_canonicalRef.clone()], "schema.set")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_walkBranch_lambda_17 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:222#walkBranch_walkBranch_lambda_17
pub fn p_walkBranch_walkBranch_lambda_17(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_branch = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_context = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_onSchema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_collectionBranch: V = V::Undef;
    let mut v_was_3: V = V::Undef;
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
    let mut v_called_18: V = V::Undef;
    if (truthy(&(adapters::lib_method("immutable.get", &[v_schema.clone(), v_keyword.clone()], "schema.get")?))) {
        v_collectionBranch = (p_walkBranch_addBranch(&[], &[v_branch.clone(), v_keyword.clone(), arr(vec![])])?);
        v_was_3 = member_lit(&v_collectionBranch, "children")?;
        if !(truthy(&v_was_3)) {
            v_was_3 = (adapters::port("js.new.Map", &[], "")?);
            let _ = put(&v_collectionBranch, &crate::lit!("children"), v_was_3.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_7 = adapters::for_of(&[(or_not_iterable(adapters::lib_method("immutable.entries", &[(adapters::lib_method("immutable.get", &[v_schema.clone(), v_keyword.clone()], "schema.get")?)], ""))?)], "")?;
        while let Some(ao_x) = ao_it_port_7.next_value()? {
            v_port_10 = adapters::loop_port("iterator", &[(ao_x)], "")?;
            v_done_11 = V::Bool(false);
            v_part_12 = V::Undef;
            if truthy(&not(&v_done_11)) {
                v_port_13 = adapters::loop_port("next", &[v_port_10.clone()], "")?;
                if truthy(&member_lit(&v_port_13, "done")?) {
                    v_done_11 = V::Bool(true);
                } else {
                    v_part_12 = member_lit(&v_port_13, "value")?;
                }
            }
            v_nestedKey = v_part_12.clone();
            v_part_14 = V::Undef;
            if truthy(&not(&v_done_11)) {
                v_port_15 = adapters::loop_port("next", &[v_port_10.clone()], "")?;
                if truthy(&member_lit(&v_port_15, "done")?) {
                    v_done_11 = V::Bool(true);
                } else {
                    v_part_14 = member_lit(&v_port_15, "value")?;
                }
            }
            v_nestedSchema = v_part_14.clone();
            if truthy(&not(&v_done_11)) {
                v_port_16 = adapters::port("js.iteratorClose", &[v_port_10.clone()], "")?;
            }
            v_r_17 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member_lit(&v_branch, "canonical")?, v_nestedKey.clone(), arr(vec![]), v_nestedSchema.clone(), v_context.clone()])?;
            if (kind_is(&v_r_17, "error")) {
            } else {
                v_called_18 = call_text(&v_onSchema, &[(v_r_17.clone())], "onSchema")?;
                continue;
            }
            return Ok(v_r_17.clone());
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
    let ao_undef = V::Undef;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_branch = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_context = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_onSchema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_keywordSchema: V = V::Undef;
    let mut v_was_2: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    v_keywordSchema = (adapters::lib_method("immutable.get", &[v_schema.clone(), v_keyword.clone()], "schema.get")?);
    if ((truthy(&v_keywordSchema)) && (type_is(&v_keywordSchema, "object"))) {
        v_was_2 = member_lit(&v_branch, "children")?;
        if !(truthy(&v_was_2)) {
            v_was_2 = (adapters::port("js.new.Map", &[], "")?);
            let _ = put(&v_branch, &crate::lit!("children"), v_was_2.clone()).map(|_| V::Null)?;
        }
        v_r_4 = p_walkBranch_addSchemaBranch(&[], &[v_branch.clone(), member_lit(&v_branch, "canonical")?, v_keyword.clone(), arr(vec![]), v_keywordSchema.clone(), v_context.clone()])?;
        if (kind_is(&v_r_4, "error")) {
            return Ok(v_r_4.clone());
        } else {
            v_called_5 = call_text(&v_onSchema, &[(v_r_4.clone())], "onSchema")?;
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}


#[inline]
fn native_p_isEqualObjectContents_isEqualObjectContents_lambda_19(a0: &V, a1: &V) -> bool {
    strict_eq(a0, a1)
}
/// isEqualObjectContents_isEqualObjectContents_lambda_19 (packages/ui-schema/src/Utils/isEqualObjectContents/isEqualObjectContents.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isEqualObjectContents/isEqualObjectContents.ts:7#isEqualObjectContents_isEqualObjectContents_lambda_19
pub fn p_isEqualObjectContents_isEqualObjectContents_lambda_19(bound: &[V], args: &[V]) -> R {
    if bound.is_empty() {
        if let Some(out) = (|| -> Option<bool> {
        let a0 = args.get(0)?;
        let a1 = args.get(1)?;
        Some(native_p_isEqualObjectContents_isEqualObjectContents_lambda_19(a0, a1))
        })() { return Ok(V::Bool(out)); }
    }
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let v_b = args.get(1).unwrap_or(&V::Undef);
    return Ok(V::Bool(strict_eq(v_a, v_b)));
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
    let mut v_r_6: V = V::Undef;
    let mut v_opt_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_r_17: V = V::Undef;
    let mut v_opt_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_r_26: V = V::Undef;
    v_newSchema = v_schema.clone();
    v_opt_1 = member_lit(&v_scope_1, "prefixItems")?;
    if (truthy(&(if ((strict_eq(&v_opt_1, &V::Null)) || matches!(v_opt_1, V::Undef)) { V::Undef } else { member_lit(&v_opt_1, "size")? }))) {
        v_port_2 = adapters::port("immutable.List", &[], "List")?;
        v_port_3 = adapters::lib_method("immutable.reduce", &[member_lit(&v_scope_1, "prefixItems")?, proc_value(p_getFields_getFields_lambda_20_lambda_30, vec![v_options.clone()], ""), v_port_2.clone()], "prefixItems.reduce")?;
        v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("prefixItems"), v_port_3.clone()], "newSchema.set")?);
    } else {
        v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("prefixItems")], "newSchema.delete")?);
    }
    if (truthy(&member_lit(&v_scope_1, "items")?)) {
        v_r_6 = traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "items")?, v_options.clone()], p_getFields_resolveSchema)?;
        if (kind_is(&v_r_6, "error")) {
            return Ok(v_r_6.clone());
        } else {
            v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("items"), v_r_6.clone()], "newSchema.set")?);
        }
    } else if !(truthy(&member_lit(&v_scope_1, "additionalItems")?)) {
        v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("items"), V::Bool(false)], "newSchema.set")?);
    } else {
        v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("items")], "newSchema.delete")?);
    }
    if (truthy(&(adapters::lib_method("immutable.has", &[v_newSchema.clone(), crate::lit!("additionalItems")], "newSchema.has")?))) {
        v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("additionalItems")], "newSchema.delete")?);
    }
    v_opt_12 = member_lit(&v_scope_1, "properties")?;
    if (truthy(&(if ((strict_eq(&v_opt_12, &V::Null)) || matches!(v_opt_12, V::Undef)) { V::Undef } else { member_lit(&v_opt_12, "size")? }))) {
        v_port_13 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
        v_port_14 = adapters::lib_method("immutable.reduce", &[member_lit(&v_scope_1, "properties")?, proc_value(p_getFields_getFields_lambda_20_lambda_31, vec![v_options.clone()], ""), v_port_13.clone()], "properties.reduce")?;
        v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("properties"), v_port_14.clone()], "newSchema.set")?);
    } else {
        v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("properties")], "newSchema.delete")?);
    }
    if (truthy(&member_lit(&v_scope_1, "additionalPropertiesSchema")?)) {
        v_r_17 = traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "additionalPropertiesSchema")?, v_options.clone()], p_getFields_resolveSchema)?;
        if (kind_is(&v_r_17, "error")) {
            return Ok(v_r_17.clone());
        } else {
            v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("additionalProperties"), v_r_17.clone()], "newSchema.set")?);
        }
    } else if !(truthy(&member_lit(&v_scope_1, "additionalProperties")?)) {
        v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("additionalProperties"), V::Bool(false)], "newSchema.set")?);
    } else {
        v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("additionalProperties")], "newSchema.delete")?);
    }
    v_opt_21 = member_lit(&v_scope_1, "patternProperties")?;
    if (truthy(&(if ((strict_eq(&v_opt_21, &V::Null)) || matches!(v_opt_21, V::Undef)) { V::Undef } else { member_lit(&v_opt_21, "size")? }))) {
        v_port_22 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
        v_port_23 = adapters::lib_method("immutable.reduce", &[member_lit(&v_scope_1, "patternProperties")?, proc_value(p_getFields_getFields_lambda_20_lambda_32, vec![v_options.clone()], ""), v_port_22.clone()], "patternProperties.reduce")?;
        v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("patternProperties"), v_port_23.clone()], "newSchema.set")?);
    } else {
        v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("patternProperties")], "newSchema.delete")?);
    }
    if (truthy(&member_lit(&v_scope_1, "propertyNames")?)) {
        v_r_26 = traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "propertyNames")?, v_options.clone()], p_getFields_resolveSchema)?;
        if (kind_is(&v_r_26, "error")) {
            return Ok(v_r_26.clone());
        } else {
            v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("propertyNames"), v_r_26.clone()], "newSchema.set")?);
        }
    } else {
        v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("propertyNames")], "newSchema.delete")?);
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
    let mut v_r_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_opt_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    if matches!(v_prefer, V::Undef) {
        v_prefer = crate::lit!("properties");
    }
    v_t_1 = member_lit(&v_scope_1, "items")?;
    if truthy(&{ let t = V::Bool(truthy(&((if (truthy(&v_t_1)) { v_t_1.clone() } else { member_lit(&v_scope_1, "prefixItems")? })))); if truthy(&t) { { let t = (match &v_prefer { V::Str(value) => V::Bool(value.as_ref() == "items"), _ => V::Bool(strict_eq(&v_prefer, &crate::lit!("items"))) }); if truthy(&t) { t } else { not(&V::Bool(truthy(&member_lit(&v_scope_1, "properties")?))) } } } else { t } }) {
        if (truthy(&member_lit(&v_scope_1, "items")?)) {
            v_r_3 = traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "items")?, v_options.clone()], p_getFields_resolveSchema)?;
            if (kind_is(&v_r_3, "error")) {
                return Ok(v_r_3.clone());
            } else {
                v_t_4 = v_r_3.clone();
            }
        } else {
            v_t_4 = V::Null;
        }
        v_opt_5 = member_lit(&v_scope_1, "prefixItems")?;
        if (truthy(&(if ((strict_eq(&v_opt_5, &V::Null)) || matches!(v_opt_5, V::Undef)) { V::Undef } else { member_lit(&v_opt_5, "size")? }))) {
            v_port_6 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
            v_t_8 = (adapters::lib_method("immutable.reduce", &[member_lit(&v_scope_1, "prefixItems")?, proc_value(p_getFields_getFields_lambda_21_lambda_33, vec![v_options.clone()], ""), v_port_6.clone()], "prefixItems.reduce")?);
        } else {
            v_t_8 = V::Null;
        }
        return Ok(obj_lit(vec![("kind", crate::lit!("items")), ("additional", member_lit(&v_scope_1, "additionalItems")?), ("schema", v_t_4.clone()), ("children", v_t_8.clone())]));
    } else {
        v_t_9 = member_lit(&v_scope_1, "properties")?;
        if truthy(&{ let t = V::Bool(truthy(&((if (truthy(&v_t_9)) { v_t_9.clone() } else { member_lit(&v_scope_1, "additionalPropertiesSchema")? })))); if truthy(&t) { { let t = (match &v_prefer { V::Str(value) => V::Bool(value.as_ref() == "properties"), _ => V::Bool(strict_eq(&v_prefer, &crate::lit!("properties"))) }); if truthy(&t) { t } else { not(&V::Bool(truthy(&member_lit(&v_scope_1, "items")?))) } } } else { t } }) {
            if (truthy(&member_lit(&v_scope_1, "additionalPropertiesSchema")?)) {
                v_r_11 = traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "additionalPropertiesSchema")?, v_options.clone()], p_getFields_resolveSchema)?;
                if (kind_is(&v_r_11, "error")) {
                    return Ok(v_r_11.clone());
                } else {
                    v_t_12 = v_r_11.clone();
                }
            } else {
                v_t_12 = V::Null;
            }
            v_opt_13 = member_lit(&v_scope_1, "properties")?;
            if (truthy(&(if ((strict_eq(&v_opt_13, &V::Null)) || matches!(v_opt_13, V::Undef)) { V::Undef } else { member_lit(&v_opt_13, "size")? }))) {
                v_port_14 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
                v_t_16 = (adapters::lib_method("immutable.reduce", &[member_lit(&v_scope_1, "properties")?, proc_value(p_getFields_getFields_lambda_21_lambda_34, vec![v_options.clone()], ""), v_port_14.clone()], "properties.reduce")?);
            } else {
                v_t_16 = V::Null;
            }
            return Ok(obj_lit(vec![("kind", crate::lit!("properties")), ("additional", member_lit(&v_scope_1, "additionalProperties")?), ("schema", v_t_12.clone()), ("children", v_t_16.clone())]));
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
    let ao_undef = V::Undef;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_options = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_r_2: V = V::Undef;
    let mut v_resolvedSubSchema: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    if !(truthy(&(traced("CommonTypings_isSomeSchema", &[v_subSchema.clone()], p_CommonTypings_isSomeSchema)?))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("getFields_resolveSchema", &[v_subSchema.clone(), v_options.clone()], p_getFields_resolveSchema)?;
        if (kind_is(&v_r_2, "error")) {
            return Ok(v_r_2.clone());
        } else {
            v_resolvedSubSchema = v_r_2.clone();
            v_r_3 = traced("getFields_combineSchema", &[member_lit(&v_scope_1, "schema")?, v_resolvedSubSchema.clone(), V::Undef, V::Undef], p_getFields_combineSchema)?;
            let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_3.clone()).map(|_| V::Null)?;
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
    if truthy(&has_own(&v_app, &crate::lit!("getFields_defaultHoistKeywords_value"))?) {
        return Ok(property(&v_app, &crate::lit!("getFields_defaultHoistKeywords_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("getFields_defaultHoistKeywords_value"), arr(vec![crate::lit!("type"), crate::lit!("title"), crate::lit!("description"), crate::lit!("view"), crate::lit!("t")])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("getFields_defaultHoistKeywords_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_combineSchema_lambda_23 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:318#getFields_combineSchema_lambda_23
pub fn p_getFields_combineSchema_lambda_23(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_value: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_allOfPart = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_hoistKeywords = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_fallback = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_scope_2 = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_baseProperties: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_mergedProperties: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_baseItems: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_allOfPartItems: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_baseType: V = V::Undef;
    let mut v_subType: V = V::Undef;
    let mut v_t_29: V = V::Undef;
    let mut v_t_28: V = V::Undef;
    let mut v_baseTypes: V = V::Undef;
    let mut v_t_35: V = V::Undef;
    let mut v_t_34: V = V::Undef;
    let mut v_subTypes: V = V::Undef;
    let mut v_intersectedTypes: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_t_45: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_t_49: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_t_52: V = V::Undef;
    let mut v_port_53: V = V::Undef;
    let mut v_port_54: V = V::Undef;
    let mut v_existingValue: V = V::Undef;
    let mut v_t_60: V = V::Undef;
    let mut v_t_59: V = V::Undef;
    let mut v_port_61: V = V::Undef;
    let mut v_port_63: V = V::Undef;
    let mut v_t_67: V = V::Undef;
    let mut v_port_68: V = V::Undef;
    let mut v_port_69: V = V::Undef;
    let mut v_t_71: V = V::Undef;
    let mut v_port_72: V = V::Undef;
    let mut v_port_73: V = V::Undef;
    let mut v_port_75: V = V::Undef;
    let mut v_port_76: V = V::Undef;
    if (strict_eq(&v_key, &crate::lit!("properties"))) {
        v_baseProperties = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("properties")], "mergedSchema.get")?);
        v_t_4 = (adapters::port("immutable.Map.isMap", &[v_baseProperties.clone()], "Map.isMap")?);
        if (truthy(&v_t_4)) {
            v_t_4 = (adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?);
        }
        if (truthy(&v_t_4)) {
            v_mergedProperties = (adapters::lib_method("immutable.withMutations", &[v_baseProperties.clone(), proc_value(p_getFields_combineSchema_lambda_23_lambda_35, vec![v_value.clone(), v_key.clone(), v_allOfPart.clone()], "")], "baseProperties.withMutations")?);
            v_port_6 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("properties"), v_mergedProperties.clone()], "mergedSchema.set")?;
            let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_6.clone()).map(|_| V::Null)?;
        } else {
            if !(truthy(&(adapters::lib_method("immutable.has", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone()], "mergedSchema.has")?))) {
                v_port_8 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?;
                let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_8.clone()).map(|_| V::Null)?;
            } else {
                v_port_9 = adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?;
            }
        }
    } else if (strict_eq(&v_key, &crate::lit!("items"))) {
        v_baseItems = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("items")], "mergedSchema.get")?);
        v_t_13 = (adapters::port("immutable.Map.isMap", &[v_baseItems.clone()], "Map.isMap")?);
        if (truthy(&v_t_13)) {
            v_t_13 = (adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?);
        }
        if (truthy(&v_t_13)) {
            v_allOfPartItems = (adapters::lib_method("immutable.asMutable", &[(adapters::port("immutable.OrderedMap", &[], "OrderedMap")?)], "")?);
            v_port_16 = adapters::lib_method("immutable.forEach", &[v_value.clone(), proc_value(p_getFields_combineSchema_lambda_23_lambda_36, vec![v_baseItems.clone(), v_allOfPartItems.clone(), v_scope_2.clone()], "")], "value.forEach")?;
            if (truthy(&(adapters::port("immutable.size", &[v_allOfPartItems.clone()], "")?))) {
                v_port_18 = adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_allOfPartItems.clone()], "allOfPart.set")?;
            }
        } else {
            if !(truthy(&(adapters::lib_method("immutable.has", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone()], "mergedSchema.has")?))) {
                v_port_20 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?;
                let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_20.clone()).map(|_| V::Null)?;
            } else {
                v_port_21 = adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?;
            }
        }
    } else {
        if (truthy(&(adapters::lib_method("immutable.includes", &[v_hoistKeywords.clone(), v_key.clone()], "hoistKeywords.includes")?))) {
            if (strict_eq(&v_key, &crate::lit!("type"))) {
                v_baseType = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("type")], "mergedSchema.get")?);
                v_subType = v_value.clone();
                if (truthy(&(adapters::port("immutable.List.isList", &[v_baseType.clone()], "List.isList")?))) {
                    v_t_29 = (adapters::lib_method("immutable.toSet", &[v_baseType.clone()], "baseType.toSet")?);
                } else {
                    if (truthy(&v_baseType)) {
                        v_t_28 = (adapters::port("immutable.Set", &[arr(vec![v_baseType.clone()])], "Set")?);
                    } else {
                        v_t_28 = (adapters::port("immutable.Set", &[], "Set")?);
                    }
                    v_t_29 = v_t_28.clone();
                }
                v_baseTypes = v_t_29.clone();
                if (truthy(&(adapters::port("immutable.List.isList", &[v_subType.clone()], "List.isList")?))) {
                    v_t_35 = (adapters::lib_method("immutable.toSet", &[v_subType.clone()], "subType.toSet")?);
                } else {
                    if (truthy(&v_subType)) {
                        v_t_34 = (adapters::port("immutable.Set", &[arr(vec![v_subType.clone()])], "Set")?);
                    } else {
                        v_t_34 = (adapters::port("immutable.Set", &[], "Set")?);
                    }
                    v_t_35 = v_t_34.clone();
                }
                v_subTypes = v_t_35.clone();
                v_intersectedTypes = (adapters::lib_method("immutable.intersect", &[v_baseTypes.clone(), v_subTypes.clone()], "baseTypes.intersect")?);
                if (strict_eq(&(adapters::port("immutable.size", &[v_intersectedTypes.clone()], "")?), &n(1.0_f64))) {
                    v_port_38 = adapters::lib_method("immutable.first", &[v_intersectedTypes.clone()], "intersectedTypes.first")?;
                    v_port_39 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("type"), v_port_38.clone()], "mergedSchema.set")?;
                    let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_39.clone()).map(|_| V::Null)?;
                } else {
                    v_port_40 = adapters::port("immutable.size", &[v_intersectedTypes.clone()], "")?;
                    if (match (&v_port_40,) { (V::Num(scalar_0),) => ((*scalar_0) > 1.0_f64), _ => truthy(&compare("gt", &v_port_40, &n(1.0_f64))?) }) {
                        v_port_41 = adapters::lib_method("immutable.toList", &[v_intersectedTypes.clone()], "intersectedTypes.toList")?;
                        v_port_42 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("type"), v_port_41.clone()], "mergedSchema.set")?;
                        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_42.clone()).map(|_| V::Null)?;
                    } else {
                        v_t_45 = (adapters::lib_method("immutable.isEmpty", &[v_baseTypes.clone()], "baseTypes.isEmpty")?);
                        if (truthy(&v_t_45)) {
                            v_t_45 = not(&V::Bool(truthy(&(adapters::lib_method("immutable.isEmpty", &[v_subTypes.clone()], "subTypes.isEmpty")?))));
                        }
                        if (truthy(&v_t_45)) {
                            v_port_46 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("type"), v_subType.clone()], "mergedSchema.set")?;
                            let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_46.clone()).map(|_| V::Null)?;
                        } else {
                            v_t_49 = not(&V::Bool(truthy(&(adapters::lib_method("immutable.isEmpty", &[v_baseTypes.clone()], "baseTypes.isEmpty")?))));
                            if truthy(&v_t_49) {
                                v_t_49 = (adapters::lib_method("immutable.isEmpty", &[v_subTypes.clone()], "subTypes.isEmpty")?);
                            }
                            if (truthy(&v_t_49)) {
                            } else {
                                v_port_50 = adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?;
                            }
                        }
                    }
                }
            } else if ((strict_eq(&v_key, &crate::lit!("title"))) || (strict_eq(&v_key, &crate::lit!("description")))) {
                v_t_52 = not(&V::Bool(truthy(&v_fallback)));
                if truthy(&not(&v_t_52)) {
                    v_t_52 = not(&V::Bool(truthy(&(adapters::lib_method("immutable.has", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone()], "mergedSchema.has")?))));
                }
                if (truthy(&v_t_52)) {
                    v_port_53 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?;
                    let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_53.clone()).map(|_| V::Null)?;
                } else {
                    v_port_54 = adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?;
                }
            } else if truthy(&{ let t = V::Bool(strict_eq(&v_key, &crate::lit!("t"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("view"))) } }) {
                v_existingValue = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone()], "mergedSchema.get")?);
                if (truthy(&v_fallback)) {
                    if (truthy(&(adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?))) {
                        if matches!(v_existingValue, V::Undef) {
                            v_t_60 = v_value.clone();
                        } else {
                            if (truthy(&(adapters::port("immutable.Map.isMap", &[v_existingValue.clone()], "Map.isMap")?))) {
                                v_t_59 = (adapters::lib_method("immutable.mergeDeep", &[v_value.clone(), v_existingValue.clone()], "value.mergeDeep")?);
                            } else {
                                v_t_59 = v_existingValue.clone();
                            }
                            v_t_60 = v_t_59.clone();
                        }
                        v_port_61 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_t_60.clone()], "mergedSchema.set")?;
                        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_61.clone()).map(|_| V::Null)?;
                    } else {
                        if !(truthy(&(adapters::lib_method("immutable.has", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone()], "mergedSchema.has")?))) {
                            v_port_63 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?;
                            let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_63.clone()).map(|_| V::Null)?;
                        }
                    }
                } else {
                    if (truthy(&(adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?))) {
                        if (truthy(&(adapters::port("immutable.Map.isMap", &[v_existingValue.clone()], "Map.isMap")?))) {
                            v_t_67 = (adapters::lib_method("immutable.mergeDeep", &[v_existingValue.clone(), v_value.clone()], "existingValue.mergeDeep")?);
                        } else {
                            v_t_67 = v_value.clone();
                        }
                        v_port_68 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_t_67.clone()], "mergedSchema.set")?;
                        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_68.clone()).map(|_| V::Null)?;
                    } else {
                        v_port_69 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?;
                        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_69.clone()).map(|_| V::Null)?;
                    }
                }
            } else {
                v_t_71 = not(&V::Bool(truthy(&v_fallback)));
                if truthy(&not(&v_t_71)) {
                    v_t_71 = not(&V::Bool(truthy(&(adapters::lib_method("immutable.has", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone()], "mergedSchema.has")?))));
                }
                if (truthy(&v_t_71)) {
                    v_port_72 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?;
                    let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_72.clone()).map(|_| V::Null)?;
                } else {
                    v_port_73 = adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?;
                }
            }
        } else {
            if !(truthy(&(adapters::lib_method("immutable.has", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone()], "mergedSchema.has")?))) {
                v_port_75 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?;
                let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_75.clone()).map(|_| V::Null)?;
            } else {
                v_port_76 = adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?;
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
    let mut v_port_2: V = V::Undef;
    if matches!(v_allOf, V::Undef) {
        v_allOf = (adapters::port("immutable.List", &[], "List")?);
    }
    v_port_2 = adapters::lib_method("immutable.asImmutable", &[v_allOfPart.clone()], "allOfPart.asImmutable")?;
    return Ok((adapters::lib_method("immutable.push", &[v_allOf.clone(), v_port_2.clone()], "allOf.push")?));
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
    return Ok(member_lit(&v_scope_1, "refBranch")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// beautify_beauty_lambda_27 (packages/ui-schema/src/Utils/beautify/beautify.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/beautify/beautify.ts:52#beautify_beauty_lambda_27
pub fn p_beautify_beauty_lambda_27(bound: &[V], args: &[V]) -> R {
    let v_s = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&(upper(&substring(v_s, &add(&n(0.0_f64), &n(1.0_f64))?, &n(1.0_f64))?)?), &(method_call(v_s, &crate::lit!("slice"), &[n(1.0_f64)], false, false, "s.slice")?))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// mergeSchema_mergeSchema_lambda_14_lambda_28 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/mergeSchema/mergeSchema.ts:22#mergeSchema_mergeSchema_lambda_14_lambda_28
pub fn p_mergeSchema_mergeSchema_lambda_14_lambda_28(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_prop: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_aProperties = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_aProperty: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    v_aProperty = (adapters::lib_method("immutable.get", &[v_aProperties.clone(), v_key.clone()], "aProperties.get")?);
    v_t_4 = (adapters::port("immutable.Map.isMap", &[v_aProperty.clone()], "Map.isMap")?);
    if (truthy(&v_t_4)) {
        v_t_4 = (adapters::port("immutable.Map.isMap", &[v_prop.clone()], "Map.isMap")?);
    }
    if (truthy(&v_t_4)) {
        return Ok((traced("mergeSchema_mergeSchema", &[v_aProperty.clone(), v_prop.clone()], p_mergeSchema_mergeSchema)?));
    } else {
        return Ok(v_prop.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// makeBranch (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:14#makeBranch
pub fn p_walkBranch_makeBranch(bound: &[V], args: &[V]) -> R {
    let v_ancestor = args.get(0).unwrap_or(&V::Undef);
    let v_nestedLocKey = args.get(1).unwrap_or(&V::Undef);
    let v_nestedInstanceLocation = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_port_1 = adapters::loop_port("items", &[member(v_ancestor, &crate::lit!("location"))?], "ancestor.location")?;
    v_port_2 = adapters::loop_port("items", &[member(v_ancestor, &crate::lit!("instanceLocation"))?], "ancestor.instanceLocation")?;
    v_port_3 = adapters::loop_port("items", &[(*v_nestedInstanceLocation).clone()], "nestedInstanceLocation")?;
    return Ok(obj_lit(vec![("ancestor", proc_value(p_walkBranch_makeBranch_lambda_37, vec![(*v_ancestor).clone()], "ancestor")), ("dialect", member(v_ancestor, &crate::lit!("dialect"))?), ("location", concat_then(&[v_port_1.clone()], vec![(*v_nestedLocKey).clone()])), ("instanceLocation", concatenate(&[v_port_2.clone(), v_port_3.clone()])), ("root", member(v_ancestor, &crate::lit!("root"))?)]));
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
    let ao_undef = V::Undef;
    let v_acc: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_schema: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let mut v_options = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?;
    if (kind_is(&v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok((adapters::lib_method("immutable.set", &[v_acc.clone(), v_i.clone(), v_r_1.clone()], "acc.set")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_20_lambda_31 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:132#getFields_getFields_lambda_20_lambda_31
pub fn p_getFields_getFields_lambda_20_lambda_31(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_acc: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_schema: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let mut v_options = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?;
    if (kind_is(&v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok((adapters::lib_method("immutable.set", &[v_acc.clone(), v_key.clone(), v_r_1.clone()], "acc.set")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_20_lambda_32 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:151#getFields_getFields_lambda_20_lambda_32
pub fn p_getFields_getFields_lambda_20_lambda_32(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_acc: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_schema: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let mut v_options = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?;
    if (kind_is(&v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok((adapters::lib_method("immutable.set", &[v_acc.clone(), v_key.clone(), v_r_1.clone()], "acc.set")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_21_lambda_33 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:207#getFields_getFields_lambda_21_lambda_33
pub fn p_getFields_getFields_lambda_21_lambda_33(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_acc: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_schema: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let mut v_options = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?;
    if (kind_is(&v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok((adapters::lib_method("immutable.set", &[v_acc.clone(), v_i.clone(), v_r_1.clone()], "acc.set")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_21_lambda_34 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:222#getFields_getFields_lambda_21_lambda_34
pub fn p_getFields_getFields_lambda_21_lambda_34(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_acc: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_schema: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let mut v_options = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?;
    if (kind_is(&v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok((adapters::lib_method("immutable.set", &[v_acc.clone(), v_key.clone(), v_r_1.clone()], "acc.set")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_combineSchema_lambda_23_lambda_35 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:327#getFields_combineSchema_lambda_23_lambda_35
pub fn p_getFields_combineSchema_lambda_23_lambda_35(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_mutableProperties: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_key = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_allOfPart = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::lib_method("immutable.forEach", &[v_value.clone(), proc_value(p_getFields_combineSchema_lambda_23_lambda_35_lambda_38, vec![v_mutableProperties.clone(), v_key.clone(), v_allOfPart.clone()], "")], "value.forEach")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_combineSchema_lambda_23_lambda_36 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:364#getFields_combineSchema_lambda_23_lambda_36
pub fn p_getFields_combineSchema_lambda_23_lambda_36(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_subValue: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_subKeyword: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_baseItems = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_allOfPartItems = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_scope_2 = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    if !(truthy(&(adapters::lib_method("immutable.has", &[v_baseItems.clone(), v_subKeyword.clone()], "baseItems.has")?))) {
        v_port_2 = adapters::lib_method("immutable.setIn", &[member_lit(&v_scope_2, "mergedSchema")?, arr(vec![crate::lit!("items"), v_subKeyword.clone()]), v_subValue.clone()], "mergedSchema.setIn")?;
        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_2.clone()).map(|_| V::Null)?;
    } else {
        v_port_3 = adapters::lib_method("immutable.set", &[v_allOfPartItems.clone(), v_subKeyword.clone(), v_subValue.clone()], "allOfPartItems.set")?;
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
    let ao_undef = V::Undef;
    let v_propValue: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_propKey: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_mutableProperties = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_key = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_allOfPart = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_existingProp: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    if !(truthy(&(adapters::port("immutable.Map.isMap", &[v_propValue.clone()], "Map.isMap")?))) {
        return Ok(V::Undef);
    } else {
        v_existingProp = (adapters::lib_method("immutable.get", &[v_mutableProperties.clone(), v_propKey.clone()], "mutableProperties.get")?);
        v_t_4 = not(&V::Bool(truthy(&v_existingProp)));
        if truthy(&not(&v_t_4)) {
            v_t_4 = not(&V::Bool(truthy(&(adapters::port("immutable.Map.isMap", &[v_existingProp.clone()], "Map.isMap")?))));
        }
        if (truthy(&v_t_4)) {
            v_port_5 = adapters::lib_method("immutable.set", &[v_mutableProperties.clone(), v_propKey.clone(), v_propValue.clone()], "mutableProperties.set")?;
        } else {
            if !(truthy(&(adapters::lib_method("immutable.some", &[(adapters::lib_method("immutable.keySeq", &[v_propValue.clone()], "propValue.keySeq")?), proc_value(p_getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_39, vec![v_existingProp.clone()], "")], "")?))) {
                v_port_8 = adapters::lib_method("immutable.merge", &[v_existingProp.clone(), v_propValue.clone()], "existingProp.merge")?;
                v_port_9 = adapters::lib_method("immutable.set", &[v_mutableProperties.clone(), v_propKey.clone(), v_port_8.clone()], "mutableProperties.set")?;
            } else {
                v_port_10 = adapters::lib_method("immutable.update", &[v_allOfPart.clone(), crate::lit!("properties"), proc_value(p_getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_40, vec![v_propKey.clone(), v_propValue.clone()], "")], "allOfPart.update")?;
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
    let ao_undef = V::Undef;
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_existingProp = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok((adapters::lib_method("immutable.has", &[v_existingProp.clone(), v_key.clone()], "existingProp.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_40 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:345#getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_40
pub fn p_getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_40(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_properties: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_propKey = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_propValue = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_t_3: V = V::Undef;
    if (truthy(&(adapters::port("immutable.Map.isMap", &[v_properties.clone()], "Map.isMap")?))) {
        v_t_3 = v_properties.clone();
    } else {
        v_t_3 = (adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
    }
    return Ok((adapters::lib_method("immutable.set", &[v_t_3.clone(), v_propKey.clone(), v_propValue.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_findBranch_lambda_43 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:52#SchemaResource_findBranch_lambda_43
pub fn p_SchemaResource_findBranch_lambda_43(bound: &[V], args: &[V]) -> R {
    let v_branch = args.get(0).unwrap_or(&V::Undef);
    let v_key = args.get(1).unwrap_or(&V::Undef);
    let mut v_b: V = V::Undef;
    v_b = (*v_branch).clone();
    if (!(type_is(&v_b, "object")) || !(truthy(&(if ((strict_eq(&v_b, &V::Null)) || matches!(v_b, V::Undef)) { V::Undef } else { member_lit(&v_b, "children")? })))) {
        return Ok(V::Undef);
    } else {
        return Ok((method_call(&member_lit(&v_b, "children")?, &crate::lit!("get"), &[(*v_key).clone()], false, false, "b.children.get")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_44 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:92#SchemaResource_resourceFromSchema_lambda_44
pub fn p_SchemaResource_resourceFromSchema_lambda_44(bound: &[V], args: &[V]) -> R {
    let v_rootSchema = args.get(0).unwrap_or(&V::Undef);
    return Ok((*v_rootSchema).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_45 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:97#SchemaResource_resourceFromSchema_lambda_45
pub fn p_SchemaResource_resourceFromSchema_lambda_45(bound: &[V], args: &[V]) -> R {
    let v_scope_1 = args.get(0).unwrap_or(&V::Undef);
    return Ok(member(v_scope_1, &crate::lit!("schemaBranch"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_46 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:107#SchemaResource_resourceFromSchema_lambda_46
pub fn p_SchemaResource_resourceFromSchema_lambda_46(bound: &[V], args: &[V]) -> R {
    let v_canonical = args.get(0).unwrap_or(&V::Undef);
    let v_context = args.get(1).unwrap_or(&V::Undef);
    let v_scope_1 = args.get(2).unwrap_or(&V::Undef);
    let mut v_opt_2: V = V::Undef;
    if truthy(&has_property(&member_lit(&member(v_scope_1, &crate::lit!("resource"))?, "schemas")?, v_canonical)?) {
        return Ok(member(&member_lit(&member(v_scope_1, &crate::lit!("resource"))?, "schemas")?, v_canonical)?);
    } else {
        if ((truthy(&(member(v_context, &crate::lit!("resources"))?))) && truthy(&has_property(&member(v_context, &crate::lit!("resources"))?, v_canonical)?)) {
            v_opt_2 = member(&member(v_context, &crate::lit!("resources"))?, v_canonical)?;
            return Ok((if ((strict_eq(&v_opt_2, &V::Null)) || matches!(v_opt_2, V::Undef)) { V::Undef } else { member_lit(&v_opt_2, "branch")? }));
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
    let v_canonicalRef = args.get(0).unwrap_or(&V::Undef);
    let v_getSchema = args.get(1).unwrap_or(&V::Undef);
    let v_scope_1 = args.get(2).unwrap_or(&V::Undef);
    let mut v_refBranch_1: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_baseBranch: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    v_refBranch_1 = (call_text(v_getSchema, &[(*v_canonicalRef).clone()], "getSchema")?);
    if !(truthy(&v_refBranch_1)) {
        v_r_3 = traced("Canonical_getBaseUrl", &[(*v_canonicalRef).clone()], p_Canonical_getBaseUrl)?;
        v_baseBranch = (call_text(v_getSchema, &[((if (truthy(&v_r_3)) { v_r_3.clone() } else { crate::lit!("#") }))], "getSchema")?);
        if (truthy(&v_baseBranch)) {
            v_t_5 = (if ((strict_eq(&split(v_canonicalRef, &crate::lit!("#"))?, &V::Null)) || matches!(split(v_canonicalRef, &crate::lit!("#"))?, V::Undef)) { V::Undef } else { (if ((strict_eq(&member(&split(v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, &V::Null)) || matches!(member(&split(v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, V::Undef)) { V::Undef } else { member(&split(&member(&split(v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, &crate::lit!("\\?"))?, &n(0.0_f64))? }) });
            v_refBranch_1 = (traced("SchemaResource_findBranch", &[((if (truthy(&v_t_5)) { v_t_5.clone() } else { crate::lit!("") })), v_baseBranch.clone()], p_SchemaResource_findBranch)?);
        }
    }
    return Ok(v_refBranch_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_48 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:149#SchemaResource_resourceFromSchema_lambda_48
pub fn p_SchemaResource_resourceFromSchema_lambda_48(bound: &[V], args: &[V]) -> R {
    let v_locBranch = args.get(0).unwrap_or(&V::Undef);
    let v_open = args.get(1).unwrap_or(&V::Undef);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(v_open, &crate::lit!("push"), &[(*v_locBranch).clone()], false, false, "open.push")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_49 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:152#SchemaResource_resourceFromSchema_lambda_49
pub fn p_SchemaResource_resourceFromSchema_lambda_49(bound: &[V], args: &[V]) -> R {
    let v_canonicalRef = args.get(0).unwrap_or(&V::Undef);
    let v_currentBranch = args.get(1).unwrap_or(&V::Undef);
    let v_refs = args.get(2).unwrap_or(&V::Undef);
    let mut v_reverseKeys: V = V::Undef;
    let mut v_keys: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_selfBranch: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_opt_12: V = V::Undef;
    let mut v_ancestorSchema: V = V::Undef;
    let mut v_opt_14: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_was_15: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    v_reverseKeys = (method_call(&(method_call(&member(v_currentBranch, &crate::lit!("location"))?, &crate::lit!("slice"), &[], false, false, "currentBranch.location.slice")?), &crate::lit!("reverse"), &[], false, false, "")?);
    v_keys = arr(vec![]);
    if ((strict_eq(&member(v_currentBranch, &crate::lit!("ancestor"))?, &V::Null)) || matches!(member(v_currentBranch, &crate::lit!("ancestor"))?, V::Undef)) {
        v_called_3 = V::Undef;
    } else {
        v_called_3 = method_call(v_currentBranch, &crate::lit!("ancestor"), &[], false, true, "currentBranch.ancestor")?;
    }
    v_selfBranch = v_called_3.clone();
    let mut ao_it_port_4 = adapters::for_of(&[v_reverseKeys.clone()], "reverseKeys")?;
    while let Some(ao_x) = ao_it_port_4.next_value()? {
        v_called_6 = method_call(&v_keys, &crate::lit!("push"), &[(ao_x)], false, false, "keys.push")?;
        if (strict_eq(&(if ((strict_eq(&v_selfBranch, &V::Null)) || matches!(v_selfBranch, V::Undef)) { V::Undef } else { member_lit(&v_selfBranch, "type")? }), &crate::lit!("schema"))) {
            if ((strict_eq(&member_lit(&v_selfBranch, "value")?, &V::Null)) || matches!(member_lit(&v_selfBranch, "value")?, V::Undef)) {
                v_called_7 = V::Undef;
            } else {
                v_called_7 = method_call(&v_selfBranch, &crate::lit!("value"), &[], false, true, "selfBranch.value")?;
            }
            if ((strict_eq(&v_called_7, &V::Null)) || matches!(v_called_7, V::Undef)) {
                v_opt_12 = V::Undef;
            } else {
                v_opt_12 = (method_call(&v_called_7, &crate::lit!("setIn"), &[concat_then(&[(adapters::loop_port("items", &[(or_not_iterable(method_call(&(method_call(&v_keys, &crate::lit!("slice"), &[], false, false, "keys.slice")?), &crate::lit!("reverse"), &[], false, false, ""))?)], "")?)], vec![crate::lit!("$ref")]), (*v_canonicalRef).clone()], true, false, "")?);
            }
            v_ancestorSchema = v_opt_12.clone();
            if (truthy(&v_ancestorSchema)) {
                let _ = put(&v_selfBranch, &crate::lit!("value"), proc_value(p_SchemaResource_resourceFromSchema_lambda_49_lambda_73, vec![v_ancestorSchema.clone()], "")).map(|_| V::Null)?;
            }
        }
        if ((strict_eq(&v_selfBranch, &V::Null)) || matches!(v_selfBranch, V::Undef)) {
            v_opt_14 = V::Undef;
        } else {
            if ((strict_eq(&member_lit(&v_selfBranch, "ancestor")?, &V::Null)) || matches!(member_lit(&v_selfBranch, "ancestor")?, V::Undef)) {
                v_called_13 = V::Undef;
            } else {
                v_called_13 = method_call(&v_selfBranch, &crate::lit!("ancestor"), &[], true, true, "selfBranch?.ancestor")?;
            }
            v_opt_14 = v_called_13.clone();
        }
        v_selfBranch = v_opt_14.clone();
        continue;
    }
    v_was_15 = member(v_refs, v_canonicalRef)?;
    if !(truthy(&v_was_15)) {
        v_was_15 = arr(vec![]);
        let _ = put(v_refs, v_canonicalRef, v_was_15.clone()).map(|_| V::Null)?;
    }
    v_called_16 = method_call(&member(v_refs, v_canonicalRef)?, &crate::lit!("push"), &[(*v_currentBranch).clone()], false, false, "")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_50 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:193#SchemaResource_resourceFromSchema_lambda_50
pub fn p_SchemaResource_resourceFromSchema_lambda_50(bound: &[V], args: &[V]) -> R {
    let v_dependentBranch = args.get(0).unwrap_or(&V::Undef);
    let v_canonicalRef = args.get(1).unwrap_or(&V::Undef);
    let v_scope_1 = args.get(2).unwrap_or(&V::Undef);
    let mut v_called_1: V = V::Undef;
    let _ = put(v_dependentBranch, &crate::lit!("reference"), proc_value(p_SchemaResource_resourceFromSchema_lambda_50_lambda_74, vec![(*v_scope_1).clone()], "")).map(|_| V::Null)?;
    v_called_1 = method_call(&member(&member_lit(&member(v_scope_1, &crate::lit!("resource"))?, "refs")?, v_canonicalRef)?, &crate::lit!("push"), &[(*v_dependentBranch).clone()], false, false, "")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_walkBranch_lambda_70 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:140#walkBranch_walkBranch_lambda_70
pub fn p_walkBranch_walkBranch_lambda_70(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_canonicalRef = args.get(1).unwrap_or(&V::Undef);
    return Ok((adapters::lib_method("immutable.set", &[(*v_schema).clone(), crate::lit!("$ref"), (*v_canonicalRef).clone()], "schema.set")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_walkBranch_lambda_71 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:222#walkBranch_walkBranch_lambda_71
pub fn p_walkBranch_walkBranch_lambda_71(bound: &[V], args: &[V]) -> R {
    let v_keyword = args.get(0).unwrap_or(&V::Undef);
    let v_schema = args.get(1).unwrap_or(&V::Undef);
    let v_branch = args.get(2).unwrap_or(&V::Undef);
    let v_context = args.get(3).unwrap_or(&V::Undef);
    let v_onSchema = args.get(4).unwrap_or(&V::Undef);
    let mut v_collectionBranch: V = V::Undef;
    let mut v_was_3: V = V::Undef;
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
    let mut v_called_18: V = V::Undef;
    if (truthy(&(adapters::lib_method("immutable.get", &[(*v_schema).clone(), (*v_keyword).clone()], "schema.get")?))) {
        v_collectionBranch = (p_walkBranch_addBranch(&[], &[(*v_branch).clone(), (*v_keyword).clone(), arr(vec![])])?);
        v_was_3 = member_lit(&v_collectionBranch, "children")?;
        if !(truthy(&v_was_3)) {
            v_was_3 = (adapters::port("js.new.Map", &[], "")?);
            let _ = put(&v_collectionBranch, &crate::lit!("children"), v_was_3.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_7 = adapters::for_of(&[(or_not_iterable(adapters::lib_method("immutable.entries", &[(adapters::lib_method("immutable.get", &[(*v_schema).clone(), (*v_keyword).clone()], "schema.get")?)], ""))?)], "")?;
        while let Some(ao_x) = ao_it_port_7.next_value()? {
            v_port_10 = adapters::loop_port("iterator", &[(ao_x)], "")?;
            v_done_11 = V::Bool(false);
            v_part_12 = V::Undef;
            if truthy(&not(&v_done_11)) {
                v_port_13 = adapters::loop_port("next", &[v_port_10.clone()], "")?;
                if truthy(&member_lit(&v_port_13, "done")?) {
                    v_done_11 = V::Bool(true);
                } else {
                    v_part_12 = member_lit(&v_port_13, "value")?;
                }
            }
            v_nestedKey = v_part_12.clone();
            v_part_14 = V::Undef;
            if truthy(&not(&v_done_11)) {
                v_port_15 = adapters::loop_port("next", &[v_port_10.clone()], "")?;
                if truthy(&member_lit(&v_port_15, "done")?) {
                    v_done_11 = V::Bool(true);
                } else {
                    v_part_14 = member_lit(&v_port_15, "value")?;
                }
            }
            v_nestedSchema = v_part_14.clone();
            if truthy(&not(&v_done_11)) {
                v_port_16 = adapters::port("js.iteratorClose", &[v_port_10.clone()], "")?;
            }
            v_r_17 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(v_branch, &crate::lit!("canonical"))?, v_nestedKey.clone(), arr(vec![]), v_nestedSchema.clone(), (*v_context).clone()])?;
            if (kind_is(&v_r_17, "error")) {
            } else {
                v_called_18 = call_text(v_onSchema, &[(v_r_17.clone())], "onSchema")?;
                continue;
            }
            return Ok(v_r_17.clone());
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
    let v_keyword = args.get(0).unwrap_or(&V::Undef);
    let v_schema = args.get(1).unwrap_or(&V::Undef);
    let v_branch = args.get(2).unwrap_or(&V::Undef);
    let v_context = args.get(3).unwrap_or(&V::Undef);
    let v_onSchema = args.get(4).unwrap_or(&V::Undef);
    let mut v_keywordSchema: V = V::Undef;
    let mut v_was_2: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    v_keywordSchema = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), (*v_keyword).clone()], "schema.get")?);
    if ((truthy(&v_keywordSchema)) && (type_is(&v_keywordSchema, "object"))) {
        v_was_2 = member(v_branch, &crate::lit!("children"))?;
        if !(truthy(&v_was_2)) {
            v_was_2 = (adapters::port("js.new.Map", &[], "")?);
            let _ = put(v_branch, &crate::lit!("children"), v_was_2.clone()).map(|_| V::Null)?;
        }
        v_r_4 = p_walkBranch_addSchemaBranch(&[], &[(*v_branch).clone(), member(v_branch, &crate::lit!("canonical"))?, (*v_keyword).clone(), arr(vec![]), v_keywordSchema.clone(), (*v_context).clone()])?;
        if (kind_is(&v_r_4, "error")) {
            return Ok(v_r_4.clone());
        } else {
            v_called_5 = call_text(v_onSchema, &[(v_r_4.clone())], "onSchema")?;
        }
    }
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
    return Ok(member_lit(&v_scope_1, "refBranch")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_addSchemaBranch_lambda_78 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:49#walkBranch_addSchemaBranch_lambda_78
pub fn p_walkBranch_addSchemaBranch_lambda_78(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    return Ok((*v_schema).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_makeBranch_lambda_80 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:20#walkBranch_makeBranch_lambda_80
pub fn p_walkBranch_makeBranch_lambda_80(bound: &[V], args: &[V]) -> R {
    let v_ancestor = args.get(0).unwrap_or(&V::Undef);
    return Ok((*v_ancestor).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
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
        "SchemaResource_findBranch_lambda_43" => Some((p_SchemaResource_findBranch_lambda_43 as ProcFn, &["branch", "key"])),
        "SchemaResource_resourceFromSchema_lambda_44" => Some((p_SchemaResource_resourceFromSchema_lambda_44 as ProcFn, &["rootSchema"])),
        "SchemaResource_resourceFromSchema_lambda_45" => Some((p_SchemaResource_resourceFromSchema_lambda_45 as ProcFn, &["scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_46" => Some((p_SchemaResource_resourceFromSchema_lambda_46 as ProcFn, &["canonical", "context", "scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_47" => Some((p_SchemaResource_resourceFromSchema_lambda_47 as ProcFn, &["canonicalRef", "getSchema", "scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_48" => Some((p_SchemaResource_resourceFromSchema_lambda_48 as ProcFn, &["locBranch", "open"])),
        "SchemaResource_resourceFromSchema_lambda_49" => Some((p_SchemaResource_resourceFromSchema_lambda_49 as ProcFn, &["canonicalRef", "currentBranch", "refs"])),
        "SchemaResource_resourceFromSchema_lambda_50" => Some((p_SchemaResource_resourceFromSchema_lambda_50 as ProcFn, &["dependentBranch", "canonicalRef", "scope_1"])),
        "walkBranch_walkBranch_lambda_70" => Some((p_walkBranch_walkBranch_lambda_70 as ProcFn, &["schema", "canonicalRef"])),
        "walkBranch_walkBranch_lambda_71" => Some((p_walkBranch_walkBranch_lambda_71 as ProcFn, &["keyword", "schema", "branch", "context", "onSchema"])),
        "walkBranch_walkBranch_lambda_72" => Some((p_walkBranch_walkBranch_lambda_72 as ProcFn, &["keyword", "schema", "branch", "context", "onSchema"])),
        "SchemaResource_resourceFromSchema_lambda_49_lambda_73" => Some((p_SchemaResource_resourceFromSchema_lambda_49_lambda_73 as ProcFn, &["ancestorSchema"])),
        "SchemaResource_resourceFromSchema_lambda_50_lambda_74" => Some((p_SchemaResource_resourceFromSchema_lambda_50_lambda_74 as ProcFn, &["scope_1"])),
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
        "ErrorNoWidgetMatches_ErrorNoWidgetMatches" => Some(class_ErrorNoWidgetMatches_ErrorNoWidgetMatches()),
        "ValidatorOutput_ValidatorOutput" => Some(class_ValidatorOutput_ValidatorOutput()),
        _ => None,
    }
}
