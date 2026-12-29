// The framework and react ports answered in Rust, for a build that draws without a JavaScript host (crate feature
// "ui-native"; written with --ui native). Elements are plain values ({"$$typeof": "ao.element", type, key, ref,
// props}); a render expands components with React's hook rules (slots by call order, per place in the tree), runs
// effects after it, and renders again while state changes, to a tree of host elements (tags, props, text) that a
// drawing adapter shows: egui (rust/ui-schema-egui), or markup to hold it to React's own rendering (render_markup).
// Written from React's documented behaviour, not translated from its source.
use crate::rt::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

const ELEMENT: &str = "ao.element";
const FRAGMENT: &str = "ao.fragment";
// render.strict (StrictMode): children in place; an effect mounting under it runs, cleans up and runs again, as
// React's development build replays it
const STRICT: &str = "ao.strict";
// render.keep-hidden (Activity): children keep their state; while mode is "hidden" nothing draws and their effects
// are cleaned up, then run again when shown
const ACTIVITY: &str = "ao.activity";
// node.portal (createPortal): children kept at their place in the component tree (state, context and events go up
// through it) and drawn in a region another part owns, the container (adapters/egui.rs portal host)
pub(crate) const PORTAL: &str = "ao.portal";
// a subtree drawn by nothing (an Activity while hidden)
pub(crate) const HIDDEN: &str = "ao.hidden";

thread_local! {
    // hook slots by the component's place in the tree; the place and slot being rendered now
    // by path, in order: a subtree's slots sit together, so a sweep can step over a reused subtree
    static SLOTS: RefCell<std::collections::BTreeMap<String, Vec<V>>> = RefCell::new(Default::default());
    static AT: RefCell<Vec<(String, usize)>> = RefCell::new(vec![]);
    // paths rendered this pass, by a 64-bit hash of the path (no copies of the text)
    static SEEN: RefCell<crate::adapters::reads::FxSet<u64>> = RefCell::new(Default::default());
    // each component's update marks, as React keeps them on a fiber and its alternate (the two copies it renders into
    // in turn): [this copy, the other (none before its first update render)]. An update marks both; a render clears the
    // copy it renders into, which then stands, the other keeping its mark. A setState computes at once only when
    // neither copy is marked (so the update after an update waits, as React's does)
    static LANES: RefCell<crate::adapters::reads::FxMap<String, (bool, Option<bool>)>> = RefCell::new(Default::default());
    // per component being rendered (outermost first): whether React renders it in this pass (it is new, has an update,
    // or its parent rendered); one React would skip keeps its marks
    static REAL: RefCell<Vec<bool>> = RefCell::new(vec![]);
    // whether the component rendering now queued an update on itself (React's render-phase update: render it again)
    static AGAIN: Cell<bool> = Cell::new(false);
    static CONTEXTS: RefCell<Vec<(u32, V)>> = RefCell::new(vec![]);
    static EFFECTS: RefCell<Vec<(String, usize, V)>> = RefCell::new(vec![]);
    // A missing owner on a dirty tree means a full pass (external or multiple owners).
    static OWNER: RefCell<Option<String>> = const { RefCell::new(None) };
    static DIRTY: Cell<bool> = Cell::new(false);
    static NEXT_CONTEXT: Cell<u32> = Cell::new(0);
    static NEXT_ID: Cell<u32> = Cell::new(0);
    // places under a StrictMode element and under a hidden Activity, this pass
    static STRICT_AT: RefCell<Vec<String>> = RefCell::new(vec![]);
    static HIDDEN_AT: RefCell<Vec<String>> = RefCell::new(vec![]);
    // Activities hidden at some point and not yet shown again: shown, their subtree renders again (no reuse), so
    // every effect waiting under it is queued
    static WAS_HIDDEN: RefCell<std::collections::BTreeSet<String>> = RefCell::new(Default::default());
}
/// whether a place lies at or under one of these places ("<p>", "<p>/...", "<p>:...")
fn under(places: &[String], path: &str) -> bool {
    places.iter().any(|p| path == p || (path.starts_with(p.as_str()) && matches!(path.as_bytes()[p.len()], b'/' | b':')))
}

fn tag_of(v: &V) -> Option<Rc<str>> { if let V::Obj(o) = v { o.borrow().get("$$typeof").and_then(|t| if let V::Str(t) = t { Some(t) } else { None }) } else { None } }
fn field(v: &V, k: &str) -> V { if let V::Obj(o) = v { o.borrow().get(k).unwrap_or(V::Undef) } else { V::Undef } }

/// createElement(type, props, ...children): key and ref leave the props, children join them (one child as itself)
pub fn element(args: &[V]) -> R {
    let ty = arg(args, 0);
    let mut props = Obj::default();
    let (mut key, mut rf) = (V::Null, V::Null);
    if let V::Obj(p) = arg(args, 1) { let p = p.borrow(); for (k, x) in p.keys.iter().zip(&p.vals) { match &**k { "key" => key = if matches!(x, V::Undef) { V::Null } else { s(&to_str(x)?) }, "ref" => rf = x.clone(), _ => props.set_key(k, x.clone()) } } }
    let kids = &args[2.min(args.len())..];
    if kids.len() == 1 { props.set("children", kids[0].clone()); } else if kids.len() > 1 { props.set("children", arr(kids.to_vec())); }
    // a component's default props fill what the element leaves undefined
    if let V::Obj(_) | V::Func(_) = ty { if let Ok(d @ V::Obj(_)) = member(&ty, &s("defaultProps")) { if let V::Obj(d) = &d { let d = d.borrow(); for (k, x) in d.keys.iter().zip(&d.vals) { if matches!(props.get(k), None | Some(V::Undef)) { props.set(k, x.clone()); } } } } }
    Ok(obj(vec![("$$typeof", s(ELEMENT)), ("type", ty), ("key", key), ("ref", rf), ("props", V::Obj(Rc::new(crate::rt::Marked::new(props))))]))
}

