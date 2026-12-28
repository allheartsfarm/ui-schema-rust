//! The original's test helpers (`packages/ds-material/tests/MockSchemaProvider.mock.tsx#MockSchemaMetaProvider`), translated by the pipeline
//! from their own read, for this crate's translated tests. Generated: do not edit by hand.
// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-test-helpers@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces, unused_imports)]
use ui_schema_rust_ds_material::rt::*;
use ui_schema_rust_ds_material::adapters;
use ui_schema_rust_ds_material::model::*;
use ui_schema_rust::model::*;
use ui_schema_rust_engine::model::*;
use ui_schema_rust_json_schema::model::*;

/// MockWidgets (made once)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:19#MockWidgets (made once)
pub fn p_MockSchemaProvider_MockWidgets_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_ds_material::lit!("MockSchemaProvider_MockWidgets_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_ds_material::lit!("MockSchemaProvider_MockWidgets_value"))?);
    } else {
        let _ = put(&v_app, &ui_schema_rust_ds_material::lit!("MockSchemaProvider_MockWidgets_value"), obj(vec![("ErrorFallback", export_value(p_MockSchemaProvider_MockWidgets_value_lambda_1, "ErrorFallback", "MockSchemaProvider_MockWidgets_value_lambda_1")), ("GroupRenderer", export_value(p_MockSchemaProvider_MockWidgets_value_lambda_2, "GroupRenderer", "MockSchemaProvider_MockWidgets_value_lambda_2")), ("widgetPlugins", arr(vec![])), ("WidgetRenderer", declared_value(export_value(p_WidgetRenderer_WidgetRenderer, "WidgetRenderer", "WidgetRenderer_WidgetRenderer"), p_WidgetRenderer_WidgetRenderer as ProcFn)), ("widgets", obj(vec![]))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_ds_material::lit!("MockSchemaProvider_MockWidgets_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MockSchema (made once)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:29#MockSchema (made once)
pub fn p_MockSchemaProvider_MockSchema_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_ds_material::lit!("MockSchemaProvider_MockSchema_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_ds_material::lit!("MockSchemaProvider_MockSchema_value"))?);
    } else {
        v_r_1 = p_createMap_createOrderedMap(&[], &[obj(vec![("type", ui_schema_rust_ds_material::lit!("object"))])])?;
        let _ = put(&v_app, &ui_schema_rust_ds_material::lit!("MockSchemaProvider_MockSchema_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_ds_material::lit!("MockSchemaProvider_MockSchema_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MockSchemaProvider (packages/ao-test-helpers/src/ds-material/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:35#MockSchemaProvider
pub fn p_MockSchemaProvider_MockSchemaProvider(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_t: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_widgets: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_done_7: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_store: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_setStore: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_value_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &ui_schema_rust_ds_material::lit!("t"), &V::Null)?;
    v_part_2 = member(v_arg_0, &ui_schema_rust_ds_material::lit!("t"))?;
    v_t = v_part_2.clone();
    v_part_3 = member(v_arg_0, &ui_schema_rust_ds_material::lit!("widgets"))?;
    v_widgets = v_part_3.clone();
    v_part_4 = member(v_arg_0, &ui_schema_rust_ds_material::lit!("schema"))?;
    v_schema = v_part_4.clone();
    v_port_5 = or_not_iterable(adapters::port("react.useState", &[proc_value(p_MockSchemaProvider_MockSchemaProvider_lambda_3, vec![v_schema.clone()], "")], "React.useState"))?;
    v_port_6 = adapters::port("js.iterator", &[v_port_5.clone()], "")?;
    v_done_7 = V::Bool(false);
    v_part_8 = V::Undef;
    if truthy(&not(&v_done_7)) {
        v_port_9 = adapters::port("js.next", &[v_port_6.clone()], "")?;
        if truthy(&member(&v_port_9, &ui_schema_rust_ds_material::lit!("done"))?) {
            v_done_7 = V::Bool(true);
        } else {
            v_part_8 = member(&v_port_9, &ui_schema_rust_ds_material::lit!("value"))?;
        }
    }
    v_store = v_part_8.clone();
    v_part_10 = V::Undef;
    if truthy(&not(&v_done_7)) {
        v_port_11 = adapters::port("js.next", &[v_port_6.clone()], "")?;
        if truthy(&member(&v_port_11, &ui_schema_rust_ds_material::lit!("done"))?) {
            v_done_7 = V::Bool(true);
        } else {
            v_part_10 = member(&v_port_11, &ui_schema_rust_ds_material::lit!("value"))?;
        }
    }
    v_setStore = v_part_10.clone();
    if truthy(&not(&v_done_7)) {
        v_port_12 = adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?;
    }
    v_port_13 = adapters::port("react.useCallback", &[proc_value(p_MockSchemaProvider_MockSchemaProvider_lambda_4, vec![v_setStore.clone()], ""), arr(vec![v_setStore.clone()])], "React.useCallback")?;
    v_onChange = v_port_13.clone();
    v_value_14 = p_MockSchemaProvider_validate_value(&[], &[])?;
    v_port_15 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("isRoot", V::Bool(true)), ("schema", v_schema.clone())])], "")?;
    v_port_16 = adapters::port("framework.element", &[declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn), obj(vec![("store", v_store.clone()), ("onChange", v_onChange.clone())]), v_port_15.clone()], "")?;
    v_port_17 = adapters::port("framework.element", &[declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), obj(vec![("binding", v_widgets.clone()), ("t", (if truthy(&V::Bool(truthy(&v_t))) { v_t.clone() } else { declared_value(proc_value(p_TranslatorRelative_translatorRelative, vec![], "translatorRelative"), p_TranslatorRelative_translatorRelative as ProcFn) })), ("validate", v_value_14.clone())]), v_port_16.clone()], "")?;
    return Ok(v_port_17.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MockSchemaMetaProvider (packages/ao-test-helpers/src/ds-material/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:63#MockSchemaMetaProvider
pub fn p_MockSchemaProvider_MockSchemaMetaProvider(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_t: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_widgets: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &ui_schema_rust_ds_material::lit!("t"), &V::Null)?;
    v_part_2 = member(v_arg_0, &ui_schema_rust_ds_material::lit!("t"))?;
    v_t = v_part_2.clone();
    v_part_3 = member(v_arg_0, &ui_schema_rust_ds_material::lit!("widgets"))?;
    v_widgets = v_part_3.clone();
    v_part_4 = member(v_arg_0, &ui_schema_rust_ds_material::lit!("children"))?;
    v_children = v_part_4.clone();
    v_value_5 = p_MockSchemaProvider_validate_value(&[], &[])?;
    v_port_6 = adapters::port("framework.element", &[declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), obj(vec![("binding", v_widgets.clone()), ("t", (if truthy(&V::Bool(truthy(&v_t))) { v_t.clone() } else { declared_value(proc_value(p_TranslatorRelative_translatorRelative, vec![], "translatorRelative"), p_TranslatorRelative_translatorRelative as ProcFn) })), ("validate", v_value_5.clone())]), v_children.clone()], "")?;
    return Ok(v_port_6.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MockSchemaProvider_MockWidgets_value_lambda_1 (packages/ao-test-helpers/src/ds-material/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:20#MockSchemaProvider_MockWidgets_value_lambda_1
pub fn p_MockSchemaProvider_MockWidgets_value_lambda_1(bound: &[V], args: &[V]) -> R {
    return Ok(V::Null);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MockSchemaProvider_MockWidgets_value_lambda_2 (packages/ao-test-helpers/src/ds-material/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:21#MockSchemaProvider_MockWidgets_value_lambda_2
pub fn p_MockSchemaProvider_MockWidgets_value_lambda_2(bound: &[V], args: &[V]) -> R {
    return Ok(V::Null);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MockSchemaProvider_MockSchemaProvider_lambda_3 (packages/ao-test-helpers/src/ds-material/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:39#MockSchemaProvider_MockSchemaProvider_lambda_3
pub fn p_MockSchemaProvider_MockSchemaProvider_lambda_3(bound: &[V], args: &[V]) -> R {
    let mut v_schema = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_t_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    v_t_2 = v_schema.clone();
    if truthy(&V::Bool(truthy(&v_t_2))) {
        v_called_1 = method_call(&v_schema, &ui_schema_rust_ds_material::lit!("get"), &[ui_schema_rust_ds_material::lit!("type")], false, false, "schema.get")?;
        v_t_2 = v_called_1.clone();
    }
    v_r_3 = p_UIStore_createEmptyStore(&[], &[v_t_2.clone()])?;
    return Ok(v_r_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MockSchemaProvider_MockSchemaProvider_lambda_4 (packages/ao-test-helpers/src/ds-material/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:41#MockSchemaProvider_MockSchemaProvider_lambda_4
pub fn p_MockSchemaProvider_MockSchemaProvider_lambda_4(bound: &[V], args: &[V]) -> R {
    let mut v_actions = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_setStore = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_fn_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_fn_2 = p_storeUpdater_storeUpdater_value(&[], &[])?;
    v_called_3 = call_text(&v_fn_2, &[v_actions.clone()], "fn_2")?;
    v_called_1 = call_text(&v_setStore, &[v_called_3.clone()], "setStore")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:27#validate (made once)
pub fn p_MockSchemaProvider_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_ds_material::lit!("MockSchemaProvider_validate_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_ds_material::lit!("MockSchemaProvider_validate_value"))?);
    } else {
        v_value_1 = p_StandardValidators_standardValidators_value(&[], &[])?;
        v_r_2 = p_Validator_Validator(&[], &[v_value_1.clone()])?;
        let _ = put(&v_app, &ui_schema_rust_ds_material::lit!("MockSchemaProvider_validate_value"), member(&v_r_2, &ui_schema_rust_ds_material::lit!("validate"))?).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_ds_material::lit!("MockSchemaProvider_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "MockSchemaProvider_MockWidgets_value" => Some((p_MockSchemaProvider_MockWidgets_value as ProcFn, &[])),
        "MockSchemaProvider_MockSchema_value" => Some((p_MockSchemaProvider_MockSchema_value as ProcFn, &[])),
        "MockSchemaProvider_MockSchemaProvider" => Some((p_MockSchemaProvider_MockSchemaProvider as ProcFn, &["arg_0"])),
        "MockSchemaProvider_MockSchemaMetaProvider" => Some((p_MockSchemaProvider_MockSchemaMetaProvider as ProcFn, &["arg_0"])),
        "MockSchemaProvider_MockWidgets_value_lambda_1" => Some((p_MockSchemaProvider_MockWidgets_value_lambda_1 as ProcFn, &[])),
        "MockSchemaProvider_MockWidgets_value_lambda_2" => Some((p_MockSchemaProvider_MockWidgets_value_lambda_2 as ProcFn, &[])),
        "MockSchemaProvider_MockSchemaProvider_lambda_3" => Some((p_MockSchemaProvider_MockSchemaProvider_lambda_3 as ProcFn, &["schema"])),
        "MockSchemaProvider_MockSchemaProvider_lambda_4" => Some((p_MockSchemaProvider_MockSchemaProvider_lambda_4 as ProcFn, &["actions", "setStore"])),
        "MockSchemaProvider_validate_value" => Some((p_MockSchemaProvider_validate_value as ProcFn, &[])),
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

/// Joins the helpers to the runtime's registry, after the crate's own model.
pub fn register() {
    thread_local! { static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    if DONE.with(|d| d.replace(true)) { return; }
    ui_schema_rust_ds_material::register();
    ui_schema_rust::register();
    ui_schema_rust_engine::register();
    ui_schema_rust_json_schema::register();
    ui_schema_rust_runtime::model::register(ui_schema_rust_runtime::model::Model { name: "test helpers", process, class, react_error_handler, live_objects: LIVE_OBJECTS, init_library, init_module });
}
