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

thread_local! {
    // hook slots by the component's place in the tree; the place and slot being rendered now
    // by path, in order: a subtree's slots sit together, so a sweep can step over a reused subtree
    static SLOTS: RefCell<std::collections::BTreeMap<String, Vec<V>>> = RefCell::new(Default::default());
    static AT: RefCell<Vec<(String, usize)>> = RefCell::new(vec![]);
    // paths rendered this pass, by a 64-bit hash of the path (no copies of the text)
    static SEEN: RefCell<crate::reads::FxSet<u64>> = RefCell::new(Default::default());
    static CONTEXTS: RefCell<Vec<(u32, V)>> = RefCell::new(vec![]);
    static EFFECTS: RefCell<Vec<(String, usize, V)>> = RefCell::new(vec![]);
    // A missing owner on a dirty tree means a full pass (external or multiple owners).
    static OWNER: RefCell<Option<String>> = const { RefCell::new(None) };
    static DIRTY: Cell<bool> = Cell::new(false);
    // each component's update marks, as React keeps them on a fiber and its alternate (the two copies it renders into
    // in turn): [this copy, the other (none before its first update render)]. An update marks both; a render clears the
    // copy it renders into, which then stands, the other keeping its mark. A setState computes at once only when
    // neither copy is marked (so the update after an update waits, as React's does)
    static LANES: RefCell<HashMap<String, (bool, Option<bool>)>> = RefCell::new(HashMap::new());
    // per component being rendered (outermost first): whether React renders it in this pass (it is new, has an update,
    // or its parent rendered); one React would skip keeps its marks
    static REAL: RefCell<Vec<bool>> = RefCell::new(vec![]);
    // whether the component rendering now queued an update on itself (React's render-phase update: render it again)
    static AGAIN: Cell<bool> = Cell::new(false);
    static NEXT_CONTEXT: Cell<u32> = Cell::new(0);
    static NEXT_ID: Cell<u32> = Cell::new(0);
}

fn tag_of(v: &V) -> Option<String> { if let V::Obj(o) = v { o.borrow().get("$$typeof").and_then(|t| if let V::Str(t) = t { Some(t.to_string()) } else { None }) } else { None } }
fn field(v: &V, k: &str) -> V { if let V::Obj(o) = v { o.borrow().get(k).unwrap_or(V::Undef) } else { V::Undef } }

/// createElement(type, props, ...children): key and ref leave the props, children join them (one child as itself)
pub fn element(args: &[V]) -> R {
    let ty = arg(args, 0);
    let mut props = Obj::default();
    let (mut key, mut rf) = (V::Null, V::Null);
    if let V::Obj(p) = arg(args, 1) { let p = p.borrow(); for (k, x) in p.keys.iter().zip(&p.vals) { match k.as_str() { "key" => key = if matches!(x, V::Undef) { V::Null } else { s(&to_str(x)?) }, "ref" => rf = x.clone(), _ => props.set(k, x.clone()) } } }
    let kids = &args[2.min(args.len())..];
    if kids.len() == 1 { props.set("children", kids[0].clone()); } else if kids.len() > 1 { props.set("children", arr(kids.to_vec())); }
    // a component's default props fill what the element leaves undefined
    if let V::Obj(_) | V::Func(_) = ty { if let Ok(d @ V::Obj(_)) = member(&ty, &s("defaultProps")) { if let V::Obj(d) = &d { let d = d.borrow(); for (k, x) in d.keys.iter().zip(&d.vals) { if matches!(props.get(k), None | Some(V::Undef)) { props.set(k, x.clone()); } } } } }
    Ok(obj(vec![("$$typeof", s(ELEMENT)), ("type", ty), ("key", key), ("ref", rf), ("props", V::Obj(Rc::new(RefCell::new(props))))]))
}

