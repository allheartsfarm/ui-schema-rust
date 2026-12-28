//! The original's test helpers (`packages/json-schema/tests/mocks/ValidatorState.mock.ts#newMockStateNested`), translated by the pipeline
//! from their own read, for this crate's translated tests. Generated: do not edit by hand.
// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-test-helpers@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces, unused_imports)]
use ui_schema_rust_engine::rt::*;
use ui_schema_rust_engine::adapters;
use ui_schema_rust_engine::model::*;
use ui_schema_rust::model::*;
use ui_schema_rust_json_schema::model::*;

/// newMockStateNested (packages/ao-test-helpers/src/json-schema/tests/mocks/ValidatorState.ts)
/// @origin @ui-schema/json-schema@0.0.0/tests/mocks/ValidatorState.mock.ts:8#newMockStateNested
pub fn p_ValidatorState_newMockStateNested(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    v_value_1 = p_ValidatorState_validate_value(&[], &[])?;
    return Ok(obj(vec![("validate", v_value_1.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// newMockState (packages/ao-test-helpers/src/json-schema/tests/mocks/ValidatorState.ts)
/// @origin @ui-schema/json-schema@0.0.0/tests/mocks/ValidatorState.mock.ts:12#newMockState
pub fn p_ValidatorState_newMockState(bound: &[V], args: &[V]) -> R {
    let mut v_made_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    v_made_1 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
    v_value_2 = p_ValidatorState_validate_value(&[], &[])?;
    return Ok(obj(vec![("output", v_made_1.clone()), ("validate", v_value_2.clone()), ("context", obj(vec![]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/json-schema@0.0.0/tests/mocks/ValidatorState.mock.ts:6#validate (made once)
pub fn p_ValidatorState_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validate_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validate_value"))?);
    } else {
        v_value_1 = p_ValidatorState_validator_value(&[], &[])?;
        let _ = put(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validate_value"), member(&v_value_1, &ui_schema_rust_engine::lit!("validate"))?).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validator (made once)
/// @origin @ui-schema/json-schema@0.0.0/tests/mocks/ValidatorState.mock.ts:5#validator (made once)
pub fn p_ValidatorState_validator_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validator_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validator_value"))?);
    } else {
        v_value_1 = p_StandardValidators_standardValidators_value(&[], &[])?;
        v_r_2 = p_Validator_Validator(&[], &[v_value_1.clone()])?;
        let _ = put(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validator_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "ValidatorState_newMockStateNested" => Some((p_ValidatorState_newMockStateNested as ProcFn, &[])),
        "ValidatorState_newMockState" => Some((p_ValidatorState_newMockState as ProcFn, &[])),
        "ValidatorState_validate_value" => Some((p_ValidatorState_validate_value as ProcFn, &[])),
        "ValidatorState_validator_value" => Some((p_ValidatorState_validator_value as ProcFn, &[])),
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
    ui_schema_rust_engine::register();
    ui_schema_rust::register();
    ui_schema_rust_json_schema::register();
    ui_schema_rust_runtime::model::register(ui_schema_rust_runtime::model::Model { name: "test helpers", process, class, react_error_handler, live_objects: LIVE_OBJECTS, init_library, init_module });
}