/// createElement with props the writer knows by literal key (no props object built and read back):
/// the same element as `element(&[ty, props, ...children])`
pub fn element_lit(ty: V, lit: &[(&'static str, V)], kids: &[V]) -> R {
    let mut props = Obj::default();
    let (mut key, mut rf) = (V::Null, V::Null);
    for (k, x) in lit { match *k { "key" => key = if matches!(x, V::Undef) { V::Null } else { s(&to_str(x)?) }, "ref" => rf = x.clone(), _ => props.set(k, x.clone()) } }
    if kids.len() == 1 { props.set("children", kids[0].clone()); } else if kids.len() > 1 { props.set("children", arr(kids.to_vec())); }
    if let V::Obj(_) | V::Func(_) = ty { if let Ok(d @ V::Obj(_)) = member(&ty, &s("defaultProps")) { if let V::Obj(d) = &d { let d = d.borrow(); for (k, x) in d.keys.iter().zip(&d.vals) { if matches!(props.get(k), None | Some(V::Undef)) { props.set(k, x.clone()); } } } } }
    Ok(obj(vec![("$$typeof", s(ELEMENT)), ("type", ty), ("key", key), ("ref", rf), ("props", V::Obj(Rc::new(crate::rt::Marked::new(props))))]))
}

/// the react and framework ports this runtime fills (None: not one of them)
pub fn port(id: &str, args: &[V]) -> Option<R> {
    let a = |i| arg(args, i);
    // a hook called with no component rendering: React has no dispatcher then, and reading the hook off it throws
    if let Some(h) = id.strip_prefix("react.").filter(|h| h.starts_with("use")) {
        if AT.with(|t| t.borrow().is_empty()) { return Some(Err(type_error(&format!("Cannot read properties of null (reading '{h}')")))); }
    }
    Some(match id {
        "framework.element" | "react.createElement" => element(args),
        "framework.fragment" | "react.value.Fragment" | "react.Fragment" => Ok(s(FRAGMENT)),
        "react.isValidElement" => Ok(V::Bool(tag_of(&a(0)).as_deref() == Some(ELEMENT))),
        "react.useState" => use_state(a(0)),
        "react.useReducer" => use_reducer(a(0), a(1), a(2)),
        "react.useRef" => slot(|| Ok(obj(vec![("current", a(0))]))),
        "react.useMemo" => use_memo(&a(0), &a(1)),
        "react.useCallback" => { let f = a(0); use_memo(&native(move |_| Ok(f.clone())), &a(1)) }
        "react.useEffect" => use_effect(a(0), a(1)),
        "react.useLayoutEffect" => use_layout_effect(a(0), a(1)),
        "react.useContext" => Ok(use_context(&a(0))),
        // one id per hook for its life, unique among every component's (React's ":r<n>:" form)
        "react.useId" => slot(|| Ok(s(&format!(":r{}:", NEXT_ID.with(|c| { let n = c.get(); c.set(n + 1); n }))))),
        "react.useDebugValue" => Ok(V::Undef),
        "react.useImperativeHandle" => use_imperative_handle(a(0), a(1), a(2)),
        "react-dom.createPortal" | "ReactDOM.createPortal" | "React-dom.createPortal" => portal(args),
        "react.value.StrictMode" | "react.StrictMode" => Ok(s(STRICT)),
        "react.value.Activity" | "react.Activity" | "react.value.unstable_Activity" => Ok(s(ACTIVITY)),
        "react.value.version" | "react.version" => Ok(s(VERSION)),
        "react.createContext" => Ok(create_context(a(0))),
        "react.memo" => Ok(obj(vec![("$$typeof", s("ao.memo")), ("type", a(0)), ("compare", a(1))])),
        "react.forwardRef" => Ok(obj(vec![("$$typeof", s("ao.forward_ref")), ("render", a(0))])),
        x if x.starts_with("react.value.") => { let id = format!("react.{}", &x[12..]); native(move |args| port(&id, args).unwrap_or_else(|| Err(type_error(&format!("{} is not a function", id))))) }.into_ok(),
        _ => return None,
    })
}
// ---- hooks called straight from the model: the react-egui pair's rows lowered with a call (react-slices.json), with no
// port lookup. Each answers as its port does, outside a component too (React has no dispatcher then)
fn in_component(hook: &str) -> Result<(), V> {
    if AT.with(|t| t.borrow().is_empty()) { return Err(type_error(&format!("Cannot read properties of null (reading '{hook}')"))); }
    Ok(())
}
/// state.cell (useState)
pub fn state_cell(args: &[V]) -> R { in_component("useState")?; use_state(arg(args, 0)) }
/// state.context (useContext)
pub fn context_read(args: &[V]) -> R { in_component("useContext")?; Ok(use_context(&arg(args, 0))) }
/// state.derived (useMemo)
pub fn derived(args: &[V]) -> R { in_component("useMemo")?; use_memo(&arg(args, 0), &arg(args, 1)) }
/// state.derived of a function (useCallback)
pub fn derived_fn(args: &[V]) -> R { in_component("useCallback")?; let f = arg(args, 0); use_memo(&native(move |_| Ok(f.clone())), &arg(args, 1)) }
/// state.ref (useRef)
pub fn ref_cell(args: &[V]) -> R { in_component("useRef")?; let x = arg(args, 0); slot(|| Ok(obj(vec![("current", x)]))) }
/// effects.after (useEffect) and effects.layout (useLayoutEffect): both run after the render that queued them
pub fn effect(args: &[V]) -> R { in_component("useEffect")?; use_effect(arg(args, 0), arg(args, 1)) }
pub fn layout_effect(args: &[V]) -> R { in_component("useLayoutEffect")?; use_layout_effect(arg(args, 0), arg(args, 1)) }
/// state.reducer (useReducer)
pub fn reducer_cell(args: &[V]) -> R { in_component("useReducer")?; use_reducer(arg(args, 0), arg(args, 1), arg(args, 2)) }
/// state.id (useId): one id per place for its life, unique among every component's (React's ":r<n>:" form, which the
/// markup it names is held to)
pub fn state_id(_: &[V]) -> R { in_component("useId")?; slot(|| Ok(s(&format!(":r{}:", NEXT_ID.with(|c| { let n = c.get(); c.set(n + 1); n }))))) }
/// state.context (createContext): a value a subtree reads under its provider
pub fn context_new(args: &[V]) -> R { Ok(create_context(arg(args, 0))) }
/// render.reuse (memo): a component kept while its inputs compare the same
pub fn reuse(args: &[V]) -> R { Ok(obj(vec![("$$typeof", s("ao.memo")), ("type", arg(args, 0)), ("compare", arg(args, 1))])) }
/// node.group (Fragment) read as a value: the group marker the tree flattens
pub fn group(_: &[V]) -> R { Ok(s(FRAGMENT)) }
/// state.handle (useImperativeHandle): the object create() makes is what the ref holds, set after commit and cleared
/// when its dependencies change or the component goes
pub fn imperative_handle(args: &[V]) -> R { in_component("useImperativeHandle")?; use_imperative_handle(arg(args, 0), arg(args, 1), arg(args, 2)) }
/// component.forward-ref (forwardRef): a component that receives its ref as a second argument
pub fn forward_ref(args: &[V]) -> R { Ok(obj(vec![("$$typeof", s("ao.forward_ref")), ("render", arg(args, 0))])) }
/// node.portal (createPortal): children drawn in a container's region, kept at their place in the tree
pub fn portal(args: &[V]) -> R {
    let key = arg(args, 2);
    element(&[s(PORTAL), obj(vec![("key", if matches!(key, V::Undef) { V::Null } else { key }), ("container", arg(args, 1))]), arg(args, 0)])
}
/// render.strict (StrictMode) and render.keep-hidden (Activity) read as values: their element types
pub fn strict(_: &[V]) -> R { Ok(s(STRICT)) }
pub fn activity(_: &[V]) -> R { Ok(s(ACTIVITY)) }
/// lib.version: the version of the source framework the code was written against (code that checks it takes the
/// branch for that version)
const VERSION: &str = "19.1.1";
pub fn framework_version(_: &[V]) -> R { Ok(s(VERSION)) }
/// state.debug-label (useDebugValue): a label for developer tools; nothing to draw
pub fn debug_label(_: &[V]) -> R { Ok(V::Undef) }
fn set_ref(rf: &V, x: V) -> Result<(), V> {
    match rf { V::Func(_) => { call(rf, &[x])?; } V::Obj(_) => { put(rf, &s("current"), x)?; } _ => {} }
    Ok(())
}
fn use_imperative_handle(rf: V, create: V, deps: V) -> R {
    let run = native(move |_| {
        set_ref(&rf, call(&create, &[])?)?;
        let rf = rf.clone();
        Ok(native(move |_| { set_ref(&rf, V::Null)?; Ok(V::Undef) }))
    });
    use_effect(run, deps)
}
trait IntoOk { fn into_ok(self) -> R; }
impl IntoOk for V { fn into_ok(self) -> R { Ok(self) } }

// ---- hooks --------------------------------------------------------------------------------------------------------
/// this hook's slot: made by `init` on the first render, the same value after
fn slot(init: impl FnOnce() -> R) -> R {
    let (path, i) = AT.with(|t| {
        let mut stack = t.borrow_mut();
        let top = stack.last_mut()?;
        top.1 += 1;
        Some((top.0.clone(), top.1 - 1))
    }).ok_or_else(|| type_error("Hook outside a component"))?;
    if let Some(v) = SLOTS.with(|m| m.borrow().get(&path)?.get(i).cloned()) {
        return Ok(v);
    }
    // An initializer may throw or call user code. Never hold the map borrow across it.
    let value = init()?;
    SLOTS.with(|m| {
        let mut slots = m.borrow_mut();
        let xs = slots.entry(path).or_default();
        if xs.len() != i { return Err(type_error("Invalid hook order")); }
        xs.push(value.clone());
        Ok(value)
    })
}
fn here() -> (String, usize) { AT.with(|t| t.borrow().last().cloned().unwrap_or_default()) }
// ---- state updates: queued per hook slot, applied in order at the component's next render, as React does --------------
// An update is [action, computed?, value]. A setState on a component with nothing queued, outside its own render, is
// computed at once (React's eager state: an updater function runs then) and dropped when it changes nothing; any other
// (the component has updates waiting, or it is rendering) waits, its updater run at the next render with what the
// updates before it gave. A reducer's dispatch always waits (React 18+), run with the reducer of that render.
fn queue(cell: &V, path: &str, update: V) -> Result<(), V> {
    let q = match field(cell, "queue") { q @ V::Arr(_) => q, _ => { let q = arr(vec![]); put(cell, &s("queue"), q.clone())?; q } };
    if let V::Arr(xs) = &q { xs.borrow_mut().push(update); }
    if rendering(path) { AGAIN.with(|a| a.set(true)); }
    else { LANES.with(|l| { if let Some(e) = l.borrow_mut().get_mut(path) { e.0 = true; if e.1.is_some() { e.1 = Some(true); } } }); }
    // outside a render: this component is the one that changed (egui.rs may render it alone); during one, all again
    if rendering(path) { DIRTY.with(|d| d.set(true)); OWNER.with(|p| p.take()); } else { mark_owner(path); if several_roots() && AT.with(|t| t.borrow().is_empty()) { STRAY.with(|e| e.set(e.get() + 1)); ACTIVE_EPOCH.with(|e| e.set(STRAY.with(|s| s.get()))); } }
    Ok(())
}
fn rendering(path: &str) -> bool { AT.with(|t| t.borrow().last().map(|(p, _)| p == path).unwrap_or(false)) }
/// the slot's queued updates applied in order to its value (`step` the reducer: an updater function, or the reducer)
fn drain(cell: &V, step: &dyn Fn(&V, &V) -> R) -> Result<(), V> {
    let q = match field(cell, "queue") { V::Arr(xs) => std::mem::take(&mut *xs.borrow_mut()), _ => return Ok(()) };
    if q.is_empty() { return Ok(()); }
    let mut v = cell_value(cell);
    for u in q { v = if truthy(&member(&u, &n(1.0))?) { member(&u, &n(2.0))? } else { step(&v, &member(&u, &n(0.0))?)? }; }
    cell_put(cell, v)
}
// ---- state.cell lowered to egui (react-slices.json, slice state, useState): inside an egui frame a scalar state value
// lives in egui's Memory under its place's Id ("mem": the place's key); otherwise, and for other values, in the slot
fn cell_value(cell: &V) -> V {
    #[cfg(feature = "ui-egui")]
    if let V::Str(key) = field(cell, "mem") { if let Some(v) = super::state_egui::get(&key) { return v; } }
    field(cell, "value")
}
fn cell_put(cell: &V, v: V) -> Result<(), V> {
    #[cfg(feature = "ui-egui")]
    if let V::Str(key) = field(cell, "mem") {
        if super::state_egui::put(&key, &v) { return Ok(()); }
        put(cell, &s("mem"), V::Undef)?;
    }
    put(cell, &s("value"), v)
}
/// a new state cell: in egui's Memory when a frame is drawing and the value is a scalar
fn new_cell(v: V) -> R {
    #[cfg(feature = "ui-egui")]
    {
        let (path, i) = here();
        // named with its tree: two trees of one shape have cells at the same place (several roots, enter_root)
        let key = format!("{}|{path}#{}", active_root(), i.saturating_sub(1));
        if super::state_egui::keep(&key, &v) { return Ok(obj(vec![("mem", s(&key))])); }
    }
    Ok(obj(vec![("value", v)]))
}
/// a slot whose component is gone: its egui cell goes too
fn drop_slot(x: &V) {
    #[cfg(feature = "ui-egui")]
    if let V::Str(key) = field(x, "mem") { super::state_egui::drop_cell(&key); }
    let _ = x;
}
fn basic_state(state: &V, action: &V) -> R { match action { f @ V::Func(_) => call(f, &[state.clone()]), x => Ok(x.clone()) } }
fn use_state(init: V) -> R {
    let cell = slot(|| { let v = if matches!(init, V::Func(_)) { call(&init, &[])? } else { init.clone() }; new_cell(v) })?;
    drain(&cell, &basic_state)?;
    // the setter is one value for the slot's life (React keeps it the same), made once beside the value
    if field(&cell, "set").is_undefined_v() {
        let V::Obj(owner) = &cell else { return Err(type_error("Invalid state slot")); };
        let (weak, path) = (Rc::downgrade(owner), here().0);
        let set = native(move |args| {
            // a setter kept after its component unmounted does nothing (React drops it)
            let Some(owner) = weak.upgrade() else { return Ok(V::Undef); };
            let c2 = V::Obj(owner);
            let action = arg(args, 0);
            let idle = !rendering(&path) && LANES.with(|l| l.borrow().get(&path).map_or(true, |(c, a)| !c && *a != Some(true))) && !matches!(field(&c2, "queue"), V::Arr(ref q) if !q.borrow().is_empty());
            if idle {
                let old = cell_value(&c2);
                let new = basic_state(&old, &action)?;
                if same_value(&old, &new) { return Ok(V::Undef); }
                return queue(&c2, &path, arr(vec![action, V::Bool(true), new])).map(|_| V::Undef);
            }
            queue(&c2, &path, arr(vec![action, V::Bool(false), V::Undef])).map(|_| V::Undef)
        });
        put(&cell, &s("set"), set)?;
    }
    Ok(arr(vec![cell_value(&cell), field(&cell, "set")]))
}
fn use_reducer(reducer: V, init: V, init_fn: V) -> R {
    let cell = slot(|| { let v = if matches!(init_fn, V::Func(_)) { call(&init_fn, &[init.clone()])? } else { init.clone() }; Ok(obj(vec![("value", v)])) })?;
    put(&cell, &s("reducer"), reducer.clone())?;
    drain(&cell, &|st: &V, a: &V| call(&reducer, &[st.clone(), a.clone()]))?;
    if field(&cell, "dispatch").is_undefined_v() {
        let V::Obj(owner) = &cell else { return Err(type_error("Invalid state slot")); };
        let (weak, path) = (Rc::downgrade(owner), here().0);
        let dispatch = native(move |args| { let Some(owner) = weak.upgrade() else { return Ok(V::Undef); }; queue(&V::Obj(owner), &path, arr(vec![arg(args, 0), V::Bool(false), V::Undef])).map(|_| V::Undef) });
        put(&cell, &s("dispatch"), dispatch)?;
    }
    Ok(arr(vec![field(&cell, "value"), field(&cell, "dispatch")]))
}
fn deps_changed(old: &V, new: &V) -> bool {
    match (old, new) {
        (V::Arr(a), V::Arr(b)) => { let (a, b) = (a.borrow(), b.borrow()); a.len() != b.len() || a.iter().zip(b.iter()).any(|(x, y)| !same_value(x, y)) }
        _ => true, // no list: every render
    }
}
fn use_memo(f: &V, deps: &V) -> R {
    let cell = slot(|| Ok(obj(vec![])))?;
    let had = field(&cell, "deps");
    if field(&cell, "made").is_undefined_v() || deps_changed(&had, deps) {
        let v = call(f, &[])?; put(&cell, &s("value"), v)?; put(&cell, &s("deps"), deps.clone())?; put(&cell, &s("made"), V::Bool(true))?;
    }
    Ok(field(&cell, "value"))
}
fn use_effect(f: V, deps: V) -> R { queue_effect(f, deps, false) }
/// effect.after-layout: runs with the layout effects of the commit, every one of them (and their cleanups) before any
/// after-commit effect, as React's commit does
fn use_layout_effect(f: V, deps: V) -> R { queue_effect(f, deps, true) }
fn queue_effect(f: V, deps: V, layout: bool) -> R {
    let cell = slot(|| Ok(obj(vec![])))?;
    if field(&cell, "ran").is_undefined_v() || deps_changed(&field(&cell, "deps"), &deps) {
        put(&cell, &s("deps"), deps)?;
        let (path, i) = here();
        EFFECTS.with(|e| e.borrow_mut().push((path, i.saturating_sub(1), obj(vec![("run", f), ("cell", cell.clone()), ("layout", V::Bool(layout))]))));
    }
    Ok(V::Undef)
}
fn create_context(default: V) -> V {
    let id = NEXT_CONTEXT.with(|c| { let n = c.get(); c.set(n + 1); n });
    let ctx = obj(vec![("$$typeof", s("ao.context")), ("_id", n(id as f64)), ("_default", default)]);
    let provider = obj(vec![("$$typeof", s("ao.provider")), ("_context", ctx.clone())]);
    let _ = put(&ctx, &s("Provider"), provider);
    let _ = put(&ctx, &s("Consumer"), obj(vec![("$$typeof", s("ao.consumer")), ("_context", ctx.clone())]));
    ctx
}
fn context_id(ctx: &V) -> Option<u32> { match field(ctx, "_id") { V::Num(x) => Some(x as u32), _ => None } }
fn use_context(ctx: &V) -> V {
    let id = context_id(ctx);
    let (at, v) = CONTEXTS.with(|c| { let c = c.borrow(); c.iter().enumerate().rev().find(|(_, (i, _))| Some(*i) == id).map(|(k, (_, v))| (Some(k), v.clone())) }).unwrap_or_else(|| (None, field(ctx, "_default")));
    // a subtree being recorded depends on a context its own providers don't give
    CTX_READS.with(|r| for (depth, reads) in r.borrow_mut().iter_mut() { if at.map_or(true, |k| k < *depth) { reads.push((id.unwrap_or(u32::MAX), v.clone())); } });
    if at.is_none() { if let Some(i) = id { DEFAULTS.with(|d| { d.borrow_mut().entry(i).or_insert_with(|| v.clone()); }); } }
    if crate::adapters::reads::active() { crate::adapters::reads::root(id.unwrap_or(u32::MAX), at, &v); }
    v
}
thread_local! { static CTX_READS: RefCell<Vec<(usize, Vec<(u32, V)>)>> = const { RefCell::new(Vec::new()) }; }
fn context_now(id: u32) -> Option<V> { CONTEXTS.with(|c| c.borrow().iter().rev().find(|(i, _)| *i == id).map(|(_, v)| v.clone())).or_else(|| DEFAULTS.with(|d| d.borrow().get(&id).cloned())) }
thread_local! { static DEFAULTS: RefCell<crate::adapters::reads::FxMap<u32, V>> = RefCell::new(Default::default()); }
trait UndefV { fn is_undefined_v(&self) -> bool; }
impl UndefV for V { fn is_undefined_v(&self) -> bool { matches!(self, V::Undef) } }

// ---- rendering ----------------------------------------------------------------------------------------------------
/// a rendered host node: text, or a tag with its props (children rendered into `kids`)
#[derive(Clone)]
pub enum Node { Text(String), Tag { tag: String, props: Vec<(String, V)>, kids: Kids } }
/// a tag's children, shared: a reused component hands its drawn nodes on by a count, not a copy, and a change to them
/// copies only the level it changes (copy on write), so a tree that shares them still reads as its own
#[derive(Clone, Default)]
pub struct Kids(Rc<Vec<Node>>);
impl std::ops::Deref for Kids { type Target = Vec<Node>; fn deref(&self) -> &Vec<Node> { &self.0 } }
impl std::ops::DerefMut for Kids { fn deref_mut(&mut self) -> &mut Vec<Node> { Rc::make_mut(&mut self.0) } }
impl From<Vec<Node>> for Kids { fn from(v: Vec<Node>) -> Self { Kids(Rc::new(v)) } }
impl<'a> IntoIterator for &'a Kids { type Item = &'a Node; type IntoIter = std::slice::Iter<'a, Node>; fn into_iter(self) -> Self::IntoIter { self.0.iter() } }
impl Kids {
    /// the children as an owned list: taken when this tree is their only holder, else copied
    /// the shared list itself: the egui adapter remembers what it worked out from a list by the list, held weakly (a
    /// change then goes to a new list: make_mut moves a list off its weak holders)
    pub(crate) fn shared(&self) -> &Rc<Vec<Node>> { &self.0 }
    pub fn into_vec(self) -> Vec<Node> { Rc::try_unwrap(self.0).unwrap_or_else(|rc| (*rc).clone()) }
}
// A mounted leaf owns exactly one host node and no descendant hooks or refs.
// Store locations with the egui snapshot so paths never outlive their tree.
pub(crate) struct Leaf {
    ty: V, props: V, rf: V, memo: Option<V>,
    contexts: Vec<(u32, V)>,
    parents: Vec<usize>,
    index: usize,
}
pub(crate) type Leaves = crate::adapters::reads::FxMap<String, Leaf>;
#[derive(Default)]
struct Track {
    /// single-node patches (leaves) are tracked: off under an error boundary, whose catch a patched leaf would skip.
    /// Subtree reuse stays on there: a reused subtree renders nothing, so it can't throw past the boundary.
    enabled: bool,
    parents: Vec<usize>,
    boundaries: usize,
    ambiguous: bool,
    leaves: Leaves,
    previous: Option<(Vec<Node>, Leaves)>,
    keep_labels: bool,
}

impl Track {
    fn seen(&mut self, path: &str) {
        if !SEEN.with(|s| s.borrow_mut().insert(path_hash(path))) {
            self.ambiguous = true;
        }
    }

    fn output(&mut self, ty: &V, props: &V, rf: &V, path: &str, child: V, out: &mut Vec<Node>) -> Result<(), V> {
        let (start, epoch) = (out.len(), self.boundaries);
        render_node(&child, path, out, self)?;
        if self.enabled && self.boundaries == epoch && out.len() == start + 1
            && SLOTS.with(|m| m.borrow().contains_key(path)) {
            self.leaves.insert(path.to_owned(), Leaf {
                ty: ty.clone(), props: props.clone(), rf: rf.clone(), memo: None,
                contexts: CONTEXTS.with(|c| c.borrow().clone()),
                parents: self.parents.clone(), index: start,
            });
        }
        Ok(())
    }
}

fn render_node(v: &V, path: &str, out: &mut Vec<Node>, track: &mut Track) -> Result<(), V> {
    match v {
        V::Undef | V::Null | V::Bool(_) => Ok(()),
        V::Str(t) => { out.push(Node::Text(t.to_string())); Ok(()) }
        V::Num(_) => { out.push(Node::Text(to_str(v)?)); Ok(()) }
        V::Arr(xs) => {
            use std::fmt::Write;
            // Keep the snapshot so callbacks may mutate the source array. Only the
            // path prefix is shared between siblings, never their state or output.
            let xs = xs.borrow().clone();
            let mut child = String::with_capacity(path.len() + 16);
            child.push_str(path);
            for (i, x) in xs.iter().enumerate() {
                child.truncate(path.len());
                match field(x, "key") {
                    V::Str(k) => { child.push_str("/k"); child.push_str(&k); }
                    _ => write!(child, "/i{i}").expect("writing to String"),
                }
                render_node(x, &child, out, track)?;
            }
            Ok(())
        }
        _ if tag_of(v).as_deref() == Some(ELEMENT) => {
            let (ty, props) = (field(v, "type"), field(v, "props"));
            let here = match &ty {
                V::Str(tag) => format!("{path}:{tag}"),
                _ => format!("{}:{}", path, type_name(&ty)),
            };
            render_type(&ty, &props, &field(v, "ref"), &here, out, track)
        }
        // an iterable child (an Immutable List or Seq of elements): its items, as React renders any iterable
        V::Host(_) => match crate::adapters::js::iterate(v)? { Some(xs) => render_node(&arr(xs), path, out, track), None => Err(error("Error", "Objects are not valid as a React child")) },
        _ => Err(error("Error", "Objects are not valid as a React child")),
    }
}
/// a host element as a ref sees it: one per place, kept across renders; append(child) keeps the child
#[cfg(feature = "code-editor")]
fn host_element(here: &str, tag: &str) -> V {
    thread_local! { static ELEMENTS: RefCell<crate::adapters::reads::FxMap<String, V>> = RefCell::new(Default::default()); }
    ELEMENTS.with(|m| m.borrow_mut().entry(here.to_string()).or_insert_with(|| {
        let kids = Rc::new(crate::rt::Marked::new(Vec::new()));
        let k2 = kids.clone();
        obj(vec![("tagName", s(&tag.to_uppercase())), ("__children", V::Arr(kids)), ("append", native(move |a| { k2.borrow_mut().extend(a.iter().cloned()); Ok(V::Undef) }))])
    }).clone())
}
// props with the element's ref among them (a copy; none: the props as they are)
fn with_ref(props: &V, rf: &V) -> V {
    if !matches!(rf, V::Obj(_) | V::Func(_)) { return props.clone(); }
    let V::Obj(o) = props else { return props.clone() };
    let mut c = Obj::default(); { let o = o.borrow(); c.keys = o.keys.clone(); c.vals = o.vals.clone(); } c.set("ref", rf.clone());
    V::Obj(Rc::new(crate::rt::Marked::new(c)))
}
fn type_name(ty: &V) -> String { match ty { V::Str(t) => t.to_string(), V::Func(f) => match &**f { Func::Proc { name, .. } if !name.is_empty() => name.clone(), _ => format!("fn{:x}", Rc::as_ptr(f) as *const u8 as usize) }, _ => tag_of(ty).as_deref().unwrap_or("?").to_owned() } }
// A shared reducer may rebuild the parent while only one memoized field's
// selected props change. Compare every prop including callbacks and every
// enclosing provider before reusing a single-node, ref-free result.
fn equal_props(a: &V, b: &V) -> bool {
    let (V::Obj(a), V::Obj(b)) = (a, b) else { return false };
    if Rc::ptr_eq(a, b) { return true; }
    let (a, b) = (a.borrow(), b.borrow());
    a.keys.len() == b.keys.len() && a.keys.iter().zip(&a.vals)
        .all(|(k, x)| b.get(k).is_some_and(|y| same_value(x, &y)))
}

/// Reuse a memo component's whole subtree when React would skip it: same memo, same props by its compare, same
/// contexts, and no state changed at or under its place since it rendered (React.memo semantics, any subtree size).
pub(crate) struct Sub { memo: V, ty: V, props: V, contexts: Vec<(u32, V)>, reads: Vec<crate::adapters::reads::Read>, nodes: Vec<Node>, children: crate::adapters::reads::FxMap<String, Sub> }
fn follow(v: &V, k: &V) -> V { if crate::adapters::immutable::is_imm(v) { crate::adapters::immutable::get(v, k, &V::Undef).unwrap_or(V::Undef) } else { property(v, k).unwrap_or(V::Undef) } }
fn same_answer(a: &V, b: &V) -> bool {
    // the same object, array, function or text by pointer: the same answer, with no deeper look
    match (a, b) {
        (V::Obj(x), V::Obj(y)) if Rc::ptr_eq(x, y) => return true,
        (V::Arr(x), V::Arr(y)) if Rc::ptr_eq(x, y) => return true,
        (V::Func(x), V::Func(y)) if Rc::ptr_eq(x, y) => return true,
        (V::Str(x), V::Str(y)) if Rc::ptr_eq(x, y) => return true,
        (V::Host(x), V::Host(y)) if Rc::ptr_eq(x, y) => return true,
        _ => {}
    }
    // two closures of the same code over the same captured values act the same (a value remade by a re-render)
    if let (V::Func(x), V::Func(y)) = (a, b) { if let (Func::Proc { f: f1, bound: b1, method: m1, .. }, Func::Proc { f: f2, bound: b2, method: m2, .. }) = (&**x, &**y) { return Rc::ptr_eq(x, y) || (*f1 as usize == *f2 as usize && m1 == m2 && b1.len() == b2.len() && b1.iter().zip(b2).all(|(p, q)| same_answer(p, q))); } }
    if crate::adapters::immutable::is_imm(a) || crate::adapters::immutable::is_imm(b) { crate::adapters::immutable::is(a, b) } else { same_value(a, b) } }
/// two plain objects with the same own keys holding the same answers (a context value rebuilt from unchanged parts)
fn shallow_same(a: &V, b: &V) -> bool {
    let (V::Obj(x), V::Obj(y)) = (a, b) else { return false };
    if Rc::ptr_eq(x, y) { return true; }
    let (x, y) = (x.borrow(), y.borrow());
    x.keys.len() == y.keys.len() && x.keys.iter().zip(&y.keys).zip(x.vals.iter().zip(&y.vals)).all(|((p, q), (u, w))| p == q && same_answer(u, w))
}
/// every context the subtree read from outside still answers the same along every path it read
fn reads_hold(sub: &Sub) -> bool {
    let roots: crate::adapters::reads::FxSet<u32> = sub.reads.iter().map(|r| r.root).collect();
    // a context read with no tracked path (used whole) must be the same value
    for (i, x) in &sub.contexts {
        if roots.contains(i) { continue; }
        match context_now(*i) { Some(y) if same_value(x, &y) || shallow_same(x, &y) => {}, None if *i == u32::MAX => {}, _ => return false }
    }
    for r in &sub.reads {
        let Some(mut v) = context_now(r.root) else { return false };
        for k in &r.path() { v = follow(&v, k); }
        if !same_answer(&v, &r.answer) { return false; }
    }
    true
}
thread_local! {
    static SUBS: RefCell<crate::adapters::reads::FxMap<String, Sub>> = RefCell::new(Default::default());
    static OLD_SUBS: RefCell<crate::adapters::reads::FxMap<String, Sub>> = RefCell::new(Default::default());
    static CHANGED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static CHANGED_NOW: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static ALL_CHANGED: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    static ALL_NOW: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    // the subtrees recorded inside each subtree being recorded now (innermost last); outside any, they go to SUBS
    static OPEN: RefCell<Vec<crate::adapters::reads::FxMap<String, Sub>>> = const { RefCell::new(Vec::new()) };
    // subtrees reused this pass: every path under one counts as seen
    static KEPT: RefCell<crate::adapters::reads::FxSet<String>> = RefCell::new(Default::default());
}
fn inside_or_at(p: &str, q: &str) -> bool { q == p || (q.len() > p.len() && q.starts_with(p) && matches!(q.as_bytes()[p.len()], b'/' | b':')) }
/// a full pass starts: what changed since the last one decides which subtrees may be reused in it
/// a subtree recorded or reused this pass: kept inside the subtree being recorded around it, else at the top
fn keep_sub(path: &str, sub: Sub) {
    let sub = Some(sub);
    let rest = OPEN.with(|o| { let mut o = o.borrow_mut(); match o.last_mut() { Some(m) => { m.insert(path.to_owned(), sub.unwrap()); None } None => sub } });
    if let Some(sub) = rest { SUBS.with(|s| s.borrow_mut().insert(path.to_owned(), sub)); }
}
/// subtrees recorded under a path whose render failed: their nodes were discarded, so they are not reused
fn drop_subs_under(path: &str) {
    let gone = |m: &mut crate::adapters::reads::FxMap<String, Sub>| m.retain(|k, _| !inside_or_at(path, k));
    OPEN.with(|o| { if let Some(m) = o.borrow_mut().last_mut() { gone(m) } });
    SUBS.with(|s| gone(&mut s.borrow_mut()));
}
fn subs_begin() {
    crate::adapters::reads::clear_origins();
    OLD_SUBS.with(|o| SUBS.with(|s| { let n = s.borrow().len(); *o.borrow_mut() = std::mem::take(&mut *s.borrow_mut()); s.borrow_mut().reserve(n); }));
    CHANGED.with(|c| CHANGED_NOW.with(|n| *n.borrow_mut() = std::mem::take(&mut *c.borrow_mut())));
    ALL_NOW.with(|a| a.set(ALL_CHANGED.with(|c| c.replace(false))));
}
fn render_memo(wrapper: &V, props: &V, rf: &V, path: &str, out: &mut Vec<Node>, track: &mut Track) -> Result<(), V> {
    let ty = field(wrapper, "type");
    let compare = field(wrapper, "compare");
    render_reusable(wrapper, ty, compare, props, rf, path, out, track)
}
thread_local! { static DIRECT: Cell<bool> = const { Cell::new(false) }; }
/// a function component is pure (React's rule): with the same props, the same reads and no state change inside, it
/// renders the same, so it is reused like a memo with no compare. AO_PURE=0 turns this off.
/// the element itself is a keyed item of a list (path .../k<key>:<Type>): where one change fans out to many siblings
fn keyed_item(here: &str) -> bool { let seg = here.rsplit('/').next().unwrap_or(""); seg.starts_with('k') && seg.matches(':').count() == 1 }
fn pure_on() -> bool { thread_local! { static ON: bool = std::env::var("AO_PURE").map_or(true, |v| v != "0"); } ON.with(|o| *o) }
fn render_reusable(wrapper: &V, ty: V, compare: V, props: &V, rf: &V, path: &str, out: &mut Vec<Node>, track: &mut Track) -> Result<(), V> {
    if !matches!(ty, V::Func(_)) || !matches!(rf, V::Null | V::Undef) {
        return render_type(&ty, props, rf, path, out, track);
    }
    if !ALL_NOW.with(|a| a.get()) {
        if let Some(old) = OLD_SUBS.with(|o| o.borrow_mut().remove(path)) {
            let changed = CHANGED_NOW.with(|c| c.borrow().iter().any(|q| inside_or_at(path, q)));
            let same_context = reads_hold(&old);
            if !changed && same_context && same_value(&old.memo, wrapper) && same_value(&old.ty, &ty) {
                // the same props, value for value: a pure compare can only say equal, so it isn't called
                let equal = shallow_same(&old.props, props) || match compare.clone() {
                    f @ V::Func(_) => truthy(&call(&f, &[old.props.clone(), props.clone()])?),
                    V::Null | V::Undef => equal_props(&old.props, props),
                    _ => false,
                };
                if equal {
                    // its paths count as seen, and as rendered for any recording around it; its inner subtrees stay reusable
                    if SEEN.with(|s| s.borrow().contains(&path_hash(path))) { track.ambiguous = true; }
                    KEPT.with(|k| k.borrow_mut().insert(path.to_owned()));
                    // positions inside a reused subtree are not tracked: no single-node patches there this frame
                    track.ambiguous = true;
                    crate::adapters::reads::replay(&old.reads);
                    out.extend(old.nodes.iter().cloned());
                    keep_sub(path, Sub { props: props.clone(), ..old });
                    return Ok(());
                }
                OLD_SUBS.with(|o| o.borrow_mut().extend(old.children));
            } else {
                OLD_SUBS.with(|o| o.borrow_mut().extend(old.children));
            }
        }
    }
    let leaves_on = track.enabled;
    if let Some((nodes, previous)) = track.previous.as_mut().filter(|_| leaves_on) {
        if let Some(mut old) = previous.remove(path) {
            let same_context = CONTEXTS.with(|c| {
                let c = c.borrow();
                c.len() == old.contexts.len() && c.iter().zip(&old.contexts)
                    .all(|((i, x), (j, y))| i == j && same_value(x, y))
            });
            if same_context && old.memo.as_ref().is_some_and(|m| same_value(m, wrapper))
                && same_value(&old.ty, &ty) && same_value(&old.rf, rf) {
                let equal = match field(wrapper, "compare") {
                    f @ V::Func(_) => truthy(&call(&f, &[old.props.clone(), props.clone()])?),
                    V::Null | V::Undef => equal_props(&old.props, props),
                    _ => false,
                };
                if equal {
                    let mut level = nodes;
                    for &i in &old.parents {
                        let Some(Node::Tag { kids, .. }) = level.get_mut(i) else { return Err(type_error("Invalid memo parent")); };
                        level = kids;
                    }
                    let node = level.get_mut(old.index).ok_or_else(|| type_error("Invalid memo field"))?;
                    old.parents.clone_from(&track.parents);
                    old.index = out.len();
                    out.push(std::mem::replace(node, Node::Text(String::new())));
                    track.seen(path);
                    track.leaves.insert(path.to_owned(), old);
                    return Ok(());
                }
            }
        }
    }
    let (start, epoch) = (out.len(), track.boundaries);
    OPEN.with(|o| o.borrow_mut().push(Default::default())); CTX_READS.with(|r| { let d = CONTEXTS.with(|c| c.borrow().len()); r.borrow_mut().push((d, vec![])) }); crate::adapters::reads::begin(CONTEXTS.with(|c| c.borrow().len()));
    DIRECT.with(|d| d.set(true));
    let rendered = render_type(&ty, props, rf, path, out, track);
    let reads = crate::adapters::reads::end();
    let children = OPEN.with(|o| o.borrow_mut().pop().unwrap_or_default());
    let ctx_now = CTX_READS.with(|r| r.borrow_mut().pop().map(|x| x.1).unwrap_or_default());
    rendered?;
    keep_sub(path, Sub { memo: wrapper.clone(), ty: ty.clone(), props: props.clone(), contexts: ctx_now, reads, nodes: out[start..].to_vec(), children });
    if track.enabled && track.boundaries == epoch + 1 && out.len() == start + 1 {
        track.leaves.insert(path.to_owned(), Leaf {
            ty, props: props.clone(), rf: rf.clone(), memo: Some(wrapper.clone()),
            contexts: CONTEXTS.with(|c| c.borrow().clone()),
            parents: track.parents.clone(), index: start,
        });
    }
    Ok(())
}

/// a function component at its place, then what it renders: rendered as React would in this pass (new, updated, or under
/// a parent that rendered) it renders into its other copy, which stands after (LANES)
fn component(ty: &V, props: &V, rf: &V, here: &str, out: &mut Vec<Node>, track: &mut Track, f: impl Fn() -> R) -> Result<(), V> {
    track.seen(here);
    let parent = REAL.with(|r| r.borrow().last().copied().unwrap_or(false));
    let real = LANES.with(|l| {
        let mut l = l.borrow_mut();
        match l.get_mut(here) { None => { l.insert(here.to_string(), (false, None)); true } Some(e) => { let real = e.0 || parent; if real { *e = (false, Some(e.0)); } real } }
    });
    REAL.with(|r| r.borrow_mut().push(real));
    let r = render_hooks(here, f).and_then(|child| track.output(ty, props, rf, here, child, out));
    REAL.with(|r| r.borrow_mut().pop());
    r
}
/// one function component's render at its place: its hooks by call order, rendered again at once while it queues
/// updates on itself during its render (React's render-phase updates)
fn render_hooks(here: &str, f: impl Fn() -> R) -> R {
    for _ in 0..25 {
        AGAIN.with(|a| a.set(false));
        AT.with(|t| t.borrow_mut().push((here.to_string(), 0)));
        let r = f();
        AT.with(|t| t.borrow_mut().pop());
        if r.is_err() || !AGAIN.with(|a| a.get()) { return r; }
    }
    Err(error("Error", "Too many re-renders. React limits the number of renders to prevent an infinite loop."))
}
fn render_type(ty: &V, props: &V, rf: &V, here: &str, out: &mut Vec<Node>, track: &mut Track) -> Result<(), V> {
    // A nested component or ref has its own lifetime. Its parent cannot be
    // replaced directly without reconciling that lifetime.
    if !matches!(ty, V::Str(_)) { track.boundaries += 1; }
    match ty {
        V::Str(t) if &**t == FRAGMENT => render_node(&field(props, "children"), here, out, track),
        V::Str(t) if &**t == STRICT => {
            STRICT_AT.with(|p| p.borrow_mut().push(here.to_string()));
            render_node(&field(props, "children"), here, out, track)
        }
        V::Str(t) if &**t == ACTIVITY => {
            if to_str(&field(props, "mode")).ok().as_deref() != Some("hidden") {
                if WAS_HIDDEN.with(|w| w.borrow_mut().remove(here)) { drop_subs_under(here); }
                return render_node(&field(props, "children"), here, out, track);
            }
            WAS_HIDDEN.with(|w| w.borrow_mut().insert(here.to_string()));
            // hidden: effects under it clean up once and wait (use_effect queues them again, run when shown)
            hide_effects_under(here)?;
            HIDDEN_AT.with(|p| p.borrow_mut().push(here.to_string()));
            let mut kids = vec![];
            render_node(&field(props, "children"), here, &mut kids, track)?;
            out.push(Node::Tag { tag: HIDDEN.into(), props: vec![], kids: kids.into() });
            Ok(())
        }
        V::Str(t) => {
            let mut kids = vec![];
            if track.enabled { track.parents.push(out.len()); }
            let result = render_node(&field(props, "children"), here, &mut kids, track);
            if track.enabled { track.parents.pop(); }
            result?;
            #[allow(unused_mut)]
            let mut ps: Vec<(String, V)> = if let V::Obj(o) = props { let o = o.borrow(); o.keys.iter().zip(&o.vals).filter(|(k, _)| &***k != "children").map(|(k, x)| (k.to_string(), x.clone())).collect() } else { vec![] };
            // an object ref on a host element holds that element (with the code editor: what useCodeMirror appends
            // the editor to); the node keeps the ref so egui can draw what was appended
            #[cfg(feature = "code-editor")]
            let held = if let V::Obj(r) = rf { if r.borrow().get("current").is_some() && crate::adapters::dnd::connected_to(rf).is_empty() { r.borrow_mut().set("current", host_element(here, t)); ps.push(("ref".into(), rf.clone())); true } else { false } } else { false };
            #[cfg(not(feature = "code-editor"))]
            let held = false;
            // otherwise a host element's ref: its handle, and the ref stays on the node so a drawing adapter knows which
            // element a library connected it to (react-dnd's connectors, adapters/dnd.rs)
            if !held && matches!(rf,V::Obj(_) | V::Func(_)) {
                track.seen(here);
                track.boundaries += 1;
                attach_ref(rf,here,t,&ps)?;
                ps.push(("ref".into(),rf.clone()));
                ps.push(("$$aoPlace".into(),s(here)));
            }
            out.push(Node::Tag { tag: t.to_string(), props: ps, kids: kids.into() }); Ok(())
        }
        // React 19 hands a function component its ref as a prop (MUI's components put it on their root element)
        V::Func(_) => {
            if !DIRECT.with(|d| d.replace(false)) && pure_on() && matches!(rf, V::Null | V::Undef) && keyed_item(here) {
                track.boundaries -= 1;
                return render_reusable(ty, ty.clone(), V::Null, props, rf, here, out, track);
            }
            component(ty, props, rf, here, out, track, || call(ty, &[with_ref(props, rf)]))
        }
        _ => match tag_of(ty).as_deref() {
            Some("ao.memo") => render_memo(ty, props, rf, here, out, track),
            Some("ao.forward_ref") => component(ty, props, rf, here, out, track, || call(&field(ty, "render"), &[props.clone(), rf.clone()])),
            Some("ao.provider") => {
                let id = context_id(&field(ty, "_context")).unwrap_or(u32::MAX);
                CONTEXTS.with(|c| c.borrow_mut().push((id, field(props, "value"))));
                let r = render_node(&field(props, "children"), here, out, track);
                CONTEXTS.with(|c| c.borrow_mut().pop());
                r
            }
            Some("ao.consumer") => { let v = use_context(&field(ty, "_context")); let r = call(&field(props, "children"), &[v])?; render_node(&r, here, out, track) }
            _ if component_class(ty).is_some() => {
                let c = component_class(ty).unwrap();
                track.seen(here);
                AT.with(|t| t.borrow_mut().push((here.to_string(), 0)));
                let r = render_class(&c, props);
                AT.with(|t| t.borrow_mut().pop());
                let (inst, child) = r?;
                let start = out.len();
                // Keep error boundaries on the ordinary reconciliation path.
                let enabled = track.enabled;
                track.enabled = false;
                let result = render_node(&child, here, out, track);
                track.enabled = enabled;
                match (result, crate::model::react_error_handler(c.id)) {
                    (Err(err), Some(derive)) => {
                        // Discard the partial subtree. A failure in the fallback belongs
                        // to the next ancestor, never to this boundary.
                        out.truncate(start);
                        drop_subs_under(here);
                        let patch = derive(&[], std::slice::from_ref(&err))?;
                        let state = merge_maps(&arr(vec![field(&inst, "state"), patch]))?;
                        put(&inst, &s("state"), state)?;
                        let render = c.method("render").ok_or_else(|| type_error("missing boundary render"))?;
                        let fallback = render(&[], std::slice::from_ref(&inst))?;
                        track.enabled = false;
                        let result = render_node(&fallback, here, out, track);
                        track.enabled = enabled;
                        result?;
                        if let Some(caught) = c.method("componentDidCatch") {
                            caught(&[], &[inst, err, obj(vec![("componentStack", s(here))])])?;
                        }
                        Ok(())
                    }
                    (other, _) => other,
                }
            }
            _ => Err(type_error(&format!("Element type is invalid: {} (under {})", if matches!(ty, V::Undef) { "undefined".to_string() } else { type_name(ty) }, here))),
        },
    }
}

// a class component (class X extends React.Component | PureComponent): the model's class an element's type names
fn component_class(ty: &V) -> Option<Rc<Class>> {
    // the class as a value (class_value: an object carrying its class), or the model's {"@type": "class", class} form
    let own = if let V::Obj(o) = ty { o.borrow().class_of.clone() } else { None };
    let c = match own {
        Some(c) => c,
        None => {
            if !matches!(field(ty, "@type"), V::Str(t) if &*t == "class") { return None; }
            crate::model::class(&to_str(&field(ty, "class")).ok()?)?
        }
    };
    matches!(c.base(), Some("react.Component" | "react.PureComponent")).then_some(c)
}
// one render of a class component: its instance made once for its place in the tree (new C(props)), this.props the
// element's props, this.setState merging into this.state (a function of the state and props, or the part to merge) and
// asking for another pass, as React's Component does; answers what its render() gives
fn render_class(c: &Rc<Class>, props: &V) -> Result<(V, V), V> {
    let made = slot(|| Ok(V::Undef))?;
    let inst = if made.is_undefined_v() {
        let inst = class_new(c.clone(), &[props.clone()])?;
        let (path, i) = here();
        SLOTS.with(|m| { if let Some(xs) = m.borrow_mut().get_mut(&path) { xs[i - 1] = inst.clone(); } });
        let V::Obj(owner) = &inst else { return Err(type_error("Invalid component instance")); };
        let weak = Rc::downgrade(owner);
        put(&inst, &s("setState"), native(move |args| {
            let Some(owner) = weak.upgrade() else { return Ok(V::Undef); };
            let me = V::Obj(owner);
            let old = field(&me, "state");
            let part = match arg(args, 0) { f @ V::Func(_) => call(&f, &[old.clone(), field(&me, "props")])?, x => x };
            if let V::Obj(p) = &part {
                let mut next = Obj::default();
                if let V::Obj(o) = &old { let o = o.borrow(); for (k, x) in o.keys.iter().zip(&o.vals) { next.set(k, x.clone()); } }
                let p = p.borrow(); for (k, x) in p.keys.iter().zip(&p.vals) { next.set(k, x.clone()); }
                put(&me, &s("state"), V::Obj(Rc::new(crate::rt::Marked::new(next))))?;
                invalidate();
            }
            if let f @ V::Func(_) = arg(args, 1) { call(&f, &[])?; }
            Ok(V::Undef)
        }))?;
        // holds nothing of the instance: a function on it that held it would keep it (and all it reaches) forever
        put(&inst, &s("forceUpdate"), native(move |_| { invalidate(); Ok(V::Undef) }))?;
        inst
    } else { made };
    put(&inst, &s("props"), props.clone())?;
    let child = match c.method("render") { Some(f) => f(&[], std::slice::from_ref(&inst))?, None => V::Null };
    Ok((inst, child))
}

/// render an element to host nodes: effects run after each pass (their cleanups first), again while state changes
pub fn render(root: &V) -> Result<Vec<Node>, V> { render_with(root, true) }
/// render once (effects: false, as a server render does: no effects, no updates), or to rest (effects: true)
pub fn render_with(root: &V, effects: bool) -> Result<Vec<Node>, V> {
    render_passes(root, effects, &mut Track::default(), None)
}

#[cfg(feature = "ui-egui")]
pub(crate) fn render_mounted(root: &V, prior: Option<(Rc<Vec<Node>>, Leaves)>) -> Result<(Vec<Node>, Leaves, bool), V> {
    let mut track = Track { enabled: true, ..Default::default() };
    // a fresh mount reuses nothing from another tree (TODO for the port: keep the reuse table in the mount, not per thread)
    if prior.is_none() { SUBS.with(|s| s.borrow_mut().clear()); OLD_SUBS.with(|s| s.borrow_mut().clear()); DEFAULTS.with(|d| d.borrow_mut().clear()); }
    let patch = prior.and_then(|(nodes, mut leaves)| {
        let path = OWNER.with(|p| p.take())?;
        let nodes = Rc::try_unwrap(nodes).ok()?;
        let Some(leaf) = leaves.remove(&path) else {
            track.previous = Some((nodes, leaves));
            return None;
        };
        track.leaves = leaves;
        Some((nodes, path, leaf))
    });
    let nodes = render_passes(root, true, &mut track, patch)?;
    if track.ambiguous { track.leaves.clear(); }
    Ok((nodes, track.leaves, track.keep_labels))
}

// Reuse the mounted sibling nodes in place. Only leaf owners are eligible,
// so no prior descendant slots, effects or handles need to be removed.
fn update_leaf(mut nodes: Vec<Node>, path: String, leaf: Leaf, track: &mut Track) -> Result<Vec<Node>, V> {
    let mut level = &mut nodes;
    for &i in &leaf.parents {
        let Some(Node::Tag { kids, .. }) = level.get_mut(i) else { return Err(type_error("Invalid mounted parent")); };
        level = kids;
    }
    if leaf.index >= level.len() { return Err(type_error("Invalid mounted field")); }
    let mut next = Vec::new();
    let saved = CONTEXTS.with(|c| c.replace(leaf.contexts.clone()));
    let mut local = Track::default();
    let result = render_type(&leaf.ty, &leaf.props, &leaf.rf, &path, &mut next, &mut local);
    CONTEXTS.with(|c| c.replace(saved));
    result?;
    if next.len() == 1 && local.boundaries == 1 {
        // A childless input with an unchanged primitive ID cannot change the
        // name or location of any indexed label, including ancestor text.
        let input_id = |node: &Node| match node {
            Node::Tag { tag, props, kids } if tag == "input" && kids.is_empty() =>
                match props.iter().find(|(k, _)| k == "id").map(|(_, v)| v) {
                    Some(V::Str(s)) => Some(Some(s.clone())),
                    None => Some(None),
                    _ => None,
                },
            _ => None,
        };
        let old_id = input_id(&level[leaf.index]);
        track.keep_labels = old_id.is_some() && old_id == input_id(&next[0]);
        level[leaf.index] = next.pop().unwrap();
        track.leaves.insert(path, leaf);
    } else {
        // A shape change can shift sibling indices. Rebuild the index on the next pass.
        level.splice(leaf.index..=leaf.index, next);
        track.leaves.clear();
    }
    Ok(nodes)
}

fn render_passes(root: &V, effects: bool, track: &mut Track, mut patch: Option<(Vec<Node>, String, Leaf)>) -> Result<Vec<Node>, V> {
    // Markup and standalone renders share hook slots with egui. Invalidate
    // before running user code so a failed render cannot revive stale handlers.
    #[cfg(feature = "ui-egui")]
    super::egui::reset_tree();
    let mut last: Option<Vec<Node>> = None;
    for _ in 0..50 {
        DIRTY.with(|d| d.set(false));
        OWNER.with(|p| p.take());
        let partial = patch.is_some();
        // a later pass may reuse the memoized parts of the pass before it (its nodes and leaves)
        if !partial && track.previous.is_none() && track.enabled { if let Some(prev) = last.take() { track.previous = Some((prev, std::mem::take(&mut track.leaves))); } }
        let result = if let Some((nodes, path, leaf)) = patch.take() {
            update_leaf(nodes, path, leaf, track)
        } else {
            track.keep_labels = false;
            track.leaves.clear();
            SEEN.with(|s| s.borrow_mut().clear()); KEPT.with(|k| k.borrow_mut().clear()); OPEN.with(|o| o.borrow_mut().clear());
            subs_begin();
            let mut out = vec![];
            let r = render_node(root, "", &mut out, track).map(|_| out);
                    r
        };
        track.previous = None;
        let out = result.inspect_err(|_| EFFECTS.with(|q| q.borrow_mut().clear()))?;
        if !effects { EFFECTS.with(|e| e.borrow_mut().clear()); return Ok(out); }
        if !partial {
            // a component no longer in the tree: its effects clean up and its slots go
            // Reuse the hash table capacity. Release every borrow before callbacks.
            let kept = KEPT.with(|k| std::mem::take(&mut *k.borrow_mut()));
            let (stale, gone) = SEEN.with(|s| {
                let seen = s.borrow();
                // a path is under a reused subtree when one of its prefixes (cut before a '/' or ':') is one
                // rolling hash over each prefix: one pass per path (a reused subtree's own path is checked as a prefix too)
                fn roll(h: u64, b: u8) -> u64 { (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3) }
                let whole = |k: &str| k.bytes().fold(0xcbf2_9ce4_8422_2325u64, roll);
                let kept_h: crate::adapters::reads::FxSet<u64> = kept.iter().map(|k| whole(k)).collect();
                // one pass over a path: where its reused-subtree prefix ends (the separator after it), or that it is a
                // reused subtree itself, or else its whole hash (the same hash SEEN keeps), so no path is hashed twice
                let at = |k: &str| -> At {
                    if kept_h.is_empty() { return At::Other(path_hash(k)); }
                    let mut h = 0xcbf2_9ce4_8422_2325u64;
                    for (i, b) in k.bytes().enumerate() { if (b == b'/' || b == b':') && kept_h.contains(&h) { return At::Inside(i); } h = roll(h, b); }
                    if kept_h.contains(&h) { At::Kept } else { At::Other(h) }
                };
                let seen = |h: u64| seen.contains(&h);
                let stale = HANDLES.with(|h| sweep(&h.borrow(), &seen, &at));
                let gone = SLOTS.with(|m| sweep(&m.borrow(), &seen, &at));
                (stale, gone)
            });
            for k in stale { if let Some((_,rf))=HANDLES.with(|h| h.borrow_mut().remove(&k)) { detach(&rf)?; } }
            for p in gone { LANES.with(|l| l.borrow_mut().remove(&p)); if let Some(xs) = SLOTS.with(|m| m.borrow_mut().remove(&p)) { for x in xs { drop_slot(&x); if let f @ V::Func(_) = field(&x, "cleanup") { call(&f, &[])?; } } } }
        }
            let effects = post_order(EFFECTS.with(|e| std::mem::take(&mut *e.borrow_mut())));
            let (strict_at, hidden_at) = (STRICT_AT.with(|p| std::mem::take(&mut *p.borrow_mut())), HIDDEN_AT.with(|p| std::mem::take(&mut *p.borrow_mut())));
            // an effect under a hidden Activity waits until it is shown (its cell stays unran, so it is queued again)
            let effects: Vec<_> = if hidden_at.is_empty() { effects } else { effects.into_iter().filter(|(p, _, e)| { let keep = !under(&hidden_at, p); if !keep { let _ = put(&field(e, "cell"), &s("ran"), V::Undef); } keep }).collect() };
        // layout effects first (all their cleanups, then their runs), then the after-commit ones
        let (layout, passive): (Vec<_>, Vec<_>) = effects.into_iter().partition(|(_, _, e)| matches!(field(e, "layout"), V::Bool(true)));
        for effects in [layout, passive] {
        for (_, _, e) in &effects { let cell = field(e, "cell"); if let f @ V::Func(_) = field(&cell, "cleanup") { call(&f, &[])?; } }
        for (p, _, e) in &effects {
            let cell = field(e, "cell");
            let first = field(&cell, "ran").is_undefined_v();
            let mut r = call(&field(e, "run"), &[])?;
            // StrictMode replays a mounting effect: cleanup, then run again
            if first && !strict_at.is_empty() && under(&strict_at, p) { if let f @ V::Func(_) = &r { call(f, &[])?; } r = call(&field(e, "run"), &[])?; }
            put(&cell, &s("cleanup"), r)?; put(&cell, &s("ran"), V::Bool(true))?;
        }
        }
            if !DIRTY.with(|d| d.get()) { return Ok(out); }
        if track.enabled { last = Some(out.clone()); }
    }
    Err(error("Error", "Too many re-renders. React limits the number of renders to prevent an infinite loop."))
}

/// an Activity turning hidden: every effect mounted under it cleans up once and is marked unran
fn hide_effects_under(here: &str) -> Result<(), V> {
    let place = [here.to_string()];
    let cells: Vec<V> = SLOTS.with(|m| m.borrow().iter().filter(|(k, _)| under(&place, k)).flat_map(|(_, xs)| xs.clone()).collect());
    for c in cells {
        if field(&c, "ran").is_undefined_v() { continue; }
        if let V::Bool(true) = field(&c, "ran") {
            if let f @ V::Func(_) = field(&c, "cleanup") { call(&f, &[])?; }
            put(&c, &s("cleanup"), V::Undef)?; put(&c, &s("ran"), V::Undef)?;
        }
    }
    Ok(())
}
fn path_hash(p: &str) -> u64 { p.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)) }
/// where a table's path stands against this pass's reused subtrees
enum At { Inside(usize), Kept, Other(u64) }
/// the paths of a table not rendered this pass: a path under a reused subtree is kept, and the whole run of paths
/// under it ("<subtree>/..." or "<subtree>:...") is stepped over at once
fn sweep<T>(m: &std::collections::BTreeMap<String, T>, seen: &dyn Fn(u64) -> bool, at: &dyn Fn(&str) -> At) -> Vec<String> {
    use std::ops::Bound::{Included, Unbounded};
    let (mut out, mut from): (Vec<String>, std::ops::Bound<String>) = (vec![], Unbounded);
    // one walk in order; the table is searched again only to step over a reused subtree's run of paths
    'seek: loop {
        for (k, _) in m.range::<String, _>((from, Unbounded)) {
            match at(k) {
                At::Kept => {}
                At::Inside(i) => {
                    // everything starting "<prefix><sep>" sorts below "<prefix><sep + 1>"
                    let mut next = k[..i].to_string(); next.push((k.as_bytes()[i] + 1) as char); from = Included(next);
                    continue 'seek;
                }
                At::Other(h) => if !seen(h) { out.push(k.clone()); },
            }
        }
        break;
    }
    out
}