/// the react and framework ports this runtime fills (None: not one of them)
pub fn port(id: &str, args: &[V]) -> Option<R> {
    let a = |i| arg(args, i);
    Some(match id {
        "framework.element" | "react.createElement" => element(args),
        "framework.fragment" | "react.value.Fragment" | "react.Fragment" => Ok(s(FRAGMENT)),
        "react.isValidElement" => Ok(V::Bool(tag_of(&a(0)).as_deref() == Some(ELEMENT))),
        "react.useState" => use_state(a(0)),
        "react.useReducer" => use_reducer(a(0), a(1), a(2)),
        "react.useRef" => Ok(slot(|| obj(vec![("current", a(0))]))),
        "react.useMemo" => use_memo(&a(0), &a(1)),
        "react.useCallback" => { let f = a(0); use_memo(&native(move |_| Ok(f.clone())), &a(1)) }
        "react.useEffect" | "react.useLayoutEffect" => use_effect(a(0), a(1)),
        "react.useContext" => Ok(use_context(&a(0))),
        // one id per hook for its life, unique among every component's (React's ":r<n>:" form)
        "react.useId" => Ok(slot(|| s(&format!(":r{}:", NEXT_ID.with(|c| { let n = c.get(); c.set(n + 1); n }))))),
        "react.useDebugValue" => Ok(V::Undef),
        "react.createContext" => Ok(create_context(a(0))),
        "react.memo" => Ok(obj(vec![("$$typeof", s("ao.memo")), ("type", a(0)), ("compare", a(1))])),
        "react.forwardRef" => Ok(obj(vec![("$$typeof", s("ao.forward_ref")), ("render", a(0))])),
        x if x.starts_with("react.value.") => { let id = format!("react.{}", &x[12..]); native(move |args| port(&id, args).unwrap_or_else(|| Err(type_error(&format!("{} is not a function", id))))) }.into_ok(),
        _ => return None,
    })
}
trait IntoOk { fn into_ok(self) -> R; }
impl IntoOk for V { fn into_ok(self) -> R { Ok(self) } }

