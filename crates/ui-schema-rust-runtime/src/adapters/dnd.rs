// react-dnd's ports answered in Rust (crate feature "ui-native"; --ui native|egui): the drag and drop hooks (useDrag,
// useDrop, useDragLayer), DndProvider and the backends, over one drag and drop manager kept here, which does what
// dnd-core's does: sources and targets registered with handler ids (S0, T1 ... one counter), a drag that begins on the
// last source that can drag, is published once the pointer moves, hovers the targets under the pointer (calling each
// target's hover before the hovered list changes, as dnd-core's hover action does), drops on the targets that can take
// it (innermost first, each one's result or {} for the first) and ends. The monitors answer as dnd-core's do.
// A connector (drag, drop, preview) given a ref keeps it; the element that ref is put on is the source or target, and
// the drawing adapter (adapters/dnd_egui.rs) turns a person's pointer (or keys: keyboard sorting) into begin, hover,
// drop and end here. The HTML5 backend's order is kept: begin on drag start, publish on the next pointer move, hover
// on entering targets, and on release hover, drop, end.
// Written from react-dnd's and dnd-core's documented behaviour (v14), not translated from their source.
use crate::adapters::react;
use crate::rt::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

/// the libraries this adapter answers
pub const LIBRARIES: &[&str] = &["react-dnd", "dnd-core", "react-dnd-html5-backend", "react-dnd-touch-backend", "react-dnd-multi-backend", "rdndmb-html5-to-touch"];

#[derive(Clone, Copy, PartialEq)]
pub enum Role { Source, Target }

struct Drag { source: String, item: V, item_type: V, public: bool, targets: Vec<String>, drop_result: V, did_drop: bool, initial: Option<(f64, f64)>, client: Option<(f64, f64)>, initial_source: Option<(f64, f64)> }

thread_local! {
    static NEXT_ID: Cell<u32> = Cell::new(0);
    // the manager's state changes (begin, publish, hover, drop, end): a collect runs again when it moved on
    static VERSION: Cell<u64> = Cell::new(0);
    // handler id -> its holder ({spec, type|accept, monitor, connected refs})
    static HANDLERS: RefCell<Vec<(String, Role, V)>> = RefCell::new(vec![]);
    static DRAG: RefCell<Option<Drag>> = RefCell::new(None);
    // the rectangle each host element was last drawn in, by its place in the tree (a ref's getBoundingClientRect)
    static RECTS: RefCell<HashMap<String, (f64, f64, f64, f64)>> = RefCell::new(HashMap::new());
    static MADE: RefCell<HashMap<String, V>> = RefCell::new(HashMap::new());
}

fn split(id: &str) -> Option<(&'static str, &str, bool)> {
    let lib = LIBRARIES.iter().find(|l| id.starts_with(*l) && id.as_bytes().get(l.len()) == Some(&b'.'))?;
    let rest = &id[lib.len() + 1..];
    Some(match rest.strip_prefix("value.") { Some(name) => (lib, name, true), None => (lib, rest, false) })
}

