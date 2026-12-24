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
        "SchemaResource_resourceFromSchema_lambda_49_lambda_73" => Some((p_SchemaResource_resourceFromSchema_lambda_49_lambda_73 as ProcFn, &["ancestorSchema"])),
        "SchemaResource_resourceFromSchema_lambda_50_lambda_74" => Some((p_SchemaResource_resourceFromSchema_lambda_50_lambda_74 as ProcFn, &["scope_1"])),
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