// ---- hooks --------------------------------------------------------------------------------------------------------
/// this hook's slot: made by `init` on the first render, the same value after
fn slot(init: impl FnOnce() -> V) -> V {
    let (path, i) = AT.with(|t| { let mut t = t.borrow_mut(); let top = t.last_mut().expect("a hook called outside a component"); let i = top.1; top.1 += 1; (top.0.clone(), i) });
    SLOTS.with(|m| { let mut m = m.borrow_mut(); let xs = m.entry(path).or_default(); if xs.len() <= i { xs.push(init()); } xs[i].clone() })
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
    mark_owner(path);
    Ok(())
}
fn rendering(path: &str) -> bool { AT.with(|t| t.borrow().last().map(|(p, _)| p == path).unwrap_or(false)) }
/// the slot's queued updates applied in order to its value (`step` the reducer: an updater function, or the reducer)
fn drain(cell: &V, step: &dyn Fn(&V, &V) -> R) -> Result<(), V> {
    let q = match field(cell, "queue") { V::Arr(xs) => std::mem::take(&mut *xs.borrow_mut()), _ => return Ok(()) };
    if q.is_empty() { return Ok(()); }
    let mut v = field(cell, "value");
    for u in q { v = if truthy(&member(&u, &n(1.0))?) { member(&u, &n(2.0))? } else { step(&v, &member(&u, &n(0.0))?)? }; }
    put(cell, &s("value"), v)
}
fn basic_state(state: &V, action: &V) -> R { match action { f @ V::Func(_) => call(f, &[state.clone()]), x => Ok(x.clone()) } }
fn use_state(init: V) -> R {
    let cell = slot(|| { let v = if matches!(init, V::Func(_)) { call(&init, &[]).unwrap_or(V::Undef) } else { init.clone() }; obj(vec![("value", v)]) });
    drain(&cell, &basic_state)?;
    // the setter is one value for the slot's life (React keeps it the same), made once beside the value
    if field(&cell, "set").is_undefined_v() {
        let (c2, path) = (cell.clone(), here().0);
        let set = native(move |args| {
            let action = arg(args, 0);
            let idle = !rendering(&path) && LANES.with(|l| l.borrow().get(&path).map_or(true, |(c, a)| !c && *a != Some(true))) && !matches!(field(&c2, "queue"), V::Arr(ref q) if !q.borrow().is_empty());
            if idle {
                let old = field(&c2, "value");
                let new = basic_state(&old, &action)?;
                if same_value(&old, &new) { return Ok(V::Undef); }
                return queue(&c2, &path, arr(vec![action, V::Bool(true), new])).map(|_| V::Undef);
            }
            queue(&c2, &path, arr(vec![action, V::Bool(false), V::Undef])).map(|_| V::Undef)
        });
        put(&cell, &s("set"), set)?;
    }
    Ok(arr(vec![field(&cell, "value"), field(&cell, "set")]))
}
fn use_reducer(reducer: V, init: V, init_fn: V) -> R {
    let cell = slot(|| { let v = if matches!(init_fn, V::Func(_)) { call(&init_fn, &[init.clone()]).unwrap_or(V::Undef) } else { init.clone() }; obj(vec![("value", v)]) });
    put(&cell, &s("reducer"), reducer.clone())?;
    drain(&cell, &|st: &V, a: &V| call(&reducer, &[st.clone(), a.clone()]))?;
    if field(&cell, "dispatch").is_undefined_v() {
        let (c2, path) = (cell.clone(), here().0);
        let dispatch = native(move |args| queue(&c2, &path, arr(vec![arg(args, 0), V::Bool(false), V::Undef])).map(|_| V::Undef));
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
    let cell = slot(|| obj(vec![]));
    let had = field(&cell, "deps");
    if field(&cell, "made").is_undefined_v() || deps_changed(&had, deps) {
        let v = call(f, &[])?; put(&cell, &s("value"), v)?; put(&cell, &s("deps"), deps.clone())?; put(&cell, &s("made"), V::Bool(true))?;
    }
    Ok(field(&cell, "value"))
}
fn use_effect(f: V, deps: V) -> R {
    let cell = slot(|| obj(vec![]));
    if field(&cell, "ran").is_undefined_v() || deps_changed(&field(&cell, "deps"), &deps) {
        put(&cell, &s("deps"), deps)?;
        let (path, i) = here();
        EFFECTS.with(|e| e.borrow_mut().push((path, i.saturating_sub(1), obj(vec![("run", f), ("cell", cell.clone())]))));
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
    if crate::reads::active() { crate::reads::root(id.unwrap_or(u32::MAX), at, &v); }
    v
}
thread_local! { static CTX_READS: RefCell<Vec<(usize, Vec<(u32, V)>)>> = const { RefCell::new(Vec::new()) }; }
fn context_now(id: u32) -> Option<V> { CONTEXTS.with(|c| c.borrow().iter().rev().find(|(i, _)| *i == id).map(|(_, v)| v.clone())).or_else(|| DEFAULTS.with(|d| d.borrow().get(&id).cloned())) }
thread_local! { static DEFAULTS: RefCell<HashMap<u32, V>> = RefCell::new(HashMap::new()); }
trait UndefV { fn is_undefined_v(&self) -> bool; }
impl UndefV for V { fn is_undefined_v(&self) -> bool { matches!(self, V::Undef) } }

// ---- rendering ----------------------------------------------------------------------------------------------------
/// a rendered host node: text, or a tag with its props (children rendered into `kids`)
#[derive(Clone)]
pub enum Node { Text(String), Tag { tag: String, props: Vec<(String, V)>, kids: Vec<Node> } }

/// a host element as a ref sees it: one per place, kept across renders; append(child) keeps the child
#[cfg(feature = "code-editor")]
fn host_element(here: &str, tag: &str) -> V {
    thread_local! { static ELEMENTS: RefCell<HashMap<String, V>> = RefCell::new(HashMap::new()); }
    ELEMENTS.with(|m| m.borrow_mut().entry(here.to_string()).or_insert_with(|| {
        let kids = Rc::new(RefCell::new(Vec::new()));
        let k2 = kids.clone();
        obj(vec![("tagName", s(&tag.to_uppercase())), ("__children", V::Arr(kids)), ("append", native(move |a| { k2.borrow_mut().extend(a.iter().cloned()); Ok(V::Undef) }))])
    }).clone())
}
// A mounted leaf owns exactly one host node and no descendant hooks or refs.
// Store locations with the egui snapshot so paths never outlive their tree.
pub(crate) struct Leaf {
    ty: V, props: V, rf: V, memo: Option<V>,
    contexts: Vec<(u32, V)>,
    parents: Vec<usize>,
    index: usize,
}
pub(crate) type Leaves = HashMap<String, Leaf>;
#[derive(Default)]
struct Track {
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
fn type_name(ty: &V) -> String { match ty { V::Str(t) => t.to_string(), V::Func(f) => match &**f { Func::Proc { name, .. } if !name.is_empty() => name.clone(), _ => format!("fn{:x}", Rc::as_ptr(f) as *const u8 as usize) }, _ => tag_of(ty).unwrap_or_else(|| "?".into()) } }
// A shared reducer may rebuild the parent while only one memoized field's
// selected props change. Compare every prop including callbacks and every
// enclosing provider before reusing a single-node, ref-free result.
fn equal_props(a: &V, b: &V) -> bool {
    let (V::Obj(a), V::Obj(b)) = (a, b) else { return false };
    let (a, b) = (a.borrow(), b.borrow());
    a.keys.len() == b.keys.len() && a.keys.iter().zip(&a.vals)
        .all(|(k, x)| b.get(k).is_some_and(|y| same_value(x, &y)))
}

/// Reuse a memo component's whole subtree when React would skip it: same memo, same props by its compare, same
/// contexts, and no state changed at or under its place since it rendered (React.memo semantics, any subtree size).
pub(crate) struct Sub { memo: V, ty: V, props: V, contexts: Vec<(u32, V)>, reads: Vec<crate::reads::Read>, nodes: Vec<Node>, children: crate::reads::FxMap<String, Sub> }
fn follow(v: &V, k: &V) -> V { if crate::adapters::immutable::is_imm(v) { crate::adapters::immutable::get(v, k, &V::Undef).unwrap_or(V::Undef) } else { property(v, k).unwrap_or(V::Undef) } }
fn same_answer(a: &V, b: &V) -> bool {
    // two closures of the same code over the same captured values act the same (a value remade by a re-render)
    if let (V::Func(x), V::Func(y)) = (a, b) { if let (Func::Proc { f: f1, bound: b1, method: m1, .. }, Func::Proc { f: f2, bound: b2, method: m2, .. }) = (&**x, &**y) { return Rc::ptr_eq(x, y) || (*f1 as usize == *f2 as usize && m1 == m2 && b1.len() == b2.len() && b1.iter().zip(b2).all(|(p, q)| same_answer(p, q))); } }
    if crate::adapters::immutable::is_imm(a) || crate::adapters::immutable::is_imm(b) { crate::adapters::immutable::is(a, b) } else { same_value(a, b) } }
/// two plain objects with the same own keys holding the same answers (a context value rebuilt from unchanged parts)
fn shallow_same(a: &V, b: &V) -> bool {
    let (V::Obj(x), V::Obj(y)) = (a, b) else { return false };
    let (x, y) = (x.borrow(), y.borrow());
    x.keys.len() == y.keys.len() && x.keys.iter().zip(&y.keys).zip(x.vals.iter().zip(&y.vals)).all(|((p, q), (u, w))| p == q && same_answer(u, w))
}
/// every context the subtree read from outside still answers the same along every path it read
fn reads_hold(sub: &Sub) -> bool {
    let roots: std::collections::HashSet<u32> = sub.reads.iter().map(|r| r.root).collect();
    // a context read with no tracked path (used whole) must be the same value
    for (i, x) in &sub.contexts { if !roots.contains(i) { match context_now(*i) { Some(y) if same_value(x, &y) || shallow_same(x, &y) => {}, None if *i == u32::MAX => {}, _ => { WHY.with(|w| *w.borrow_mut().entry(Box::leak(format!("whole ctx {}", i).into_boxed_str())).or_default() += 1); return false } } } }
    let was = crate::reads::active();
    let _ = was;
    for (i, x) in &sub.contexts { if !roots.contains(i) { let _ = x; } }
    for r in &sub.reads { let Some(mut v) = context_now(r.root) else { why("read: no root"); return false }; for k in &r.path() { v = follow(&v, k); }
        if !same_answer(&v, &r.answer) { let p: Vec<String> = r.path().iter().map(|k| to_str(k).unwrap_or_default()).collect(); let kind = match &r.answer { V::Func(f) => match &**f { Func::Proc { name, bound, .. } => Box::leak(format!("proc {} {}", name, bound.len()).into_boxed_str()), Func::Native(_) => "native", _ => "fn" }, V::Obj(_) => "obj", V::Arr(_) => "arr", V::Host(_) => "host", _ => "prim" }; WHY.with(|w| *w.borrow_mut().entry(Box::leak(format!("read {} [{}] {}", r.root, p.join("."), kind).into_boxed_str())).or_default() += 1); return false; } }
    true
}
thread_local! {
    static SUBS: RefCell<crate::reads::FxMap<String, Sub>> = RefCell::new(Default::default());
    static OLD_SUBS: RefCell<crate::reads::FxMap<String, Sub>> = RefCell::new(Default::default());
    static CHANGED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static CHANGED_NOW: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static ALL_CHANGED: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    static ALL_NOW: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    // the subtrees recorded inside each subtree being recorded now (innermost last); outside any, they go to SUBS
    static OPEN: RefCell<Vec<crate::reads::FxMap<String, Sub>>> = const { RefCell::new(Vec::new()) };
    // subtrees reused this pass: every path under one counts as seen
    static KEPT: RefCell<crate::reads::FxSet<String>> = RefCell::new(Default::default());
}
fn inside_or_at(p: &str, q: &str) -> bool { q == p || (q.len() > p.len() && q.starts_with(p) && matches!(q.as_bytes()[p.len()], b'/' | b':')) }
/// a full pass starts: what changed since the last one decides which subtrees may be reused in it
/// a subtree recorded or reused this pass: kept inside the subtree being recorded around it, else at the top
fn keep_sub(path: &str, sub: Sub) {
    let sub = Some(sub);
    let rest = OPEN.with(|o| { let mut o = o.borrow_mut(); match o.last_mut() { Some(m) => { m.insert(path.to_owned(), sub.unwrap()); None } None => sub } });
    if let Some(sub) = rest { SUBS.with(|s| s.borrow_mut().insert(path.to_owned(), sub)); }
}
fn subs_begin() {
    crate::reads::clear_origins();
    OLD_SUBS.with(|o| SUBS.with(|s| { let n = s.borrow().len(); *o.borrow_mut() = std::mem::take(&mut *s.borrow_mut()); s.borrow_mut().reserve(n); }));
    CHANGED.with(|c| CHANGED_NOW.with(|n| *n.borrow_mut() = std::mem::take(&mut *c.borrow_mut())));
    ALL_NOW.with(|a| a.set(ALL_CHANGED.with(|c| c.replace(false))));
}
thread_local! { pub static PASSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; pub static BAILS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; pub static WHY: RefCell<std::collections::BTreeMap<&'static str, usize>> = RefCell::new(Default::default()); }
fn why(k: &'static str) { WHY.with(|w| *w.borrow_mut().entry(k).or_default() += 1); }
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
    if !track.enabled || !matches!(ty, V::Func(_)) || !matches!(rf, V::Null | V::Undef) {
        why(if !track.enabled { "off" } else if !matches!(ty, V::Func(_)) { "not fn" } else { "ref" });
        return render_type(&ty, props, rf, path, out, track);
    }
    if track.enabled && !ALL_NOW.with(|a| a.get()) {
        if let Some(old) = OLD_SUBS.with(|o| o.borrow_mut().remove(path)) {
            let changed = CHANGED_NOW.with(|c| c.borrow().iter().any(|q| inside_or_at(path, q)));
            let th = std::time::Instant::now();
            let same_context = reads_hold(&old) || std::env::var_os("AO_IGNORE_CTX").is_some();
            TH.with(|t| t.set(t.get() + th.elapsed().as_secs_f64()));
            if !changed && same_context && same_value(&old.memo, wrapper) && same_value(&old.ty, &ty) {
                // the same props, value for value: a pure compare can only say equal, so it isn't called
                let equal = shallow_same(&old.props, props) || match compare.clone() {
                    f @ V::Func(_) => truthy(&call(&f, &[old.props.clone(), props.clone()])?),
                    V::Null | V::Undef => equal_props(&old.props, props),
                    _ => false,
                };
                if equal {
                    let tr = std::time::Instant::now();
                    // its paths count as seen, and as rendered for any recording around it; its inner subtrees stay reusable
                    if SEEN.with(|s| s.borrow().contains(&path_hash(path))) { track.ambiguous = true; }
                    KEPT.with(|k| k.borrow_mut().insert(path.to_owned()));
                    // positions inside a reused subtree are not tracked: no single-node patches there this frame
                    track.ambiguous = true;
                    crate::reads::replay(&old.reads);
                    out.extend(old.nodes.iter().cloned());
                    BAILS.with(|c| c.set(c.get() + 1));
                    keep_sub(path, Sub { props: props.clone(), ..old });
                    TR.with(|t| t.set(t.get() + tr.elapsed().as_secs_f64()));
                    return Ok(());
                }
                why("sub props differ");
                OLD_SUBS.with(|o| o.borrow_mut().extend(old.children));
            } else {
                OLD_SUBS.with(|o| o.borrow_mut().extend(old.children)); why(if changed { "sub changed" } else if !same_context { "sub context" } else if !same_value(&old.memo, wrapper) { "sub memo differs" } else { "sub type" }); }
        } else { why("no sub"); }
    }
    if track.previous.is_none() { why("no previous"); }
    if let Some((nodes, previous)) = &mut track.previous {
        if previous.get(path).is_none() { why("no leaf"); }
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
                if !equal { why("props differ"); }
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
                    BAILS.with(|c| c.set(c.get() + 1));
                    return Ok(());
                }
            }
        }
    }
    let (start, epoch) = (out.len(), track.boundaries);
    if track.enabled { OPEN.with(|o| o.borrow_mut().push(Default::default())); CTX_READS.with(|r| { let d = CONTEXTS.with(|c| c.borrow().len()); r.borrow_mut().push((d, vec![])) }); crate::reads::begin(CONTEXTS.with(|c| c.borrow().len())); }
    DIRECT.with(|d| d.set(true));
    let rendered = render_type(&ty, props, rf, path, out, track);
    let reads = if track.enabled { crate::reads::end() } else { vec![] };
    let children = if track.enabled { OPEN.with(|o| o.borrow_mut().pop().unwrap_or_default()) } else { Default::default() };
    let ctx_now = if track.enabled { CTX_READS.with(|r| r.borrow_mut().pop().map(|x| x.1).unwrap_or_default()) } else { vec![] };
    rendered?;
    if track.enabled {
        keep_sub(path, Sub { memo: wrapper.clone(), ty: ty.clone(), props: props.clone(), contexts: ctx_now, reads, nodes: out[start..].to_vec(), children });
    }
    if !(track.boundaries == epoch + 1 && out.len() == start + 1) { why(if out.len() != start + 1 { "not one node" } else { "boundaries" }); } else { why("leaf kept"); }
    if track.boundaries == epoch + 1 && out.len() == start + 1 {
        track.leaves.insert(path.to_owned(), Leaf {
            ty, props: props.clone(), rf: rf.clone(), memo: Some(wrapper.clone()),
            contexts: CONTEXTS.with(|c| c.borrow().clone()),
            parents: track.parents.clone(), index: start,
        });
    }
    Ok(())
}

thread_local! { static TH: Cell<f64> = const { Cell::new(0.0) }; static TR: Cell<f64> = const { Cell::new(0.0) }; }
thread_local! { static NAMES: RefCell<HashMap<String, usize>> = RefCell::new(HashMap::new()); }
pub fn names_take() -> Vec<(String, usize)> { let mut v: Vec<_> = NAMES.with(|n| n.borrow_mut().drain().collect()); v.sort_by(|a, b| b.1.cmp(&a.1)); v }
fn render_type(ty: &V, props: &V, rf: &V, here: &str, out: &mut Vec<Node>, track: &mut Track) -> Result<(), V> {
    if std::env::var_os("AO_NAMES").is_some() { NAMES.with(|n| *n.borrow_mut().entry(type_name(ty)).or_default() += 1); }
    // A nested component or ref has its own lifetime. Its parent cannot be
    // replaced directly without reconciling that lifetime.
    if !matches!(ty, V::Str(_)) { track.boundaries += 1; }
    match ty {
        V::Str(t) if &**t == FRAGMENT => render_node(&field(props, "children"), here, out, track),
        V::Str(t) => {
            let mut kids = vec![];
            if track.enabled { track.parents.push(out.len()); }
            let result = render_node(&field(props, "children"), here, &mut kids, track);
            if track.enabled { track.parents.pop(); }
            result?;
            if matches!(rf, V::Obj(_) | V::Func(_)) { track.boundaries += 1; track.seen(here); }
            #[allow(unused_mut)]
            let mut ps: Vec<(String, V)> = if let V::Obj(o) = props { let o = o.borrow(); o.keys.iter().zip(&o.vals).filter(|(k, _)| k.as_str() != "children").map(|(k, x)| (k.clone(), x.clone())).collect() } else { vec![] };
            // an object ref on a host element holds that element (with the code editor: what useCodeMirror appends
            // the editor to); the node keeps the ref so egui can draw what was appended
            #[cfg(feature = "code-editor")]
            let held = if let V::Obj(r) = rf { if r.borrow().get("current").is_some() { r.borrow_mut().set("current", host_element(here, t)); ps.push(("ref".into(), rf.clone())); true } else { false } } else { false };
            #[cfg(not(feature = "code-editor"))]
            let held = false;
            // otherwise a host element's ref: a ref object's current (or a callback ref's argument) is the element's
            // handle, and the ref stays on the node, so a drawing adapter knows which element a library connected it to
            // (react-dnd's drag and drop connectors, adapters/dnd.rs)
            if !held && matches!(rf, V::Obj(_) | V::Func(_)) { attach_ref(rf, here, t, &ps)?; ps.push(("ref".into(), rf.clone())); ps.push(("$$aoPlace".into(), s(here))); }
            out.push(Node::Tag { tag: t.to_string(), props: ps, kids }); Ok(())
        }
        V::Func(_) => {
            if track.enabled && !DIRECT.with(|d| d.replace(false)) && pure_on() && matches!(rf, V::Null | V::Undef) && keyed_item(here) {
                track.boundaries -= 1;
                return render_reusable(ty, ty.clone(), V::Null, props, rf, here, out, track);
            }
            component(ty, props, rf, track, here, out, || call(ty, &[props.clone()]))
        }
        _ => match tag_of(ty).as_deref() {
            Some("ao.memo") => render_memo(ty, props, rf, here, out, track),
            Some("ao.forward_ref") => component(ty, props, rf, track, here, out, || call(&field(ty, "render"), &[props.clone(), rf.clone()])),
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
                render_node(&r?, here, out, track)
            }
            _ => Err(type_error(&format!("Element type is invalid: {} (under {})", if matches!(ty, V::Undef) { "undefined".to_string() } else { type_name(ty) }, here))),
        },
    }
}