/// the react-dnd ports this adapter fills (None: not one of its libraries)
pub fn port(id: &str, args: &[V]) -> Option<R> {
    let (lib, name, value) = split(id)?;
    let a = |i| arg(args, i);
    let made = |key: &str, make: &dyn Fn() -> V| -> V {
        if let Some(v) = MADE.with(|m| m.borrow().get(key).cloned()) { return v; }
        let v = make(); MADE.with(|m| m.borrow_mut().insert(key.to_string(), v.clone())); v
    };
    Some(match (name, value) {
        ("useDrag" | "useDrop" | "useDragLayer" | "useDragDropManager", true) => { let pid = format!("{}.{}", lib, name); Ok(made(&pid.clone(), &|| { let pid = pid.clone(); native(move |args| port(&pid, args).unwrap_or(Ok(V::Undef))) })) }
        ("useDrag", false) => use_handler(Role::Source, &a(0), &a(1)),
        ("useDrop", false) => use_handler(Role::Target, &a(0), &a(1)),
        ("useDragLayer", false) => { let m = global_monitor(); call(&a(0), &[m]) }
        ("useDragDropManager", false) => Ok(obj(vec![("getMonitor", native(|_| Ok(global_monitor())))])),
        // the provider draws its children; the manager is this module's (one per drawing, as one DndProvider)
        ("DndProvider", _) => { let c = made("DndProvider", &|| native(|args| Ok(property(&arg(args, 0), &s("children"))?))); if value { Ok(c) } else { call(&c, args) } }
        // the backends and their helpers: markers (the pointer, or keys, drive this manager whichever is chosen)
        ("HTML5Backend" | "TouchBackend" | "MultiBackend" | "HTML5toTouch" | "NativeTypes", _) => Ok(made(name, &|| obj(vec![("$$aoDndBackend", s(name))]))),
        ("getEmptyImage", true) => Ok(made(name, &|| native(|_| Ok(obj(vec![("$$aoEmptyImage", V::Bool(true))]))))),
        ("getEmptyImage", false) => Ok(obj(vec![("$$aoEmptyImage", V::Bool(true))])),
        // a monitor's method, receiver first (monitor.isOver({shallow: true}) ...)
        (m, false) => { let recv = a(0); method_call(&recv, &s(m), &args[1.min(args.len())..], false, false, m) }
        (m, true) => Err(type_error(&format!("{}.{} has no Rust adapter yet (adapters/dnd.rs)", lib, m))),
    })
}

// ---- hooks ---------------------------------------------------------------------------------------------------------
fn hook(name: &str, args: &[V]) -> R { react::port(name, args).unwrap_or_else(|| Err(type_error(name))) }

/// useDrag(spec | () => spec, deps) -> [collected, drag, preview]; useDrop(...) -> [collected, drop]
fn use_handler(role: Role, spec_arg: &V, deps: &V) -> R {
    // the spec, made again only when the deps change (a factory without deps: once; a spec object: as given)
    let spec = match spec_arg { V::Func(_) => hook("react.useMemo", &[spec_arg.clone(), if matches!(deps, V::Undef | V::Null) { arr(vec![]) } else { deps.clone() }])?, x => x.clone() };
    let holder_ref = hook("react.useRef", &[V::Undef])?;
    let mut holder = property(&holder_ref, &s("current"))?;
    if matches!(holder, V::Undef) {
        holder = register(role);
        put(&holder_ref, &s("current"), holder.clone())?;
        put(&holder, &s("spec"), spec.clone())?;
    }
    // the handler takes a new spec after the render (react-dnd sets it in an effect), so what this render collects
    // still asks the spec before it, as the original's does
    let h3 = holder.clone(); let sp = spec.clone();
    hook("react.useEffect", &[native(move |_| { put(&h3, &s("spec"), sp.clone())?; Ok(V::Undef) }), arr(vec![spec.clone()])])?;
    // unregistered when the component leaves the tree
    let h2 = holder.clone();
    hook("react.useEffect", &[native(move |_| { let h = h2.clone(); Ok(native(move |_| { unregister(&id_of(&h)); Ok(V::Undef) })) }), arr(vec![])])?;
    let monitor = property(&holder, &s("monitor"))?;
    // collected again when the manager's state moved on or the spec changed (a render of the original), else the last
    // value stands (the original re-collects only then)
    let version = n(VERSION.with(|v| v.get()) as f64);
    let fresh = !same_value(&property(&holder, &s("collectedAt"))?, &version) || !same_value(&property(&holder, &s("collectedSpec"))?, &spec);
    if fresh {
        let c = match property(&spec, &s("collect"))? { f @ V::Func(_) => call(&f, &[monitor])?, _ => obj(vec![]) };
        put(&holder, &s("collected"), c)?; put(&holder, &s("collectedAt"), version)?; put(&holder, &s("collectedSpec"), spec.clone())?;
    }
    let collected = property(&holder, &s("collected"))?;
    Ok(match role {
        Role::Source => arr(vec![collected, property(&holder, &s("drag"))?, property(&holder, &s("preview"))?]),
        Role::Target => arr(vec![collected, property(&holder, &s("drop"))?]),
    })
}

