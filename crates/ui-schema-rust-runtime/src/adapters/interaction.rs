// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// Native UI interactions
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;

/// Decide when to deliver sortable mutations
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
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Reuse an unchanged mounted tree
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
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "dragPhase" => Some((p_dragPhase as ProcFn, &["cancelled", "released", "sortable"])),
        "renderPhase" => Some((p_renderPhase as ProcFn, &["newRoot", "dirty", "dragChanged"])),
        _ => None,
    }
}



pub fn react_error_handler(id: &str) -> Option<ProcFn> {
    match id {

        _ => None,
    }
}

/// every class by its model id
pub fn class(id: &str) -> Option<std::rc::Rc<Class>> {
    match id {

        _ => None,
    }
}