/// a function component at its place, then what it renders: rendered as React would in this pass (new, updated, or under
/// a parent that rendered) it renders into its other copy, which stands after (LANES)
fn component(ty: &V, props: &V, rf: &V, track: &mut Track, here: &str, out: &mut Vec<Node>, f: impl Fn() -> R) -> Result<(), V> {
    track.seen(here);
    let parent = REAL.with(|r| r.borrow().last().copied().unwrap_or(false));
    let real = LANES.with(|l| {
        let mut l = l.borrow_mut();
        match l.get_mut(here) { None => { l.insert(here.to_string(), (false, None)); true } Some(e) => { let real = e.0 || parent; if real { *e = (false, Some(e.0)); } real } }
    });
    REAL.with(|r| r.borrow_mut().push(real));
    let r = render_hooks(here, f).and_then(|r| track.output(ty, props, rf, here, r, out));
    REAL.with(|r| r.borrow_mut().pop());
    r
}
/// one function component's render at its place: its updates taken (it is rendering now), its hooks by call order, and
/// rendered again at once while it queues updates on itself during its render (React's render-phase updates)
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
    match rf {
        V::Func(_) => { if !same_value(&last, rf) { call(rf, &[handle.clone()])?; } }
        _ => put(rf, &s("current"), handle.clone())?,
    }
    HANDLES.with(|h| h.borrow_mut().insert(here.to_string(), (handle, rf.clone())));
    Ok(())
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
fn render_class(c: &Rc<Class>, props: &V) -> R {
    let made = slot(|| V::Undef);
    let inst = if made.is_undefined_v() {
        let inst = class_new(c.clone(), &[props.clone()])?;
        let (path, i) = here();
        SLOTS.with(|m| { if let Some(xs) = m.borrow_mut().get_mut(&path) { xs[i - 1] = inst.clone(); } });
        let me = inst.clone();
        put(&inst, &s("setState"), native(move |args| {
            let old = field(&me, "state");
            let part = match arg(args, 0) { f @ V::Func(_) => call(&f, &[old.clone(), field(&me, "props")])?, x => x };
            if let V::Obj(p) = &part {
                let mut next = Obj::default();
                if let V::Obj(o) = &old { let o = o.borrow(); for (k, x) in o.keys.iter().zip(&o.vals) { next.set(k, x.clone()); } }
                let p = p.borrow(); for (k, x) in p.keys.iter().zip(&p.vals) { next.set(k, x.clone()); }
                put(&me, &s("state"), V::Obj(Rc::new(RefCell::new(next))))?;
                invalidate();
            }
            if let f @ V::Func(_) = arg(args, 1) { call(&f, &[])?; }
            Ok(V::Undef)
        }))?;
        let me = inst.clone();
        put(&inst, &s("forceUpdate"), native(move |_| { let _ = &me; invalidate(); Ok(V::Undef) }))?;
        inst
    } else { made };
    put(&inst, &s("props"), props.clone())?;
    match c.method("render") { Some(f) => f(&[], &[inst]), None => Ok(V::Null) }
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
    let t0 = std::time::Instant::now();
    let nodes = render_passes(root, true, &mut track, patch)?;
    if std::env::var_os("AO_TIME").is_some() { eprintln!("render_mounted {:.1} ms bails {} hold {:.1} reuse {:.1} passes {}", t0.elapsed().as_secs_f64()*1000.0, BAILS.with(|c| c.get()), TH.with(|t| t.replace(0.0))*1000.0, TR.with(|t| t.replace(0.0))*1000.0, PASSES.with(|c| c.get())); }
    if std::env::var_os("AO_NAMES").is_some() { let v = names_take(); eprintln!("names {:?}", &v[..v.len().min(25)]); }
    if std::env::var_os("AO_COUNT").is_some() { eprintln!("mounted: passes {} bails {} {:?}", PASSES.with(|c| c.replace(0)), BAILS.with(|c| c.replace(0)), WHY.with(|w| std::mem::take(&mut *w.borrow_mut()))); }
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
            if track.enabled { subs_begin(); }
            let mut out = vec![];
            let tt = std::time::Instant::now();
            let r = render_node(root, "", &mut out, track).map(|_| out);
            if std::env::var_os("AO_TIME").is_some() { eprintln!("  tree {:.1} ms", tt.elapsed().as_secs_f64() * 1000.0); }
            r
        };
        track.previous = None;
        let out = result.inspect_err(|_| EFFECTS.with(|q| q.borrow_mut().clear()))?;
        PASSES.with(|c| c.set(c.get() + 1));
        if !effects { EFFECTS.with(|e| e.borrow_mut().clear()); return Ok(out); }
        let tg = std::time::Instant::now();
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
                let kept_h: crate::reads::FxSet<u64> = kept.iter().map(|k| whole(k)).collect();
                // where a path's reused-subtree prefix ends (the separator after it), if it has one
                let kept_at = |k: &str| -> Option<usize> {
                    if kept_h.is_empty() { return None; }
                    let mut h = 0xcbf2_9ce4_8422_2325u64;
                    for (i, b) in k.bytes().enumerate() { if (b == b'/' || b == b':') && kept_h.contains(&h) { return Some(i); } h = roll(h, b); }
                    if kept_h.contains(&h) { Some(k.len()) } else { None }
                };
                let seen = |k: &str| seen.contains(&path_hash(k));
                let stale = HANDLES.with(|h| sweep(&h.borrow(), &seen, &kept_at));
                let gone = SLOTS.with(|m| sweep(&m.borrow(), &seen, &kept_at));
                (stale, gone)
            });
            for k in stale { if let Some((_,rf))=HANDLES.with(|h| h.borrow_mut().remove(&k)) { detach(&rf)?; } }
            for p in gone { LANES.with(|l| l.borrow_mut().remove(&p)); if let Some(xs) = SLOTS.with(|m| m.borrow_mut().remove(&p)) { for x in xs { if let f @ V::Func(_) = field(&x, "cleanup") { call(&f, &[])?; } } } }
        }
        if std::env::var_os("AO_TIME").is_some() { eprintln!("  sweep {:.1} ms", tg.elapsed().as_secs_f64() * 1000.0); }
        let te = std::time::Instant::now();
        let effects = post_order(EFFECTS.with(|e| std::mem::take(&mut *e.borrow_mut())));
        for (_, _, e) in &effects { let cell = field(e, "cell"); if let f @ V::Func(_) = field(&cell, "cleanup") { call(&f, &[])?; } }
        for (_, _, e) in &effects { let cell = field(e, "cell"); let r = call(&field(e, "run"), &[])?; put(&cell, &s("cleanup"), r)?; put(&cell, &s("ran"), V::Bool(true))?; }
        if std::env::var_os("AO_TIME").is_some() { eprintln!("  effects {} {:.1} ms", effects.len(), te.elapsed().as_secs_f64() * 1000.0); }
        if !DIRTY.with(|d| d.get()) { return Ok(out); }
        if track.enabled { last = Some(out.clone()); }
    }
    Err(error("Error", "Too many re-renders. React limits the number of renders to prevent an infinite loop."))
}