fn register(role: Role) -> V {
    let n = NEXT_ID.with(|c| { let v = c.get(); c.set(v + 1); v });
    let id = format!("{}{}", if role == Role::Source { "S" } else { "T" }, n);
    let holder = obj(vec![("id", s(&id))]);
    let monitor = make_monitor(role, &id);
    let _ = put(&holder, &s("monitor"), monitor);
    for key in if role == Role::Source { &["drag", "preview"][..] } else { &["drop"][..] } {
        let (h, k) = (holder.clone(), key.to_string());
        let _ = put(&holder, &s(key), native(move |args| connect(&h, &k, &arg(args, 0))));
    }
    HANDLERS.with(|hs| hs.borrow_mut().push((id, role, holder.clone())));
    holder
}
fn unregister(id: &str) {
    HANDLERS.with(|hs| hs.borrow_mut().retain(|(i, _, _)| i != id));
    DRAG.with(|d| if let Some(dr) = d.borrow_mut().as_mut() { dr.targets.retain(|t| t != id); });
}
fn id_of(holder: &V) -> String { to_str(&property(holder, &s("id")).unwrap_or(V::Undef)).unwrap_or_default() }
fn holder(id: &str) -> Option<(Role, V)> { HANDLERS.with(|hs| hs.borrow().iter().find(|(i, _, _)| i == id).map(|(_, r, h)| (*r, h.clone()))) }
fn spec_of(id: &str) -> V { holder(id).map(|(_, h)| property(&h, &s("spec")).unwrap_or(V::Undef)).unwrap_or(V::Undef) }
fn spec_fn(id: &str, k: &str) -> V { property(&spec_of(id), &s(k)).unwrap_or(V::Undef) }
fn monitor_of(id: &str) -> V { holder(id).map(|(_, h)| property(&h, &s("monitor")).unwrap_or(V::Undef)).unwrap_or(V::Undef) }

/// a connector: a ref (object or callback) or an element; keeps it as the handler's `key` (drag, preview, drop) and
/// answers it, so connectors chain (drag(drop(preview(ref))))
fn connect(holder: &V, key: &str, x: &V) -> R {
    match x {
        V::Undef | V::Null => { put(holder, &s(key), V::Null)?; Ok(x.clone()) }
        V::Obj(_) if matches!(property(x, &s("$$typeof"))?, V::Str(t) if &*t == "ao.element") => {
            // an element: a copy carrying a ref this connector keeps (the element's own ref goes on being set too)
            let own = property(x, &s("ref"))?;
            let rf = match own { V::Obj(_) => own, _ => obj(vec![("current", V::Null)]) };
            put(holder, &s(&format!("{}Ref", key)), rf.clone())?;
            let copy = obj(vec![("$$typeof", s("ao.element")), ("type", property(x, &s("type"))?), ("key", property(x, &s("key"))?), ("ref", rf), ("props", property(x, &s("props"))?)]);
            Ok(copy)
        }
        _ => { put(holder, &s(&format!("{}Ref", key)), x.clone())?; Ok(x.clone()) }
    }
}

