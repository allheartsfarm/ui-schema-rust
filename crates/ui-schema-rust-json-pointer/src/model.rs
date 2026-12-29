// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/json-pointer@0.5.0-alpha.2 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;


/// escapePointer (packages/json-pointer/src/escapePointer/escapePointer.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/escapePointer/escapePointer.ts:1#escapePointer
pub fn p_escapePointer_escapePointer(bound: &[V], args: &[V]) -> R {
    let v_pointer = args.get(0).unwrap_or(&V::Undef);
    return Ok(replace_literal(&replace_literal(v_pointer, "~", "~0")?, "/", "~1")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// pointerToKeySeq (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/pointerToKeySeq/pointerToKeySeq.ts:4#pointerToKeySeq
pub fn p_pointerToKeySeq_pointerToKeySeq(bound: &[V], args: &[V]) -> R {
    let v_pointer = args.get(0).unwrap_or(&V::Undef);
    let mut v_pointerContent = crate::rt::Lv::of((if (truthy(&starts_with(v_pointer, &crate::lit!("/"))?)) { substring(v_pointer, &n(2.0_f64), &V::Undef)? } else { (if (truthy(&starts_with(v_pointer, &crate::lit!("#/"))?)) { substring(v_pointer, &n(3.0_f64), &V::Undef)? } else { (if (strict_eq(v_pointer, &crate::lit!("#"))) { crate::lit!("") } else { (*v_pointer).clone() }) }) }));
    if !(truthy(&*v_pointerContent)) {
        return Ok((adapters::port("immutable.List", &[], "List")?));
    } else {
        return Ok((adapters::port("immutable.List", &[((adapters::lib_method("immutable.map", &[split(&*v_pointerContent, &crate::lit!("/"))?, declared_value(crate::rt::with_typed(export_value(p_unescapePointer_unescapePointer, "unescapePointer", "unescapePointer_unescapePointer"), 2209869151, t_unescapePointer_unescapePointer as usize), p_unescapePointer_unescapePointer as ProcFn)], "")?))], "List")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resolvePointer (packages/json-pointer/src/resolvePointer/resolvePointer.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/resolvePointer/resolvePointer.ts:7#resolvePointer
pub fn p_resolvePointer_resolvePointer(bound: &[V], args: &[V]) -> R {
    let v_pointer = args.get(0).unwrap_or(&V::Undef);
    let v_data = args.get(1).unwrap_or(&V::Undef);
    return Ok((traced("walkPointer_walkPointer", &[(*v_pointer).clone(), (*v_data).clone(), crate::rt::with_typed(proc_value(p_resolvePointer_resolvePointer_lambda_1, vec![], ""), 591552515, t_resolvePointer_resolvePointer_lambda_1 as usize)], p_walkPointer_walkPointer)?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of toPointer_toPointer (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_toPointer_toPointer(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_toPointer_toPointer(bound, a_0)); }
    let ao_typed_args = [a_0.clone()];
    let args: &[V] = &ao_typed_args;
    let v_keys = args.get(0).unwrap_or(&V::Undef);
    let mut v_acc_2 = crate::rt::Lv::undef();
    let mut v_i_1 = crate::rt::Lv::undef();
    if (kind_is(v_keys, "list")) {
        if !(truthy(&length_of(v_keys))) {
            return Ok(crate::lit!(""));
        } else if (!(kind_is(v_keys, "list")) && !(kind_is(&property(v_keys, &crate::lit!("map"))?, "function"))) {
            return Err((adapters::port("js.new.TypeError", &[crate::lit!("keys.map is not a function")], "keys.map")?));
        } else {
            crate::rt::put_v(&mut *v_acc_2, arr(vec![]));
            crate::rt::put_v(&mut *v_i_1, n(1.0_f64));
            while truthy(&compare("le", &*v_i_1, &count(&coalesce(v_keys, &arr(vec![])))?)?) {
                append_in_place(&mut *v_acc_2, &[(p_toPointer_transformKey(&[], &[(at(v_keys, &*v_i_1)?)])?)])?;
                *v_i_1 = add(&*v_i_1, &n(1.0_f64))?;
            }
            return Ok(add(&crate::lit!("/"), &string_join(&*v_acc_2, &crate::lit!("/"))?)?);
        }
    } else {
        if !(truthy(&(adapters::port("immutable.size", &[(*v_keys).clone()], "")?))) {
            return Ok(crate::lit!(""));
        } else {
            return Ok(add(&crate::lit!("/"), &(adapters::lib_method("immutable.join", &[(adapters::lib_method("immutable.map", &[(*v_keys).clone(), declared_value(crate::rt::with_typed(proc_value(p_toPointer_transformKey, vec![], "transformKey"), 2209869151, t_toPointer_transformKey as usize), p_toPointer_transformKey as ProcFn)], "keys.map")?), crate::lit!("/")], "")?))?);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// toPointer (packages/json-pointer/src/toPointer/toPointer.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/toPointer/toPointer.ts:8#toPointer
pub fn p_toPointer_toPointer(bound: &[V], args: &[V]) -> R {
    let v_keys = args.get(0).unwrap_or(&V::Undef);
    let mut v_acc_2 = crate::rt::Lv::undef();
    let mut v_i_1 = crate::rt::Lv::undef();
    if (kind_is(v_keys, "list")) {
        if !(truthy(&length_of(v_keys))) {
            return Ok(crate::lit!(""));
        } else if (!(kind_is(v_keys, "list")) && !(kind_is(&property(v_keys, &crate::lit!("map"))?, "function"))) {
            return Err((adapters::port("js.new.TypeError", &[crate::lit!("keys.map is not a function")], "keys.map")?));
        } else {
            crate::rt::put_v(&mut *v_acc_2, arr(vec![]));
            crate::rt::put_v(&mut *v_i_1, n(1.0_f64));
            while truthy(&compare("le", &*v_i_1, &count(&coalesce(v_keys, &arr(vec![])))?)?) {
                append_in_place(&mut *v_acc_2, &[(p_toPointer_transformKey(&[], &[(at(v_keys, &*v_i_1)?)])?)])?;
                *v_i_1 = add(&*v_i_1, &n(1.0_f64))?;
            }
            return Ok(add(&crate::lit!("/"), &string_join(&*v_acc_2, &crate::lit!("/"))?)?);
        }
    } else {
        if !(truthy(&(adapters::port("immutable.size", &[(*v_keys).clone()], "")?))) {
            return Ok(crate::lit!(""));
        } else {
            return Ok(add(&crate::lit!("/"), &(adapters::lib_method("immutable.join", &[(adapters::lib_method("immutable.map", &[(*v_keys).clone(), declared_value(crate::rt::with_typed(proc_value(p_toPointer_transformKey, vec![], "transformKey"), 2209869151, t_toPointer_transformKey as usize), p_toPointer_transformKey as ProcFn)], "keys.map")?), crate::lit!("/")], "")?))?);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of unescapePointer_unescapePointer (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_unescapePointer_unescapePointer(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_unescapePointer_unescapePointer(bound, a_0)); }
    let v_pointer: &V = a_0;
    return Ok(replace_literal(&replace_literal(v_pointer, "~1", "/")?, "~0", "~")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// unescapePointer (packages/json-pointer/src/unescapePointer/unescapePointer.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/unescapePointer/unescapePointer.ts:1#unescapePointer
pub fn p_unescapePointer_unescapePointer(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_unescapePointer_unescapePointer(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_pointer = args.get(0).unwrap_or(&V::Undef);
    return Ok(replace_literal(&replace_literal(v_pointer, "~1", "/")?, "~0", "~")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of walkPointer_walkPointer (&V, &V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_walkPointer_walkPointer(bound: &[V], a_0: &V, a_1: &V, a_2: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_walkPointer_walkPointer(bound, a_0, a_1, a_2)); }
    let ao_typed_args = [a_0.clone(), a_1.clone(), a_2.clone()];
    let args: &[V] = &ao_typed_args;
    let v_pointer = args.get(0).unwrap_or(&V::Undef);
    let v_data = args.get(1).unwrap_or(&V::Undef);
    let v_pick = args.get(2).unwrap_or(&V::Undef);
    let mut v_current = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_i_4 = crate::rt::Lv::undef();
    let mut v_key = crate::rt::Lv::undef();
    let mut v_keySeq = crate::rt::Lv::of((traced("pointerToKeySeq_pointerToKeySeq", &[(*v_pointer).clone()], p_pointerToKeySeq_pointerToKeySeq)?));
    if !(truthy(&(adapters::port("immutable.size", &[v_keySeq.clone()], "")?))) {
        return Ok((*v_data).clone());
    } else {
        crate::rt::put_v(&mut *v_current, (*v_data).clone());
        crate::rt::put_v(&mut *v_port_3, adapters::port("immutable.items", &[v_keySeq.clone()], "")?);
        crate::rt::put_v(&mut *v_i_4, n(1.0_f64));
        while truthy(&compare("le", &*v_i_4, &count(&*v_port_3)?)?) {
            crate::rt::put_v(&mut *v_key, at(&*v_port_3, &*v_i_4)?);
            if matches!(*v_current, V::Undef) {
            } else {
                *v_current = (call_text(v_pick, &[v_current.clone(), v_key.clone()], "pick")?);
                *v_i_4 = add(&*v_i_4, &n(1.0_f64))?;
                continue;
            }
            return Ok(V::Undef);
        }
        return Ok(v_current.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// walkPointer (packages/json-pointer/src/walkPointer/walkPointer.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/walkPointer/walkPointer.ts:3#walkPointer
pub fn p_walkPointer_walkPointer(bound: &[V], args: &[V]) -> R {
    let v_pointer = args.get(0).unwrap_or(&V::Undef);
    let v_data = args.get(1).unwrap_or(&V::Undef);
    let v_pick = args.get(2).unwrap_or(&V::Undef);
    let mut v_current = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_i_4 = crate::rt::Lv::undef();
    let mut v_key = crate::rt::Lv::undef();
    let mut v_keySeq = crate::rt::Lv::of((traced("pointerToKeySeq_pointerToKeySeq", &[(*v_pointer).clone()], p_pointerToKeySeq_pointerToKeySeq)?));
    if !(truthy(&(adapters::port("immutable.size", &[v_keySeq.clone()], "")?))) {
        return Ok((*v_data).clone());
    } else {
        crate::rt::put_v(&mut *v_current, (*v_data).clone());
        crate::rt::put_v(&mut *v_port_3, adapters::port("immutable.items", &[v_keySeq.clone()], "")?);
        crate::rt::put_v(&mut *v_i_4, n(1.0_f64));
        while truthy(&compare("le", &*v_i_4, &count(&*v_port_3)?)?) {
            crate::rt::put_v(&mut *v_key, at(&*v_port_3, &*v_i_4)?);
            if matches!(*v_current, V::Undef) {
            } else {
                *v_current = (call_text(v_pick, &[v_current.clone(), v_key.clone()], "pick")?);
                *v_i_4 = add(&*v_i_4, &n(1.0_f64))?;
                continue;
            }
            return Ok(V::Undef);
        }
        return Ok(v_current.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of resolvePointer_resolvePointer_lambda_1 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_resolvePointer_resolvePointer_lambda_1(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_resolvePointer_resolvePointer_lambda_1(bound, a_0, a_1)); }
    let v_current: &V = a_0;
    let v_key: &V = a_1;
    let mut v_index = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::is_list_of(&(*v_current))?);
    if ((truthy(&*v_port_1)) || (kind_is(v_current, "list"))) {
        crate::rt::put_v(&mut *v_index, (adapters::port("js.Number", &[(*v_key).clone()], "Number")?));
        if truthy(&(adapters::port("js.Number.isNaN", &[v_index.clone()], "Number.isNaN")?)) {
            return Ok(V::Undef);
        } else {
            if (kind_is(v_current, "list")) {
                crate::rt::put_v(&mut *v_t_5, member(v_current, &*v_index)?);
            } else {
                crate::rt::put_v(&mut *v_t_5, (adapters::im_get(&(*v_current), &*v_index, "current.get")?));
            }
            return Ok(v_t_5.clone());
        }
    } else {
        crate::rt::put_v(&mut *v_t_8, (adapters::is_map_of(&(*v_current))?));
        if !(truthy(&*v_t_8)) {
            crate::rt::put_v(&mut *v_t_8, (adapters::is_record_of(&(*v_current))?));
        }
        if (truthy(&*v_t_8)) {
            return Ok((adapters::im_get(&(*v_current), &(*v_key), "current.get")?));
        } else {
            if (truthy(&(V::Bool(type_is(v_current, "object")))) && (truthy(v_current))) {
                return Ok(member(v_current, v_key)?);
            } else {
                return Ok(V::Undef);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// resolvePointer_resolvePointer_lambda_1 (packages/json-pointer/src/resolvePointer/resolvePointer.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/resolvePointer/resolvePointer.ts:13#resolvePointer_resolvePointer_lambda_1
pub fn p_resolvePointer_resolvePointer_lambda_1(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_resolvePointer_resolvePointer_lambda_1(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_current = args.get(0).unwrap_or(&V::Undef);
    let v_key = args.get(1).unwrap_or(&V::Undef);
    let mut v_index = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::is_list_of(&(*v_current))?);
    if ((truthy(&*v_port_1)) || (kind_is(v_current, "list"))) {
        crate::rt::put_v(&mut *v_index, (adapters::port("js.Number", &[(*v_key).clone()], "Number")?));
        if truthy(&(adapters::port("js.Number.isNaN", &[v_index.clone()], "Number.isNaN")?)) {
            return Ok(V::Undef);
        } else {
            if (kind_is(v_current, "list")) {
                crate::rt::put_v(&mut *v_t_5, member(v_current, &*v_index)?);
            } else {
                crate::rt::put_v(&mut *v_t_5, (adapters::im_get(&(*v_current), &*v_index, "current.get")?));
            }
            return Ok(v_t_5.clone());
        }
    } else {
        crate::rt::put_v(&mut *v_t_8, (adapters::is_map_of(&(*v_current))?));
        if !(truthy(&*v_t_8)) {
            crate::rt::put_v(&mut *v_t_8, (adapters::is_record_of(&(*v_current))?));
        }
        if (truthy(&*v_t_8)) {
            return Ok((adapters::im_get(&(*v_current), &(*v_key), "current.get")?));
        } else {
            if (truthy(&(V::Bool(type_is(v_current, "object")))) && (truthy(v_current))) {
                return Ok(member(v_current, v_key)?);
            } else {
                return Ok(V::Undef);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of toPointer_transformKey (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_toPointer_transformKey(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_toPointer_transformKey(bound, a_0)); }
    let v_key: &V = a_0;
    let mut v_t_2 = crate::rt::Lv::undef();
    if (type_is(v_key, "string")) {
        crate::rt::put_v(&mut *v_t_2, (traced("escapePointer_escapePointer", &[(*v_key).clone()], p_escapePointer_escapePointer)?));
    } else {
        crate::rt::put_v(&mut *v_t_2, (*v_key).clone());
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// transformKey (packages/json-pointer/src/toPointer/toPointer.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/toPointer/toPointer.ts:4#transformKey
pub fn p_toPointer_transformKey(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_toPointer_transformKey(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_key = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_2 = crate::rt::Lv::undef();
    if (type_is(v_key, "string")) {
        crate::rt::put_v(&mut *v_t_2, (traced("escapePointer_escapePointer", &[(*v_key).clone()], p_escapePointer_escapePointer)?));
    } else {
        crate::rt::put_v(&mut *v_t_2, (*v_key).clone());
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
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
        "escapePointer_escapePointer" => Some((p_escapePointer_escapePointer as ProcFn, &["pointer"])),
        "pointerToKeySeq_pointerToKeySeq" => Some((p_pointerToKeySeq_pointerToKeySeq as ProcFn, &["pointer"])),
        "resolvePointer_resolvePointer" => Some((p_resolvePointer_resolvePointer as ProcFn, &["pointer", "data"])),
        "toPointer_toPointer" => Some((p_toPointer_toPointer as ProcFn, &["keys"])),
        "unescapePointer_unescapePointer" => Some((p_unescapePointer_unescapePointer as ProcFn, &["pointer"])),
        "walkPointer_walkPointer" => Some((p_walkPointer_walkPointer as ProcFn, &["pointer", "data", "pick"])),
        "resolvePointer_resolvePointer_lambda_1" => Some((p_resolvePointer_resolvePointer_lambda_1 as ProcFn, &["current", "key"])),
        "toPointer_transformKey" => Some((p_toPointer_transformKey as ProcFn, &["key"])),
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