fn path_hash(p: &str) -> u64 { p.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)) }
/// the paths of a table not rendered this pass: a path under a reused subtree is kept, and the whole run of paths
/// under it ("<subtree>/..." or "<subtree>:...") is stepped over at once
fn sweep<T>(m: &std::collections::BTreeMap<String, T>, seen: &dyn Fn(&str) -> bool, kept_at: &dyn Fn(&str) -> Option<usize>) -> Vec<String> {
    use std::ops::Bound::{Excluded, Included, Unbounded};
    let (mut out, mut from): (Vec<String>, std::ops::Bound<String>) = (vec![], Unbounded);
    loop {
        let Some(k) = m.range::<String, _>((from.clone(), Unbounded)).next().map(|(k, _)| k) else { break };
        if kept_at(k) == Some(k.len()) { from = Excluded(k.clone()); continue; }
        if let Some(i) = kept_at(k) {
            // everything starting "<prefix><sep>" sorts below "<prefix><sep + 1>"
            let mut next = k[..i].to_string(); next.push((k.as_bytes()[i] + 1) as char); from = Included(next);
        } else { if !seen(k) { out.push(k.clone()); } from = Excluded(k.clone()); }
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
        let name: String = if k.starts_with("--") { k.clone() } else { k.chars().flat_map(|c| if c.is_ascii_uppercase() { vec!['-', c.to_ascii_lowercase()] } else { vec![c] }).collect() };
        let val = match x { V::Num(n) if *n != 0.0 && !UNITLESS.contains(&k.as_str()) => format!("{}px", to_str(x)?), _ => to_str(x)? };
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
    LANES.with(|l| l.borrow_mut().clear());
    super::dnd::reset();
    EFFECTS.with(|q| q.borrow_mut().clear());
    let mut result = Ok(());
    let all = SLOTS.with(|m| std::mem::take(&mut *m.borrow_mut()));
    for (_,rf) in HANDLES.with(|h| std::mem::take(&mut *h.borrow_mut())).into_values() {
        result = result.and(detach(&rf));
    }
    for x in all.into_values().flatten() {
        if let f @ V::Func(_) = field(&x, "cleanup") {
            result = result.and(call(&f, &[]).map(|_| ()));
        }
    }
    result
}
pub fn render_markup(root: &V) -> R { let nodes = render_with(root, false)?; SLOTS.with(|m| m.borrow_mut().clear()); LANES.with(|l| l.borrow_mut().clear()); Ok(s(&markup(&nodes)?)) }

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