/// the handlers a host element's ref is connected to: (id, role, connector key)
pub fn connected_to(rf: &V) -> Vec<(String, Role, &'static str)> {
    if !matches!(rf, V::Obj(_) | V::Func(_)) { return vec![]; }
    HANDLERS.with(|hs| hs.borrow().iter().flat_map(|(id, role, h)| {
        let keys: &[&'static str] = if *role == Role::Source { &["drag", "preview"] } else { &["drop"] };
        // the ref the connector kept, or the connector itself put on the element as its ref (<div ref={drop}>)
        keys.iter().filter(|k| same_value(&property(h, &s(&format!("{}Ref", k))).unwrap_or(V::Undef), rf) || same_value(&property(h, &s(k)).unwrap_or(V::Undef), rf)).map(|k| (id.clone(), *role, *k)).collect::<Vec<_>>()
    }).collect())
}

// ---- the manager (dnd-core's actions) ------------------------------------------------------------------------------
fn type_of_handler(id: &str, role: Role) -> V { spec_fn(id, if role == Role::Source { "type" } else { "accept" }) }
fn matches_type(target_type: &V, item_type: &V) -> bool {
    match target_type { V::Arr(xs) => xs.borrow().iter().any(|t| strict_eq(t, item_type)), t => strict_eq(t, item_type) }
}
fn moved() { VERSION.with(|v| v.set(v.get() + 1)); }
/// how many moves the drag monitor has seen (a change asks egui.rs to render again)
pub fn version() -> u64 { VERSION.with(|v| v.get()) }
pub fn is_dragging() -> bool { DRAG.with(|d| d.borrow().is_some()) }
fn drag_get<T>(f: impl FnOnce(&Drag) -> T) -> Option<T> { DRAG.with(|d| d.borrow().as_ref().map(f)) }

pub fn can_drag_source(id: &str) -> Result<bool, V> {
    if is_dragging() { return Ok(false); }
    match spec_fn(id, "canDrag") { f @ V::Func(_) => Ok(truthy(&call(&f, &[monitor_of(id)])?)), V::Undef => Ok(true), v => Ok(truthy(&v)) }
}
pub fn can_drop_on_target(id: &str) -> Result<bool, V> {
    let Some((item_type, item, did)) = drag_get(|d| (d.item_type.clone(), d.item.clone(), d.did_drop)) else { return Ok(false) };
    if did || !matches_type(&type_of_handler(id, Role::Target), &item_type) { return Ok(false); }
    match spec_fn(id, "canDrop") { f @ V::Func(_) => Ok(truthy(&call(&f, &[item, monitor_of(id)])?)), V::Undef => Ok(true), v => Ok(truthy(&v)) }
}
fn is_dragging_source(id: &str) -> Result<bool, V> {
    let Some((src, item_type, public)) = drag_get(|d| (d.source.clone(), d.item_type.clone(), d.public)) else { return Ok(false) };
    if !public || !strict_eq(&type_of_handler(id, Role::Source), &item_type) { return Ok(false); }
    match spec_fn(id, "isDragging") { f @ V::Func(_) => Ok(truthy(&call(&f, &[monitor_of(id)])?)), _ => Ok(src == id) }
}
fn is_over_target(id: &str, shallow: bool) -> bool {
    let Some((item_type, targets)) = drag_get(|d| (d.item_type.clone(), d.targets.clone())) else { return false };
    if !matches_type(&type_of_handler(id, Role::Target), &item_type) { return false; }
    match targets.iter().position(|t| t == id) { Some(i) => !shallow || i + 1 == targets.len(), None => false }
}

/// begin a drag on the last of `sources` that can drag (none: nothing happens); the source isn't public until published
pub fn begin_drag(sources: &[String], client: Option<(f64, f64)>, source_offset: Option<(f64, f64)>) -> Result<bool, V> {
    if is_dragging() { return Ok(false); }
    let mut chosen = None;
    for id in sources.iter().rev() { if can_drag_source(id)? { chosen = Some(id.clone()); break; } }
    // none can drag: only the pointer's place is noted (a state change all the same: every collect runs again)
    let Some(id) = chosen else { moved(); return Ok(false) };
    let item = match spec_fn(&id, "item") { f @ V::Func(_) => call(&f, &[monitor_of(&id)])?, V::Undef | V::Null => obj(vec![]), v => v };
    // UI Schema's sortable rows (index + dataKeys) can lack _bid: the drag gets a transient id the form never stores
    let sortable = matches!(item, V::Obj(_)) && matches!(property(&item, &s("index"))?, V::Num(_)) && !matches!(property(&item, &s("dataKeys"))?, V::Undef | V::Null);
    let item = if sortable && matches!(property(&item, &s("id"))?, V::Undef | V::Null) { merge_maps(&arr(vec![item, obj(vec![("id", obj(vec![]))])]))? } else { item };
    let item_type = type_of_handler(&id, Role::Source);
    DRAG.with(|d| *d.borrow_mut() = Some(Drag { source: id, item, item_type, public: false, targets: vec![], drop_result: V::Null, did_drop: false, initial: client, client, initial_source: source_offset }));
    moved();
    Ok(true)
}
pub fn publish() { DRAG.with(|d| if let Some(dr) = d.borrow_mut().as_mut() { dr.public = true; }); moved(); }
pub fn is_public() -> bool { drag_get(|d| d.public).unwrap_or(false) }
/// hover these targets (outermost first): the ones taking the dragged type, each one's hover called before the list
/// changes (as dnd-core's hover action does)
pub fn hover(targets: &[String], client: Option<(f64, f64)>) -> Result<(), V> { update_targets(targets, client, true) }
/// the pointer is over these targets now, without calling their hover (the dragover a fast release skips: the drop
/// that follows hovers them once, seeing isOver())
pub fn preview(targets: &[String], client: Option<(f64, f64)>) -> Result<(), V> { update_targets(targets, client, false) }
fn update_targets(targets: &[String], client: Option<(f64, f64)>, notify: bool) -> Result<(), V> {
    let Some(item_type) = drag_get(|d| d.item_type.clone()) else { return Ok(()) };
    let ids: Vec<String> = targets.iter().filter(|t| holder(t).is_some() && matches_type(&type_of_handler(t, Role::Target), &item_type)).cloned().collect();
    DRAG.with(|d| if let Some(dr) = d.borrow_mut().as_mut() { if client.is_some() { dr.client = client; } });
    for id in ids.iter().filter(|_| notify) {
        if let f @ V::Func(_) = spec_fn(id, "hover") { let item = drag_get(|d| d.item.clone()).unwrap_or(V::Undef); call(&f, &[item, monitor_of(id)])?; }
    }
    DRAG.with(|d| if let Some(dr) = d.borrow_mut().as_mut() { dr.targets = ids; });
    moved();
    Ok(())
}
/// drop on the hovered targets that can take it, innermost first; each result carries the backend's options
/// ({dropEffect: "move"}, as the HTML5 backend's drop gives them) under the target's own keys
pub fn drop() -> Result<(), V> {
    let Some(targets) = drag_get(|d| d.targets.clone()) else { return Ok(()) };
    let mut ids = vec![];
    for t in &targets { if can_drop_on_target(t)? { ids.push(t.clone()); } }
    ids.reverse();
    for (i, id) in ids.iter().enumerate() {
        let item = drag_get(|d| d.item.clone()).unwrap_or(V::Undef);
        let r = match spec_fn(id, "drop") { f @ V::Func(_) => call(&f, &[item, monitor_of(id)])?, _ => V::Undef };
        let r = match r { V::Undef => if i == 0 { obj(vec![]) } else { drag_get(|d| d.drop_result.clone()).unwrap_or(V::Null) }, V::Obj(_) => r, _ => return Err(error("Error", "Drop result must either be an object or undefined.")) };
        let merged = obj(vec![("dropEffect", s("move"))]);
        if let V::Obj(o) = &r { let o = o.borrow(); for (k, x) in o.keys.iter().zip(&o.vals) { put(&merged, &s(k), x.clone())?; } }
        DRAG.with(|d| if let Some(dr) = d.borrow_mut().as_mut() { dr.drop_result = merged; dr.did_drop = true; });
        moved();
    }
    Ok(())
}
/// end the drag: the source's end(item, monitor), then nothing is dragged
pub fn end_drag() -> Result<(), V> {
    let Some((src, item)) = drag_get(|d| (d.source.clone(), d.item.clone())) else { return Ok(()) };
    if let f @ V::Func(_) = spec_fn(&src, "end") { call(&f, &[item, monitor_of(&src)])?; }
    DRAG.with(|d| *d.borrow_mut() = None);
    moved();
    Ok(())
}
/// what's dragged now (the source's id), and the targets hovered
pub fn dragged() -> Option<(String, Vec<String>)> { drag_get(|d| (d.source.clone(), d.targets.clone())) }
/// the handlers of a role, in registration order
pub fn handlers(role: Role) -> Vec<String> { HANDLERS.with(|hs| hs.borrow().iter().filter(|(_, r, _)| *r == role).map(|(i, _, _)| i.clone()).collect()) }

/// forget every handler and drag (a new drawing)
pub fn reset() {
    // a reset monitor with handlers or a drag is a change: egui.rs renders again (and registers its handlers again)
    if HANDLERS.with(|h| !h.borrow().is_empty()) || is_dragging() { moved(); }
    HANDLERS.with(|h| h.borrow_mut().clear());
    DRAG.with(|d| *d.borrow_mut() = None);
    RECTS.with(|r| r.borrow_mut().clear());
    NEXT_ID.with(|c| c.set(0));
}
/// one tree's drag and drop handlers, drag, element rectangles and made values, parked while another tree is drawn
#[derive(Default)]
pub(crate) struct MountPart { next_id: u32, handlers: Vec<(String, Role, V)>, drag: Option<Drag>, rects: HashMap<String, (f64, f64, f64, f64)>, made: HashMap<String, V> }
pub(crate) fn exchange_mount(m: &mut MountPart) {
    NEXT_ID.with(|x| m.next_id = x.replace(m.next_id));
    HANDLERS.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut m.handlers));
    DRAG.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut m.drag));
    RECTS.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut m.rects));
    MADE.with(|x| std::mem::swap(&mut *x.borrow_mut(), &mut m.made));
}
pub fn set_rect(place: &str, rect: (f64, f64, f64, f64)) { RECTS.with(|r| r.borrow_mut().insert(place.to_string(), rect)); }
/// a host element's getBoundingClientRect(): where it was last drawn (zeros before it is drawn)
pub fn rect_of(place: &str) -> V {
    let (x, y, w, h) = RECTS.with(|r| r.borrow().get(place).cloned()).unwrap_or((0.0, 0.0, 0.0, 0.0));
    obj(vec![("x", n(x)), ("y", n(y)), ("width", n(w)), ("height", n(h)), ("top", n(y)), ("left", n(x)), ("right", n(x + w)), ("bottom", n(y + h))])
}

