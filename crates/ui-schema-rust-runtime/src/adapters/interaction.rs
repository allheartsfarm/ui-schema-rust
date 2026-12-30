// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// Native UI interactions
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
//! @name= "Native UI interactions"
//! @language= "typescript"
use crate::rt::*;
use crate::adapters;



/// Decide when to deliver sortable mutations
/// @p abstractTypes= {"params":{"cancelled":{"kind":"boolean"},"released":{"kind":"boolean"},"sortable":{"kind":"boolean"}},"result":{"kind":"text"}}
pub fn p_dragPhase(bound: &[V], args: &[V]) -> R {
    let mut v_cancelled = arg(args, 0);
    let mut v_released = arg(args, 1);
    let mut v_sortable = arg(args, 2);
    if (match (&v_cancelled,) { (V::Bool(scalar_0),) => (*scalar_0), _ => truthy(&v_cancelled.clone()) }) {
        return Ok(s("cancel"));
    } else if (match (&v_released,) { (V::Bool(scalar_0),) => (*scalar_0), _ => truthy(&v_released.clone()) }) {
        return Ok(s("commit"));
    } else if (match (&v_sortable,) { (V::Bool(scalar_0),) => (*scalar_0), _ => truthy(&v_sortable.clone()) }) {
        return Ok(s("preview"));
    } else {
        return Ok(s("hover"));
    }
}

/// Reuse an unchanged mounted tree
/// @p abstractTypes= {"params":{"newRoot":{"kind":"boolean"},"dirty":{"kind":"boolean"},"dragChanged":{"kind":"boolean"}},"result":{"kind":"text"}}
pub fn p_renderPhase(bound: &[V], args: &[V]) -> R {
    let mut v_newRoot = arg(args, 0);
    let mut v_dirty = arg(args, 1);
    let mut v_dragChanged = arg(args, 2);
    if (match (&v_newRoot,) { (V::Bool(scalar_0),) => (*scalar_0), _ => truthy(&v_newRoot.clone()) }) {
        return Ok(s("render"));
    } else if (match (&v_dirty,) { (V::Bool(scalar_0),) => (*scalar_0), _ => truthy(&v_dirty.clone()) }) {
        return Ok(s("render"));
    } else if (match (&v_dragChanged,) { (V::Bool(scalar_0),) => (*scalar_0), _ => truthy(&v_dragChanged.clone()) }) {
        return Ok(s("render"));
    } else {
        return Ok(s("reuse"));
    }
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {

        _ => crate::by_name!(process_by_name(id), None),
    }
}
/// every other process by its model id (the runtime's "by-name" feature)
fn process_by_name(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "dragPhase" => Some((p_dragPhase as ProcFn, &["cancelled", "released", "sortable"])),
        "renderPhase" => Some((p_renderPhase as ProcFn, &["newRoot", "dirty", "dragChanged"])),
        _ => None,
    }
}



/// the error boundary handler (static getDerivedStateFromError) of a React class component, by its model id
pub fn react_error_handler(id: &str) -> Option<ProcFn> {
    match id {

        _ => None,
    }
}

/// the keys of its one parameter a process's answer can depend on, where a key it reads never matters: (true, keys)
/// these keys only, (false, keys) every key but these
pub static PARAM_KEYS: &[(ProcFn, bool, &[&str])] = &[

];
/// the row of PARAM_KEYS for a process, by its code's address
pub fn param_keys(f: usize) -> Option<(bool, &'static [&'static str])> { PARAM_KEYS.iter().find(|(p, _, _)| *p as usize == f).map(|(_, only, keys)| (*only, *keys)) }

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

/// a translated library's class by the port names the package calls it by ("luxon.DateTime": package/library-ports.mjs):
/// the class's model id and what the port reads of it ("" the class itself, else a static: "fromMillis")
#[allow(unused_variables)]
pub fn library_class(port: &str) -> Option<(&'static str, &str)> {

    None
}