// React commits a tree from the leaves up: a component's effects run after those of every component inside it (and
// in the order it declared them); effects come here in render order, a parent's before its children's
fn post_order(effects: Vec<(String, usize, V)>) -> Vec<(String, usize, V)> {
    let inside = |p: &str, q: &str| q.len() > p.len() && q.starts_with(p) && matches!(q.as_bytes()[p.len()], b'/' | b':');
    let (mut out, mut open): (Vec<(String, usize, V)>, Vec<Vec<(String, usize, V)>>) = (vec![], vec![]);
    for e in effects {
        // the open components this one is not inside are done: their effects go, innermost first
        while let Some(top) = open.last() { if top[0].0 == e.0 || inside(&top[0].0, &e.0) { break; } out.extend(open.pop().unwrap()); }
        match open.last_mut() { Some(top) if top[0].0 == e.0 => top.push(e), _ => open.push(vec![e]) }
    }
    while let Some(top) = open.pop() { out.extend(top); }
    out
}

// ---- markup, as react-dom/server's renderToStaticMarkup writes it ---------------------------------------------------
const VOID: &[&str] = &["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"];
fn escape(t: &str) -> String { t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#x27;") }
// React writes a prop under its own name, but for these aliases
fn attr_name(k: &str) -> String { match k { "className" => "class".into(), "htmlFor" => "for".into(), "httpEquiv" => "http-equiv".into(), "acceptCharset" => "accept-charset".into(), _ => k.to_string() } }
// the props React treats as boolean attributes (true: present and empty; false: absent)
const BOOLEAN: &[&str] = &["allowFullScreen", "async", "autoFocus", "autoPlay", "controls", "default", "defer", "disabled", "disablePictureInPicture", "disableRemotePlayback", "formNoValidate", "hidden", "loop", "noModule", "noValidate", "open", "playsInline", "readOnly", "required", "reversed", "scoped", "seamless", "itemScope", "checked", "multiple", "muted", "selected", "inert"];
fn css(v: &V) -> Result<String, V> {
    let V::Obj(o) = v else { return to_str(v) };
    let o = o.borrow(); let mut parts = vec![];
    for (k, x) in o.keys.iter().zip(&o.vals) {
        if matches!(x, V::Undef | V::Null | V::Bool(_)) { continue; }
        let name: String = if k.starts_with("--") { k.to_string() } else { k.chars().flat_map(|c| if c.is_ascii_uppercase() { vec!['-', c.to_ascii_lowercase()] } else { vec![c] }).collect() };
        let val = match x { V::Num(n) if *n != 0.0 && !UNITLESS.contains(&&**k) => format!("{}px", to_str(x)?), _ => to_str(x)? };
        parts.push(format!("{}:{}", name, val.trim()));
    }
    Ok(parts.join(";"))
}
const UNITLESS: &[&str] = &["flex", "flexGrow", "flexShrink", "fontWeight", "lineHeight", "opacity", "order", "zIndex", "zoom", "columnCount", "fillOpacity", "strokeOpacity", "gridRow", "gridColumn", "tabSize", "orphans", "widows"];
pub fn markup(nodes: &[Node]) -> Result<String, V> {
    let mut b = String::new();
    for nd in nodes {
        match nd {
            Node::Text(t) => b.push_str(&escape(t)),
            Node::Tag { tag, props, kids } => {
                b.push('<'); b.push_str(tag);
                let mut inner: Option<String> = None;
                // an input's checked and value come last (React writes them after the other props); the default ones stand
                // in for them when they are not given
                let mut props: Vec<(String, V)> = props.clone();
                if tag == "input" {
                    let take = |ps: &mut Vec<(String, V)>, k: &str| ps.iter().position(|(x, _)| x == k).map(|i| ps.remove(i).1);
                    let (c, dc, v, dv) = (take(&mut props, "checked"), take(&mut props, "defaultChecked"), take(&mut props, "value"), take(&mut props, "defaultValue"));
                    let c = c.filter(|x| !matches!(x, V::Undef | V::Null)).or(dc); let v = v.filter(|x| !matches!(x, V::Undef | V::Null)).or(dv);
                    if let Some(c) = c { props.push(("checked".into(), c)); }
                    if let Some(v) = v { props.push(("value".into(), v)); }
                }
                for (k, x) in &props {
                    if k.starts_with("on") && k.len() > 2 && k.as_bytes()[2].is_ascii_uppercase() { continue; }
                    if k == "dangerouslySetInnerHTML" { inner = Some(to_str(&field(x, "__html"))?); continue; }
                    if matches!(k.as_str(), "key" | "ref" | "$$aoPlace" | "suppressContentEditableWarning" | "suppressHydrationWarning" | "children") { continue; }
                    match x {
                        V::Undef | V::Null | V::Func(_) => {}
                        V::Bool(false) => if k.starts_with("aria-") || k.starts_with("data-") { b.push_str(&format!(" {}=\"false\"", k)); },
                        V::Bool(true) => if k.starts_with("aria-") || k.starts_with("data-") { b.push_str(&format!(" {}=\"true\"", k)); } else if BOOLEAN.contains(&k.as_str()) { b.push_str(&format!(" {}=\"\"", attr_name(k))); },
                        _ if BOOLEAN.contains(&k.as_str()) => if truthy(x) { b.push_str(&format!(" {}=\"\"", attr_name(k))); },
                        _ if k == "style" => { let c = css(x)?; if !c.is_empty() { b.push_str(&format!(" style=\"{}\"", escape(&c))); } }
                        _ => b.push_str(&format!(" {}=\"{}\"", attr_name(k), escape(&to_str(x)?))),
                    }
                }
                if VOID.contains(&tag.as_str()) { b.push_str("/>"); continue; }
                b.push('>');
                match inner { Some(h) => b.push_str(&h), None => b.push_str(&markup(kids)?) }
                b.push_str(&format!("</{}>", tag));
            }
        }
    }
    Ok(b)
}
/// render(element) to markup: the check against react-dom/server (convert/test/rust-ui-native.test.mjs)
/// (one pass, as react-dom/server renders: effects don't run)
/// unmount everything rendered: each effect's cleanup runs and every component's state is dropped
pub fn unmount() -> Result<(), V> {
    #[cfg(feature="ui-egui")]
    { super::egui::reset_tree(); super::dnd_egui::reset(); }
    super::dnd::reset();
    EFFECTS.with(|q| q.borrow_mut().clear());
    WAS_HIDDEN.with(|w| w.borrow_mut().clear());
    LANES.with(|l| l.borrow_mut().clear());
    SUBS.with(|x| x.borrow_mut().clear()); OLD_SUBS.with(|x| x.borrow_mut().clear()); KEPT.with(|x| x.borrow_mut().clear());
    CHANGED.with(|x| x.borrow_mut().clear()); CHANGED_NOW.with(|x| x.borrow_mut().clear()); SEEN.with(|x| x.borrow_mut().clear());
    CTX_READS.with(|x| x.borrow_mut().clear()); DEFAULTS.with(|x| x.borrow_mut().clear());
    OWNER.with(|x| x.take()); DIRTY.with(|x| x.set(false)); ALL_CHANGED.with(|x| x.set(true)); ALL_NOW.with(|x| x.set(true));
    let mut result = Ok(());
    let all = SLOTS.with(|m| std::mem::take(&mut *m.borrow_mut()));
    for (_,rf) in HANDLES.with(|h| std::mem::take(&mut *h.borrow_mut())).into_values() {
        result = result.and(detach(&rf));
    }
    for x in all.into_values().flatten() {
        drop_slot(&x);
        if let f @ V::Func(_) = field(&x, "cleanup") {
            result = result.and(call(&f, &[]).map(|_| ()));
        }
    }
    result
}
pub fn render_markup(root: &V) -> R { let nodes = render_with(root, false)?; SLOTS.with(|m| { for x in m.borrow().values().flatten() { drop_slot(x); } m.borrow_mut().clear() }); LANES.with(|l| l.borrow_mut().clear()); Ok(s(&markup(&nodes)?)) }

thread_local! {
    // a host element's handle per place in the tree (one value for the element's life, as a DOM node is), and the
    // callback ref last given it (called again only when the ref changes, as React does)
    static HANDLES: RefCell<std::collections::BTreeMap<String, (V, V)>> = RefCell::new(Default::default());
}
/// the handle a host element's ref receives: its tag, its data-* attributes as dataset, and getBoundingClientRect
/// (the rectangle the drawing adapter last drew it in, adapters/dnd.rs keeps them)
fn attach_ref(rf: &V, here: &str, tag: &str, props: &[(String, V)]) -> Result<(), V> {
    let (handle, last) = HANDLES.with(|h| h.borrow().get(here).cloned()).unwrap_or_else(|| {
        let key = here.to_string();
        let rect = native(move |_| Ok(crate::adapters::dnd::rect_of(&key)));
        (obj(vec![("tagName", s(&tag.to_uppercase())), ("nodeName", s(&tag.to_uppercase())), ("getBoundingClientRect", rect), ("focus", native(|_| Ok(V::Undef)))]), V::Undef)
    });
    let dataset = obj(vec![]);
    for (k, x) in props { if let Some(d) = k.strip_prefix("data-") { let mut name = String::new(); let mut up = false; for c in d.chars() { if c == '-' { up = true; } else if up { name.extend(c.to_uppercase()); up = false; } else { name.push(c); } } put(&dataset, &s(&name), s(&to_str(x)?))?; } }
    put(&handle, &s("dataset"), dataset)?;
    put(&handle, &s("$$aoPlace"), s(here))?;
    if !same_value(&last,rf) { detach(&last)?; }
    match rf {
        V::Func(_) => { if !same_value(&last, rf) { call(rf, &[handle.clone()])?; } }
        _ => put(rf, &s("current"), handle.clone())?,
    }
    HANDLES.with(|h| h.borrow_mut().insert(here.to_string(), (handle, rf.clone())));
    Ok(())
}
/// Mark external changes that do not use a React setter.
pub fn invalidate() {
    ALL_CHANGED.with(|c| c.set(true));
    OWNER.with(|p| p.take());
    DIRTY.with(|d| d.set(true));
}
fn mark_owner(path: &str) {
    CHANGED.with(|c| c.borrow_mut().push(path.to_owned()));
    let pending = DIRTY.with(|d| d.replace(true));
    OWNER.with(|p| {
        let mut owner = p.borrow_mut();
        if !pending { *owner = Some(path.to_owned()); }
        else if owner.as_deref() != Some(path) { *owner = None; }
    });
}
pub fn dirty() -> bool { DIRTY.with(|d| d.get()) }
fn detach(rf:&V)->Result<(),V> {
    match rf {
        V::Func(_) => { call(rf,&[V::Null])?; }
        V::Obj(_) => { put(rf,&s("current"),V::Null)?; }
        _ => {}
    }
    Ok(())
}

// ---- several roots: each mounted tree keeps its own state, as several createRoot calls do in React ----------------
// A program may draw more than one tree (two forms in two panels). Everything kept per tree (hook slots, update
// marks, reusable subtrees, ref handles, the drawn host tree, drag and drop handlers) belongs to the tree being drawn:
// enter_root parks the state of the tree drawn before and brings back this one's. With one tree nothing moves, so a
// single form pays nothing. An update made outside any render while another tree was active (a timer) moves the
// stray-update epoch on: each parked tree renders fully the next time it is entered, so it is never missed.
/// the state of one mounted tree, parked while another tree is drawn
#[derive(Default)]
pub(crate) struct Mount {
    slots: std::collections::BTreeMap<String, Vec<V>>,
    seen: crate::adapters::reads::FxSet<u64>,
    lanes: crate::adapters::reads::FxMap<String, (bool, Option<bool>)>,
    effects: Vec<(String, usize, V)>,
    owner: Option<String>,
    dirty: bool,
    ctx_reads: Vec<(usize, Vec<(u32, V)>)>,
    defaults: crate::adapters::reads::FxMap<u32, V>,
    subs: crate::adapters::reads::FxMap<String, Sub>,
    old_subs: crate::adapters::reads::FxMap<String, Sub>,
    changed: Vec<String>,
    changed_now: Vec<String>,
    all_changed: bool,
    all_now: bool,
    kept: crate::adapters::reads::FxSet<String>,
    handles: std::collections::BTreeMap<String, (V, V)>,
    was_hidden: std::collections::BTreeSet<String>,
    #[cfg(feature = "ui-egui")]
    tree: super::egui::MountPart,
    dnd: super::dnd::MountPart,
    #[cfg(feature = "ui-egui")]
    dnd_egui: super::dnd_egui::MountPart,
    epoch: u64,
}
impl Mount {
    /// a tree not drawn yet: as the thread's state starts (every subtree counts as changed)
    fn fresh() -> Mount { Mount { all_changed: true, all_now: true, ..Default::default() } }
    /// swap every per-tree value with the thread's
    fn exchange(&mut self) {
        SLOTS.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut self.slots));
        SEEN.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut self.seen));
        LANES.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut self.lanes));
        EFFECTS.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut self.effects));
        OWNER.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut self.owner));
        DIRTY.with(|x| self.dirty = x.replace(self.dirty));
        CTX_READS.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut self.ctx_reads));
        DEFAULTS.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut self.defaults));
        SUBS.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut self.subs));
        OLD_SUBS.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut self.old_subs));
        CHANGED.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut self.changed));
        CHANGED_NOW.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut self.changed_now));
        ALL_CHANGED.with(|x| self.all_changed = x.replace(self.all_changed));
        ALL_NOW.with(|x| self.all_now = x.replace(self.all_now));
        KEPT.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut self.kept));
        HANDLES.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut self.handles));
        WAS_HIDDEN.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut self.was_hidden));
        #[cfg(feature = "ui-egui")]
        super::egui::exchange_mount(&mut self.tree);
        super::dnd::exchange_mount(&mut self.dnd);
        #[cfg(feature = "ui-egui")]
        super::dnd_egui::exchange_mount(&mut self.dnd_egui);
    }
}
thread_local! {
    // the tree whose state is the thread's now (0: the first tree drawn, or none), and the others' parked state
    static ACTIVE_ROOT: Cell<usize> = const { Cell::new(0) };
    static ACTIVE_EPOCH: Cell<u64> = const { Cell::new(0) };
    static PARKED: RefCell<crate::adapters::reads::FxMap<usize, Mount>> = RefCell::new(Default::default());
    // moves on when an update lands outside any render while more than one tree is mounted
    static STRAY: Cell<u64> = const { Cell::new(0) };
}
/// the key a root element is known by: its object's address (a root stays one object for its life)
pub fn root_key(root: &V) -> usize { match root { V::Obj(o) => Rc::as_ptr(o) as *const u8 as usize, V::Arr(a) => Rc::as_ptr(a) as *const u8 as usize, V::Func(f) => Rc::as_ptr(f) as *const u8 as usize, _ => 0 } }
/// make `key`'s tree the thread's (the one drawn, rendered and updated now), parking the tree that was
pub fn enter_root(key: usize) {
    let active = ACTIVE_ROOT.with(|a| a.get());
    if active == key { return; }
    // the first tree takes the thread's state as it is (nothing to park)
    if active == 0 && PARKED.with(|p| p.borrow().is_empty()) && SLOTS.with(|m| m.borrow().is_empty()) && HANDLES.with(|h| h.borrow().is_empty()) {
        ACTIVE_ROOT.with(|a| a.set(key)); ACTIVE_EPOCH.with(|e| e.set(STRAY.with(|s| s.get()))); return;
    }
    let mut out = Mount::fresh();
    out.exchange();
    out.epoch = ACTIVE_EPOCH.with(|e| e.get());
    let mut next = PARKED.with(|p| { let mut p = p.borrow_mut(); if active != 0 { p.insert(active, out); } p.remove(&key) }).unwrap_or_else(Mount::fresh);
    let stray = STRAY.with(|s| s.get());
    let missed = next.epoch != stray;
    next.exchange();
    ACTIVE_ROOT.with(|a| a.set(key));
    ACTIVE_EPOCH.with(|e| e.set(stray));
    // an update for this tree may have landed while another was active: render it whole
    if missed { invalidate(); }
}
/// the tree whose state is the thread's now (0: none yet): a state cell kept in egui's Memory is named with it, so two
/// trees with the same shape keep apart cells at the same place
pub(crate) fn active_root() -> usize { ACTIVE_ROOT.with(|a| a.get()) }
/// whether more than one tree is mounted on this thread
fn several_roots() -> bool { PARKED.with(|p| !p.borrow().is_empty()) }
/// unmount one tree (its effects clean up, its state goes), leaving the others mounted
pub fn unmount_root(key: usize) -> Result<(), V> {
    let was = ACTIVE_ROOT.with(|a| a.get());
    enter_root(key);
    let r = unmount();
    // the thread's state is now empty: the next tree entered brings its own back
    PARKED.with(|p| p.borrow_mut().remove(&key));
    if was != key || ACTIVE_ROOT.with(|a| a.get()) == key { ACTIVE_ROOT.with(|a| a.set(0)); }
    // with nothing parked, the next tree entered takes the (empty) thread state as the first tree does
    r
}