// ---- monitors ------------------------------------------------------------------------------------------------------
fn xy(p: Option<(f64, f64)>) -> V { match p { Some((x, y)) => obj(vec![("x", n(x)), ("y", n(y))]), None => V::Null } }
fn make_monitor(role: Role, id: &str) -> V {
    let m = obj(vec![("$$aoDndMonitor", s(id))]);
    let add = |name: &str, f: Box<dyn Fn(&[V]) -> R>| { let f = std::rc::Rc::new(f); let _ = put(&m, &s(name), native(move |a| f(a))); };
    let i = id.to_string();
    { let i = i.clone(); add("getHandlerId", Box::new(move |_| Ok(if holder(&i).is_some() { s(&i) } else { V::Null }))); }
    add("getItemType", Box::new(|_| Ok(drag_get(|d| d.item_type.clone()).unwrap_or(V::Null))));
    add("getItem", Box::new(|_| Ok(drag_get(|d| d.item.clone()).unwrap_or(V::Null))));
    add("getDropResult", Box::new(|_| Ok(drag_get(|d| d.drop_result.clone()).unwrap_or(V::Null))));
    add("didDrop", Box::new(|_| Ok(V::Bool(drag_get(|d| d.did_drop).unwrap_or(false)))));
    add("getInitialClientOffset", Box::new(|_| Ok(xy(drag_get(|d| d.initial).flatten()))));
    add("getInitialSourceClientOffset", Box::new(|_| Ok(xy(drag_get(|d| d.initial_source).flatten()))));
    add("getClientOffset", Box::new(|_| Ok(xy(drag_get(|d| d.client).flatten()))));
    add("getSourceClientOffset", Box::new(|_| Ok(xy(drag_get(|d| match (d.initial, d.client, d.initial_source) { (Some(a), Some(c), Some(s0)) => Some((s0.0 + c.0 - a.0, s0.1 + c.1 - a.1)), _ => None }).flatten()))));
    add("getDifferenceFromInitialOffset", Box::new(|_| Ok(xy(drag_get(|d| match (d.initial, d.client) { (Some(a), Some(c)) => Some((c.0 - a.0, c.1 - a.1)), _ => None }).flatten()))));
    add("isDragging", Box::new({ let i = i.clone(); move |_| Ok(V::Bool(if role == Role::Source { is_dragging_source(&i)? } else { is_dragging() })) }));
    add("canDrag", Box::new({ let i = i.clone(); move |_| Ok(V::Bool(role == Role::Source && can_drag_source(&i)?)) }));
    add("canDrop", Box::new({ let i = i.clone(); move |_| Ok(V::Bool(role == Role::Target && can_drop_on_target(&i)?)) }));
    add("isOver", Box::new({ let i = i.clone(); move |a| { let shallow = truthy(&property(&arg(a, 0), &s("shallow"))?); Ok(V::Bool(role == Role::Target && is_over_target(&i, shallow))) } }));
    add("getTargetIds", Box::new(|_| Ok(arr(drag_get(|d| d.targets.iter().map(|t| s(t)).collect()).unwrap_or_default()))));
    add("isSourcePublic", Box::new(|_| Ok(V::Bool(is_public()))));
    add("subscribeToStateChange", Box::new(|_| Ok(native(|_| Ok(V::Undef)))));
    add("receiveHandlerId", Box::new(|_| Ok(V::Undef)));
    m
}
/// the monitor useDragLayer collects from: what's dragged, from no handler's point of view
fn global_monitor() -> V {
    MADE.with(|m| m.borrow().get("$$monitor").cloned()).unwrap_or_else(|| {
        let m = obj(vec![]);
        let add = |name: &str, f: fn(&[V]) -> R| { let _ = put(&m, &s(name), native(f)); };
        add("isDragging", |_| Ok(V::Bool(is_dragging())));
        add("getItemType", |_| Ok(drag_get(|d| d.item_type.clone()).unwrap_or(V::Null)));
        add("getItem", |_| Ok(drag_get(|d| d.item.clone()).unwrap_or(V::Null)));
        add("getClientOffset", |_| Ok(xy(drag_get(|d| d.client).flatten())));
        add("getInitialClientOffset", |_| Ok(xy(drag_get(|d| d.initial).flatten())));
        add("getInitialSourceClientOffset", |_| Ok(xy(drag_get(|d| d.initial_source).flatten())));
        add("getSourceClientOffset", |_| Ok(xy(drag_get(|d| match (d.initial, d.client, d.initial_source) { (Some(a), Some(c), Some(s0)) => Some((s0.0 + c.0 - a.0, s0.1 + c.1 - a.1)), _ => None }).flatten())));
        add("getDifferenceFromInitialOffset", |_| Ok(xy(drag_get(|d| match (d.initial, d.client) { (Some(a), Some(c)) => Some((c.0 - a.0, c.1 - a.1)), _ => None }).flatten())));
        MADE.with(|mm| mm.borrow_mut().insert("$$monitor".into(), m.clone()));
        m
    })
}
