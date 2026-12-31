//! What the generated tests call: one translated export by its model id, the original test's matcher, and the
//! values the original test passes in.
//!
//! Hand-written (not generated): part of the release template in convert/src/steps/writers/rust-api/. The matchers
//! follow jest's: `toBe` is `Object.is`, `toEqual` compares contents and skips undefined properties,
//! `toStrictEqual` also compares undefined properties and classes.
#![allow(dead_code)]
pub use ui_schema_rust_json_pointer::__translated::{arr, n, obj, s, V};
/// The original's test helpers (tests/*.mock.*), translated by the pipeline beside the tests (empty when none).
pub mod helpers;
/// The crate's translated values and calls, the test helpers joined to the registry before the first call.
mod t {
    pub use ui_schema_rust_json_pointer::__translated::*;
    pub fn call_process(id: &str, args: &[V]) -> Result<V, V> { super::helpers::register(); super::runner_globals(); ui_schema_rust_json_pointer::__translated::call_process(id, args) }
    pub fn export_value(id: &str, name: &str) -> Result<V, V> { super::helpers::register(); super::runner_globals(); ui_schema_rust_json_pointer::__translated::export_value(id, name) }
    pub fn class_value(id: &str) -> Result<V, V> { super::helpers::register(); super::runner_globals(); ui_schema_rust_json_pointer::__translated::class_value(id) }
    pub fn class_new(id: &str, args: &[V]) -> Result<V, V> { super::helpers::register(); super::runner_globals(); ui_schema_rust_json_pointer::__translated::class_new(id, args) }
}

/// `undefined`
pub fn undef() -> V { V::Undef }
/// a value the original test builds with a library outside the package (`List([...])`, `Map({...})`)
pub fn port(id: &str, args: &[V]) -> V { t::port(id, args).unwrap_or_else(|e| panic!("{id}: {}", t::show(&e))) }

/// Calls one translated export by its model id, as the original test calls the export.
pub fn call(process: &str, args: &[V]) -> Result<V, V> {
    if std::env::var("CRATE").is_ok() { if let Some(r) = crate_call(process, args) { return r; } }
    t::call_process(process, args)
}
fn txt(v: &V) -> String { match v { V::Str(x) => x.to_string(), V::Num(x) => format!("{}", x), _ => String::new() } }
fn to_sj(v: &V) -> serde_json::Value {
    use ui_schema_rust_json_pointer::__translated::*;
    match v {
        V::Null | V::Undef => serde_json::Value::Null, V::Bool(b) => (*b).into(), V::Num(x) => serde_json::json!(x), V::Str(x) => x.to_string().into(),
        V::Arr(xs) => serde_json::Value::Array(xs.borrow().iter().map(to_sj).collect()),
        V::Obj(o) => { let o = o.borrow(); serde_json::Value::Object(o.keys.iter().zip(o.vals.iter()).map(|(k, x)| (k.to_string(), to_sj(x))).collect()) }
        V::Host(_) => match t::method(v, "toJS", &[]) { Ok(j) => to_sj(&j), Err(_) => serde_json::Value::Null },
        _ => serde_json::Value::Null,
    }
}
fn from_sj(j: &serde_json::Value) -> V {
    match j { serde_json::Value::Null => V::Null, serde_json::Value::Bool(b) => V::Bool(*b), serde_json::Value::Number(x) => n(x.as_f64().unwrap()), serde_json::Value::String(x) => s(x),
        serde_json::Value::Array(xs) => arr(xs.iter().map(from_sj).collect()), serde_json::Value::Object(m) => { let kv: Vec<(String, V)> = m.iter().map(|(k, x)| (k.clone(), from_sj(x))).collect(); obj(kv.iter().map(|(k, x)| (k.as_str(), x.clone())).collect()) } }
}
/// the jsonptr crate in place of our port, for the functions it has (None: no counterpart, ours answers)
fn crate_call(process: &str, args: &[V]) -> Option<Result<V, V>> {
    use jsonptr::{Pointer, PointerBuf, Token};
    let a0 = args.first().cloned().unwrap_or(V::Undef);
    Some(match process {
        "escapePointer_escapePointer" => Ok(s(Token::new(txt(&a0)).encoded())),
        "unescapePointer_unescapePointer" => match Token::from_encoded(&txt(&a0)) { Ok(t) => Ok(s(t.decoded().as_ref())), Err(e) => Err(s(&e.to_string())) },
        "pointerToKeySeq_pointerToKeySeq" => match Pointer::parse(&txt(&a0)) { Ok(p) => port_call("immutable.List", &[arr(p.tokens().map(|t| s(t.decoded().as_ref())).collect())]), Err(e) => Err(s(&e.to_string())) },
        "toPointer_toPointer" => { let ks: Vec<String> = match &a0 { V::Arr(xs) => xs.borrow().iter().map(txt).collect(), V::Host(_) => match t::method(&a0, "toArray", &[]) { Ok(V::Arr(xs)) => xs.borrow().iter().map(txt).collect(), _ => vec![] }, _ => vec![] }; Ok(s(PointerBuf::from_tokens(ks.iter().map(|k| Token::new(k.as_str()))).as_str())) }
        "resolvePointer_resolvePointer" => { use jsonptr::resolve::Resolve; let data = to_sj(&args.get(1).cloned().unwrap_or(V::Undef)); match Pointer::parse(&txt(&a0)) { Ok(p) => match data.resolve(p) { Ok(x) => Ok(from_sj(x)), Err(_) => Ok(V::Undef) }, Err(e) => Err(s(&e.to_string())) } }
        _ => return None,
    })
}

/// The answer's method called as the test calls it before matching (`expect(x.equals(y)).toBe(true)`).
pub fn through(got: Result<V, V>, method: &str, args: &[V]) -> Result<V, V> {
    let v = got?;
    t::method(&v, method, args)
}

fn answer(got: Result<V, V>, test: &str) -> V { got.unwrap_or_else(|e| panic!("{test}: threw {}", t::show(&e))) }

/// jest `toBe` (Object.is)
pub fn to_be(got: Result<V, V>, want: V, test: &str) {
    let v = answer(got, test);
    assert!(t::same_value(&v, &want), "{test}: got {}, want {}", t::show(&v), t::show(&want));
}
/// jest `toEqual`
pub fn to_equal(got: Result<V, V>, want: V, test: &str) {
    let v = answer(got, test);
    assert!(deep(&v, &want, false), "{test}: got {}, want {}", t::show(&v), t::show(&want));
}
/// jest `toStrictEqual`
pub fn to_strict_equal(got: Result<V, V>, want: V, test: &str) {
    let v = answer(got, test);
    assert!(deep(&v, &want, true), "{test}: got {}, want {}", t::show(&v), t::show(&want));
}
/// jest `toThrow` (any throw)
pub fn to_throw(got: Result<V, V>, test: &str) { assert!(got.is_err(), "{test}: expected a throw, got {}", got.map(|v| t::show(&v)).unwrap_or_default()); }

fn deep(a: &V, b: &V, strict: bool) -> bool {
    if t::is_immutable(a) || t::is_immutable(b) { return t::is_immutable(a) && t::is_immutable(b) && t::immutable_kind(a) == t::immutable_kind(b) && t::immutable_equals(a, b); }
    match (a, b) {
        (V::Arr(x), V::Arr(y)) => { let (x, y) = (x.borrow(), y.borrow()); x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| deep(p, q, strict)) }
        (V::Obj(x), V::Obj(y)) => {
            let (x, y) = (x.borrow(), y.borrow());
            if strict && x.class != y.class { return false; }
            let keys = |o: &t::Obj| o.keys.iter().zip(&o.vals).filter(|(_, v)| strict || !matches!(v, V::Undef)).map(|(k, _)| k.clone()).collect::<Vec<_>>();
            let (kx, ky) = (keys(&x), keys(&y));
            kx.len() == ky.len() && kx.iter().all(|k| ky.contains(k) && deep(&x.get(k).unwrap_or(V::Undef), &y.get(k).unwrap_or(V::Undef), strict))
        }
        _ => t::same_value(a, b),
    }
}

// ---- test programs: the original test's own steps before its assertion ------------------------------------------------
// What the generated programs call: one function per form of the cases' program terms (convert/src/package/cases.mjs).
// Every step and value of a test is written by the pipeline from the test's syntax tree; these only say what each form
// means, as the JavaScript replay (replay-cases.mjs) does.
pub use t::rt;
pub type R = Result<V, V>;

/// a program's answer or the step that threw, as the original test reports it
pub fn steps_ran(r: Result<(), V>, test: &str) { if let Err(e) = r { panic!("{test}: a step threw {}", t::show(&e)); } }
/// `o[k]` / `o.k` (`o?.k` when `opt`): a TypeError on null or undefined, as JavaScript reads it
pub fn get_key(o: &V, k: &V, opt: bool) -> R { if opt { rt::property(o, k) } else { rt::member(o, k) } }
/// `o[k] = x`
pub fn set_key(o: &V, k: &V, x: V) -> R { rt::put(o, k, x.clone())?; Ok(x) }
/// `o.name(...args)` (`o?.name(...)` when `opt`)
pub fn method_of(o: &V, name: &str, args: &[V], opt: bool) -> R { if opt && matches!(o, V::Undef | V::Null) { return Ok(V::Undef); } t::method(o, name, args) }
/// `f(...args)` of a value the test holds
pub fn invoke(f: &V, args: &[V]) -> R { rt::call(f, args) }
/// `f(...xs)`: a list's items as the arguments
pub fn spread_args(xs: &V) -> Result<Vec<V>, V> { Ok(items(xs)?) }
/// an exported function, class or module value used as a value
pub fn export_value(id: &str, name: &str) -> R { t::export_value(id, name) }
pub fn class_value(id: &str) -> R { t::class_value(id) }
/// a module-level value of the package (an object of validators, a plugin), read once
pub fn module_value(id: &str) -> R { t::call_process(id, &[]) }
/// `new K(...args)` of an exported class
pub fn class_new(id: &str, args: &[V]) -> R { t::class_new(id, args) }
/// `new Error(message)` and its kin
pub fn error_new(class: &str, args: &[V]) -> R { let m = match args.first() { Some(V::Undef) | None => String::new(), Some(x) => rt::to_str(x)? }; Ok(rt::error(class, &m)) }
/// a function the test builds (its body written from the model)
pub fn lambda(f: impl Fn(&[V]) -> R + 'static) -> V { rt::native(f) }
pub fn arg(args: &[V], i: usize) -> V { rt::arg(args, i) }
/// the items of a list, List, Set or Map values, as `for...of` walks them
pub fn items(v: &V) -> Result<Vec<V>, V> { match t::port("js.items", &[v.clone(), V::Undef])? { V::Arr(xs) => Ok(xs.borrow().clone()), x => Ok(vec![x]) } }
/// `` `a${x}b` ``
pub fn template(parts: &[&str], args: &[V]) -> R { let mut out = String::new(); for (i, p) in parts.iter().enumerate() { out.push_str(p); if let Some(a) = args.get(i) { out.push_str(&rt::to_str(a)?); } } Ok(s(&out)) }
/// `typeof`, `!`, `===` and the other operators, as JavaScript means them
pub fn op(name: &str, a: &[V]) -> R {
    let x = |i: usize| a.get(i).cloned().unwrap_or(V::Undef);
    Ok(match name {
        "===" => V::Bool(rt::strict_eq(&x(0), &x(1))), "!==" => V::Bool(!rt::strict_eq(&x(0), &x(1))),
        "==" => rt::loose_equal(&x(0), &x(1))?, "!=" => rt::not(&rt::loose_equal(&x(0), &x(1))?),
        "<" => rt::compare("lt", &x(0), &x(1))?, ">" => rt::compare("gt", &x(0), &x(1))?, "<=" => rt::compare("le", &x(0), &x(1))?, ">=" => rt::compare("ge", &x(0), &x(1))?,
        "+" => if a.len() == 1 { rt::n(rt::to_num(&x(0))?) } else { rt::add(&x(0), &x(1))? },
        "-" => if a.len() == 1 { rt::neg(&x(0))? } else { rt::arith("sub", &x(0), &x(1))? },
        "*" => rt::arith("mul", &x(0), &x(1))?, "/" => rt::arith("div", &x(0), &x(1))?, "%" => rt::remainder(&x(0), &x(1))?,
        "!" => rt::not(&x(0)), "typeof" => rt::type_of(&x(0)), "void" => V::Undef,
        "in" => rt::has_property(&x(1), &x(0))?, "instanceof" => V::Bool(instance_of(&x(0), &x(1))),
        // {...a, b: 1}: the parts in order; [...xs, y]: a list's runs come as lists
        "{...}" => { let mut all = vec![obj(vec![])]; all.extend(a.iter().cloned()); t::port("js.Object.assign", &all)? }
        "[...]" => { let mut out = Vec::new(); for p in a { out.extend(items(p)?); } arr(out) }
        // ({a, ...rest}): the object's other own properties
        "rest" => { let named: Vec<String> = items(&x(1))?.iter().map(rt::to_str).collect::<Result<_, _>>()?; let mut o = t::Obj::default(); if let V::Obj(src) = &x(0) { let src = src.borrow(); for (k, v) in src.keys.iter().zip(&src.vals) { if !named.iter().any(|n| n.as_str() == &**k) { o.set(k, v.clone()); } } } V::Obj(std::rc::Rc::new(rt::Marked::new(o))) }
        other => return Err(rt::type_error(&format!("no operator {other} in the test programs' runtime"))),
    })
}
/// `x instanceof K`: an exported class, or a JavaScript global the test names (Function, Array, Object, Error ...)
pub fn instance_of(v: &V, k: &V) -> bool {
    if let V::Obj(o) = k {
        let o = o.borrow();
        if let Some(c) = &o.class_of { return rt::is_instance(v, c.id); }
        if let Some(g) = o.get("$global").and_then(|g| rt::to_str(&g).ok()) {
            return match g.as_str() {
                "Function" => matches!(&*rt::to_str(&rt::type_of(v)).unwrap_or_default(), "function"),
                "Array" => matches!(v, V::Arr(_)),
                "Object" => matches!(v, V::Obj(_) | V::Arr(_) | V::Func(_) | V::Host(_)),
                e => matches!(v, V::Obj(x) if x.borrow().class.as_deref() == Some(e)),
            };
        }
    }
    false
}
/// a library function, JavaScript global or Node module the test calls; Node's path, url and fs are the test's own
/// machinery (reading the fixture files copied beside the tests), the same on every side
thread_local! {
    // every spy the test made, with the implementation it answers as now (test.spy-answer changes it)
    static SPIES: std::cell::RefCell<Vec<(V, std::rc::Rc<std::cell::RefCell<V>>)>> = std::cell::RefCell::new(Vec::new());
    // how to put back each member test.spy-on replaced, latest last (test.spies.restore, spy.mockRestore())
    static RESTORES: std::cell::RefCell<Vec<(V, V)>> = std::cell::RefCell::new(Vec::new());
}
/// a function the test makes that keeps its calls and answers as its implementation, else as the member it stands in
/// for (called on its object), else undefined. It is jest's mock function as a value: `mock.calls`, `mock.results`,
/// and the methods a test calls on it (mockClear, mockReset, mockRestore, mockReturnValue(Once),
/// mockImplementation(Once), mockResolvedValue), each answering the spy so calls chain
fn spy(imp: V, own: V, this: V) -> V {
    use std::{cell::RefCell, rc::Rc};
    let (calls, results) = (arr(vec![]), arr(vec![]));
    let imp = Rc::new(RefCell::new(imp));
    let once: Rc<RefCell<std::collections::VecDeque<V>>> = Rc::default();
    let (cur, queue, c2, r2) = (imp.clone(), once.clone(), calls.clone(), results.clone());
    let f = rt::native(move |xs: &[V]| {
        if let V::Arr(c) = &c2 { c.borrow_mut().push(arr(xs.to_vec())); }
        let next = queue.borrow_mut().pop_front();
        let now = next.unwrap_or_else(|| cur.borrow().clone());
        let out = if matches!(now, V::Func(_)) { rt::call(&now, xs) } else if matches!(own, V::Func(_)) { rt::call_this(&own, &this, xs) } else { Ok(V::Undef) };
        if let V::Arr(r) = &r2 { r.borrow_mut().push(match &out { Ok(v) => obj(vec![("type", s("return")), ("value", v.clone())]), Err(e) => obj(vec![("type", s("throw")), ("value", e.clone())]) }); }
        out
    });
    let _ = rt::put(&f, &s("mock"), obj(vec![("calls", calls.clone()), ("results", results.clone())]));
    // a value as an implementation answering it (mockReturnValue(v) = mockImplementation(() => v))
    let answering = |v: V| rt::native(move |_: &[V]| Ok(v.clone()));
    let clear = { let (c, r) = (calls.clone(), results.clone()); move || { for x in [&c, &r] { if let V::Arr(x) = x { x.borrow_mut().clear(); } } } };
    let me = f.clone();
    let method = |name: &str, body: Rc<dyn Fn(&[V]) -> R>| { let _ = rt::put(&me, &s(name), rt::native(move |xs: &[V]| body(xs))); };
    let back = |f: &V| { let f = f.clone(); move || f.clone() };
    { let (clear, back) = (clear.clone(), back(&f)); method("mockClear", Rc::new(move |_| { clear(); Ok(back()) })); }
    { let (clear, back, imp, once) = (clear.clone(), back(&f), imp.clone(), once.clone()); method("mockReset", Rc::new(move |_| { clear(); *imp.borrow_mut() = V::Undef; once.borrow_mut().clear(); Ok(back()) })); }
    { let (clear, back) = (clear.clone(), back(&f)); let me = f.clone(); method("mockRestore", Rc::new(move |_| { clear(); restore_spy(&me)?; Ok(back()) })); }
    { let (imp, back) = (imp.clone(), back(&f)); method("mockImplementation", Rc::new(move |xs| { *imp.borrow_mut() = xs.first().cloned().unwrap_or(V::Undef); Ok(back()) })); }
    { let (once, back) = (once.clone(), back(&f)); method("mockImplementationOnce", Rc::new(move |xs| { once.borrow_mut().push_back(xs.first().cloned().unwrap_or(V::Undef)); Ok(back()) })); }
    { let (imp, back) = (imp.clone(), back(&f)); method("mockReturnValue", Rc::new(move |xs| { *imp.borrow_mut() = answering(xs.first().cloned().unwrap_or(V::Undef)); Ok(back()) })); }
    { let (once, back) = (once.clone(), back(&f)); method("mockReturnValueOnce", Rc::new(move |xs| { once.borrow_mut().push_back(answering(xs.first().cloned().unwrap_or(V::Undef))); Ok(back()) })); }
    { let (imp, back) = (imp.clone(), back(&f)); method("mockResolvedValue", Rc::new(move |xs| { *imp.borrow_mut() = answering(settled(xs.first().cloned().unwrap_or(V::Undef))); Ok(back()) })); }
    SPIES.with(|sp| sp.borrow_mut().push((f.clone(), imp)));
    f
}
/// the test runner's own object as a value (`jest`, `vi`), for the original's test code the case reader doesn't read
/// as test concepts (a class in a test's locals with a field `update = jest.fn()`): its members are the same concepts
/// (cases.mjs: fn = test.spy, spyOn = test.spy-on, RUNNER_CONCEPTS for the rest)
fn runner_globals() {
    thread_local! { static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    if DONE.with(|d| d.replace(true)) { return; }
    let concept = |id: &'static str| rt::native(move |xs: &[V]| port_call(id, xs));
    let runner = obj(vec![
        ("fn", rt::native(|xs: &[V]| Ok(spy(rt::arg(xs, 0), V::Undef, V::Undef)))),
        ("spyOn", rt::native(|xs: &[V]| port_call("test.spy-on", &[rt::arg(xs, 0), rt::arg(xs, 1), rt::arg(xs, 2), V::Undef]))),
        ("useFakeTimers", concept("test.timers.fake")), ("useRealTimers", concept("test.timers.real")),
        ("runAllTimers", concept("test.timers.run-all")), ("runOnlyPendingTimers", concept("test.timers.run-pending")),
        ("advanceTimersByTime", concept("test.timers.advance")),
        ("restoreAllMocks", concept("test.spies.restore")), ("clearAllMocks", concept("test.spies.clear")),
    ]);
    t::define_global("jest", runner.clone());
    t::define_global("vi", runner);
}
/// put back the member a spy stands in for (test.spy-on made it), once
fn restore_spy(spy: &V) -> R {
    let undo = RESTORES.with(|r| { let mut r = r.borrow_mut(); r.iter().position(|(x, _)| rt::strict_eq(x, spy)).map(|i| r.remove(i).1) });
    if let Some(undo) = undo { rt::call(&undo, &[])?; }
    Ok(V::Undef)
}
pub fn port_call(id: &str, args: &[V]) -> R {
    let a = |i: usize| args.get(i).cloned().unwrap_or(V::Undef);
    let text = |i: usize| rt::to_str(&a(i));
    match id {
        "js.JSON.parse" => t::json_parse(&a(0)),
        "node:url.fileURLToPath" => Ok(s(text(0)?.strip_prefix("file://").unwrap_or(&text(0)?))),
        "node:path.dirname" => { let p = text(0)?; Ok(s(match p.rfind('/') { Some(0) => "/", Some(i) => &p[..i], None => "." })) }
        "node:path.join" => { let parts = args.iter().map(rt::to_str).collect::<Result<Vec<_>, _>>()?; Ok(s(&normalize(&parts.join("/")))) }
        "node:path.resolve" => { let mut p = String::new(); for x in args { let x = rt::to_str(x)?; if x.starts_with('/') { p = x } else { p = format!("{p}/{x}") } } Ok(s(&normalize(&p))) }
        "node:path.basename" => { let p = text(0)?; Ok(s(p.rsplit('/').next().unwrap_or(""))) }
        "node:fs.readFileSync" | "node:fs/promises.readFile" => {
            let p = text(0)?;
            let body = std::fs::read_to_string(&p).map_err(|e| rt::error("Error", &format!("ENOENT: {e}, open '{p}'")))?;
            Ok(if id.ends_with("readFile") { settled(s(&body)) } else { s(&body) })
        }
        // testing-library's render: the element rendered by the translated React runtime into a tree of host nodes, and
        // its queries over that tree (as the DOM testing library reads a rendered container)
        "@testing-library/react.render" | "test.render" => {
            let kids = t::render_tree(&a(0))?;
            let root = rt::obj(vec![("$tag", s("div")), ("$props", obj(vec![])), ("$kids", kids)]);
            let container = element(&root);
            let (r1, r2, r3, r4, r5, r6) = (root.clone(), root.clone(), root.clone(), root.clone(), root.clone(), root.clone());
            // the element itself rides along, for the checks asked by meaning (test.find)
            if let V::Obj(c) = &container { c.borrow_mut().set("$element", a(0)); }
            Ok(obj(vec![
                ("$element", a(0)),
                ("container", container),
                ("queryByText", rt::native(move |q: &[V]| { let hits = by_text(&r1, &rt::arg(q, 0))?; if hits.len() > 1 { return Err(rt::error("Error", &format!("Found multiple elements with the text: {}", t::show(&rt::arg(q, 0))))); } Ok(hits.first().map(element).unwrap_or(V::Null)) })),
                ("getByText", rt::native(move |q: &[V]| one_by_text(&r2, q))),
                ("queryAllByText", rt::native(move |q: &[V]| Ok(arr(by_text(&r3, &rt::arg(q, 0))?.iter().map(element).collect())))),
                // find* waits for what get* finds: the translated tree is drawn with its effects run, so it settles at once
                // with get*'s answer (a rejection where get* throws)
                ("getAllByText", rt::native(move |q: &[V]| all_by_text(&r4, q))),
                ("findByText", rt::native(move |q: &[V]| Ok(match one_by_text(&r5, q) { Ok(v) => settled(v), Err(e) => rejected(e) }))),
                ("findAllByText", rt::native(move |q: &[V]| Ok(match all_by_text(&r6, q) { Ok(v) => settled(v), Err(e) => rejected(e) }))),
            ]))
        }
        // test.find (convert/src/package/test-lowering.mjs): what a check looks for, by meaning, on the screen the
        // element draws: the first thing found or null, or all of them
        "test.find" => {
            let el = rt::property(&a(0), &s("$element"))?;
            let found = t::ui_find(&el, &a(1))?;
            Ok(if rt::truthy(&a(2)) { arr(found) } else { found.into_iter().next().unwrap_or(V::Null) })
        }
        // test.spy (package cases reads jest.fn / vi.fn as it): a function the test makes that keeps its calls and answers
        // as its implementation does (undefined without one)
        "test.spy" => Ok(spy(a(0), V::Undef, V::Undef)),
        // test.spy-answer (spy.mockReturnValue(v) later): the spy answers as this implementation from then on
        "test.spy-answer" => {
            let f = a(0);
            SPIES.with(|sp| sp.borrow().iter().find(|(x, _)| rt::strict_eq(x, &f)).map(|(_, imp)| *imp.borrow_mut() = a(1))).ok_or_else(|| s("test.spy-answer: not a spy"))?;
            Ok(f)
        }
        // test.spy-on (jest.spyOn): the object's member, or its getter or setter, replaced by a spy answering as the
        // implementation given, else as the member's own (called on the object)
        // test.find-test-id (cases.mjs: screen.getByTestId(id) ...): the page's elements under document.body whose
        // data-testid is id, answered as testing-library's query does: how = {all, missing: "throw" | "null", wait}
        "test.find-test-id" => {
            let id = rt::to_str(&a(0))?;
            let how = a(1);
            let flag = |k: &str| rt::property(&how, &s(k)).map(|v| rt::truthy(&v)).unwrap_or(false);
            let (all, wait) = (flag("all"), flag("wait"));
            let quiet = rt::property(&how, &s("missing")).ok().and_then(|v| rt::to_str(&v).ok()).as_deref() == Some("null");
            let body = rt::property(&t::port("js.global.document", &[])?, &s("body"))?;
            let sel = format!("[data-testid=\"{}\"]", id.replace('\\', "\\\\").replace('"', "\\\""));
            let found = items(&t::method(&body, "querySelectorAll", &[s(&sel)])?)?;
            let said = format!("[data-testid=\"{id}\"]");
            let answer: R = if found.is_empty() {
                if quiet { Ok(if all { arr(vec![]) } else { V::Null }) } else { Err(rt::error("TestingLibraryElementError", &format!("Unable to find an element by: {said}"))) }
            } else if !all && found.len() > 1 {
                Err(rt::error("TestingLibraryElementError", &format!("Found multiple elements by: {said}")))
            } else if all { Ok(arr(found)) } else { Ok(found[0].clone()) };
            Ok(if wait { match answer { Ok(v) => settled(v), Err(e) => rejected(e) } } else { answer? })
        }
        // test.event (cases.mjs: fireEvent.<name>(el, init)): the event @testing-library/dom's createEvent makes, its
        // init the name's defaults and the test's, a target's values set on the element first, made by the page's own
        // constructor of that kind (its Event when the page has none), the data transfer kept on it
        "test.event" => {
            let (node, kind) = (a(0), rt::to_str(&a(2))?);
            let all = t::port("js.Object.assign", &[obj(vec![]), a(3), if matches!(a(4), V::Undef | V::Null) { obj(vec![]) } else { a(4) }])?;
            let target = rt::property(&all, &s("target"))?;
            if let V::Obj(o) = &target { let es: Vec<(String, V)> = { let o = o.borrow(); o.keys.iter().map(|k| k.to_string()).zip(o.vals.iter().cloned()).collect() }; for (k, v) in es { rt::put(&node, &s(&k), v)?; } }
            t::port("js.deleteProperty", &[all.clone(), s("target")])?;
            let ev = match port_call(&format!("js.new.{kind}"), &[a(1), all.clone()]) { Ok(e) => e, Err(_) => port_call("js.new.Event", &[a(1), all.clone()])? };
            for k in ["dataTransfer", "clipboardData"] { let v = rt::property(&all, &s(k))?; if !matches!(v, V::Undef) && matches!(rt::property(&ev, &s(k)), Ok(V::Undef)) { rt::put(&ev, &s(k), v)?; } }
            Ok(ev)
        }
        // test.spies.clear (jest.clearAllMocks): every spy's calls forgotten; test.spies.restore (jest.restoreAllMocks):
        // every member a spy stands in for put back, latest first
        "test.spies.clear" => {
            let all: Vec<V> = SPIES.with(|sp| sp.borrow().iter().map(|(f, _)| f.clone()).collect());
            for f in all { if let Ok(m @ V::Func(_)) = rt::property(&f, &s("mockClear")) { rt::call(&m, &[])?; } }
            Ok(V::Undef)
        }
        "test.spies.restore" => {
            while let Some((_, undo)) = RESTORES.with(|r| r.borrow_mut().pop()) { rt::call(&undo, &[])?; }
            Ok(V::Undef)
        }
        "test.spy-on" => {
            let (o, name, access, imp) = (a(0), a(1), a(2), a(3));
            let own = if matches!(access, V::Undef) { rt::property(&o, &name)? } else { V::Undef };
            let spy = spy(imp, own.clone(), o.clone());
            // how to put it back: the member it was, an own one set again, else the own one the spy is removed
            let had = rt::truthy(&rt::has_own(&o, &name)?);
            let (o2, n2) = (o.clone(), name.clone());
            let undo = rt::native(move |_: &[V]| { if had && matches!(own, V::Func(_)) { rt::put(&o2, &n2, own.clone())?; } else { t::port("js.deleteProperty", &[o2.clone(), n2.clone()])?; } Ok(V::Undef) });
            RESTORES.with(|r| r.borrow_mut().push((spy.clone(), undo)));
            match rt::to_str(&access).ok().as_deref() {
                Some(k @ ("get" | "set")) => { rt::define_property(&o, &name, &rt::obj(vec![(k, spy.clone())]))?; }
                _ => { rt::put(&o, &name, spy.clone())?; }
            }
            Ok(spy)
        }
        // test.expect (an assertion inside a function the test builds): checked where it runs, as the test's own are
        "test.expect" => {
            let matcher = rt::to_str(&a(0))?;
            expect(&matcher, Ok(a(1)), if args.len() > 3 { Some(a(3)) } else { None }, rt::truthy(&a(2)), "an assertion inside a function the test builds");
            Ok(V::Undef)
        }
        // test.find-text (convert/src/package/test-lowering.mjs): what a check finds by its text on the screen the
        // element draws, as testing-library's getByText ... ask: how = {all, missing: "throw" | "null", wait}
        "test.find-text" => {
            let el = rt::property(&a(0), &s("$element"))?;
            let how = a(2);
            let flag = |k: &str| rt::property(&how, &s(k)).map(|v| rt::truthy(&v)).unwrap_or(false);
            let (all, wait) = (flag("all"), flag("wait"));
            let quiet = rt::property(&how, &s("missing")).ok().and_then(|v| rt::to_str(&v).ok()).as_deref() == Some("null");
            let found = t::ui_find_text(&el, &a(1))?;
            let said = t::show(&a(1));
            let answer: R = if found.is_empty() {
                if quiet { Ok(if all { arr(vec![]) } else { V::Null }) } else { Err(rt::error("Error", &format!("Unable to find an element with the text: {said}"))) }
            } else if !all && found.len() > 1 {
                Err(rt::error("Error", &format!("Found multiple elements with the text: {said}")))
            } else if all { Ok(arr(found)) } else { Ok(found[0].clone()) };
            Ok(if wait { match answer { Ok(v) => settled(v), Err(e) => rejected(e) } } else { answer? })
        }
        _ => t::port(id, args),
    }
}

// ---- the rendered tree as the DOM testing library sees it ------------------------------------------------------------
fn kids_of(n: &V) -> Vec<V> { match rt::property(n, &s("$kids")) { Ok(V::Arr(xs)) => xs.borrow().clone(), _ => vec![] } }
fn is_el(n: &V) -> bool { matches!(n, V::Obj(_)) }
fn prop(n: &V, k: &str) -> Option<String> { let p = rt::property(n, &s("$props")).ok()?; match rt::property(&p, &s(k)).ok()? { V::Undef | V::Null => None, x => rt::to_str(&x).ok() } }
fn text_content(n: &V) -> String { if let V::Str(t) = n { return t.to_string(); } kids_of(n).iter().map(text_content).collect() }
/// every element under a node, in document order
fn all_elements(n: &V, out: &mut Vec<V>) { for k in kids_of(n) { if is_el(&k) { out.push(k.clone()); all_elements(&k, out); } } }
/// a simple selector: `tag`, `#id`, `.class`, or one tag with ids and classes after it (`div.a.b`)
fn matches_selector(n: &V, sel: &str) -> bool {
    let sel = sel.trim();
    let mut parts = vec![]; let mut cur = String::new();
    for c in sel.chars() { if (c == '.' || c == '#') && !cur.is_empty() { parts.push(cur.clone()); cur.clear(); } cur.push(c); }
    if !cur.is_empty() { parts.push(cur); }
    let tag = rt::property(n, &s("$tag")).ok().and_then(|t| rt::to_str(&t).ok()).unwrap_or_default();
    let classes = prop(n, "className").unwrap_or_default();
    parts.iter().all(|p| if let Some(id) = p.strip_prefix('#') { prop(n, "id").as_deref() == Some(id) } else if let Some(c) = p.strip_prefix('.') { classes.split_whitespace().any(|x| x == c) } else { p.eq_ignore_ascii_case(&tag) })
}
/// testing-library's default text match: the element's own text children, trimmed and with whitespace collapsed, equal
/// (the queries search the document body, so the container itself is one of the elements: a fragment's text sits in it)
fn by_text(root: &V, q: &V) -> Result<Vec<V>, V> {
    let want = rt::to_str(q)?;
    let norm = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut els = vec![root.clone()]; all_elements(root, &mut els);
    Ok(els.into_iter().filter(|e| { let own: String = kids_of(e).iter().filter_map(|k| if let V::Str(t) = k { Some(t.to_string()) } else { None }).collect(); !own.is_empty() && norm(&own) == norm(&want) }).collect())
}
/// an element of the rendered tree with the DOM members tests read (querySelector, querySelectorAll, textContent ...)
fn element(n: &V) -> V {
    let (a, b) = (n.clone(), n.clone());
    let mut o = t::Obj::default();
    o.set("tagName", s(&rt::property(n, &s("$tag")).ok().and_then(|t| rt::to_str(&t).ok()).unwrap_or_default().to_uppercase()));
    o.set("textContent", s(&text_content(n)));
    o.set("id", prop(n, "id").map(|x| s(&x)).unwrap_or(s("")));
    o.set("className", prop(n, "className").map(|x| s(&x)).unwrap_or(s("")));
    o.set("querySelector", rt::native(move |q: &[V]| { let sel = rt::to_str(&rt::arg(q, 0))?; let mut els = vec![]; all_elements(&a, &mut els); Ok(els.iter().find(|e| matches_selector(e, &sel)).map(element).unwrap_or(V::Null)) }));
    o.set("querySelectorAll", rt::native(move |q: &[V]| { let sel = rt::to_str(&rt::arg(q, 0))?; let mut els = vec![]; all_elements(&b, &mut els); Ok(arr(els.iter().filter(|e| matches_selector(e, &sel)).map(element).collect())) }));
    if let Ok(p) = rt::property(n, &s("$props")) { if let Ok(v) = rt::property(&p, &s("value")) { o.set("value", v); } }
    V::Obj(std::rc::Rc::new(rt::Marked::new(o)))
}
/// a library function or global used as a value (`xs.every(List.isList)`, `instanceof Function`)
pub fn port_value(id: &str) -> V {
    // Promise as the test names it (await Promise.resolve(), new Promise(...) aside): its statics over the settled
    // values the test support awaits
    if id == "js.Promise" {
        return obj(vec![
            ("resolve", rt::native(|xs: &[V]| { let v = rt::arg(xs, 0); Ok(if is_promise(&v) { v } else { settled(v) }) })),
            ("reject", rt::native(|xs: &[V]| Ok(rejected(rt::arg(xs, 0))))),
            ("all", rt::native(|xs: &[V]| { let mut out = vec![]; for x in items(&rt::arg(xs, 0))? { match await_v(x) { Ok(v) => out.push(v), Err(e) => return Ok(rejected(e)) } } Ok(settled(arr(out))) })),
        ]);
    }
    if let Some(g) = id.strip_prefix("js.") { if ["Function", "Array", "Object", "Error", "TypeError", "RangeError", "Map", "Set", "Date", "RegExp"].contains(&g) { return obj(vec![("$global", s(g))]); } }
    let id = id.to_string();
    rt::native(move |args: &[V]| port_call(&id, args))
}
/// a path with `.` and `..` worked out, as Node's path.normalize
fn normalize(p: &str) -> String {
    let abs = p.starts_with('/');
    let mut out: Vec<&str> = Vec::new();
    for seg in p.split('/') { match seg { "" | "." => {} ".." => { if out.last().map(|l| *l != "..").unwrap_or(false) { out.pop(); } else if !abs { out.push(".."); } } x => out.push(x) } }
    let j = out.join("/");
    if abs { format!("/{j}") } else if j.is_empty() { ".".into() } else { j }
}
/// a promise already settled with a value (what Node's fs/promises answers): `.then(f)` and `await` read it
pub fn settled(v: V) -> V {
    let held = v.clone();
    let mut o = t::Obj::default();
    o.class = Some("Promise".into());
    o.set("$value", v);
    o.set("then", rt::native(move |args: &[V]| Ok(settled(rt::call(&rt::arg(args, 0), &[held.clone()])?))));
    V::Obj(std::rc::Rc::new(rt::Marked::new(o)))
}
/// a promise already rejected with a reason: `await` throws it
pub fn rejected(e: V) -> V {
    let mut o = t::Obj::default();
    o.class = Some("Promise".into());
    o.set("$reason", e);
    V::Obj(std::rc::Rc::new(rt::Marked::new(o)))
}
/// `await x`: a settled promise's value (a rejected one's reason thrown), any other value itself
fn is_promise(v: &V) -> bool { matches!(v, V::Obj(o) if o.borrow().class.as_deref() == Some("Promise")) }
pub fn await_v(v: V) -> R { if let V::Obj(o) = &v { let o = o.borrow(); if o.class.as_deref() == Some("Promise") { if let Some(e) = o.get("$reason") { return Err(e); } return Ok(o.get("$value").unwrap_or(V::Undef)); } } Ok(v) }
/// testing-library's getByText: the one element with the text, an Error for none or more
fn one_by_text(root: &V, q: &[V]) -> R { let hits = by_text(root, &rt::arg(q, 0))?; if hits.len() != 1 { return Err(rt::error("Error", &format!("Unable to find one element with the text: {}", t::show(&rt::arg(q, 0))))); } Ok(element(&hits[0])) }
/// getAllByText: every element with the text, an Error for none
fn all_by_text(root: &V, q: &[V]) -> R { let hits = by_text(root, &rt::arg(q, 0))?; if hits.is_empty() { return Err(rt::error("Error", &format!("Unable to find an element with the text: {}", t::show(&rt::arg(q, 0))))); } Ok(arr(hits.iter().map(element).collect())) }
/// `import.meta.url` of an original test file: its place among the files copied beside the tests (tests/original/)
pub fn meta_url(file: &str) -> V { s(&format!("file://{}/tests/original/{file}", env!("CARGO_MANIFEST_DIR"))) }

/// the original's assertion: jest's matcher on the subject (and `.not`), the test named in the failure
pub fn expect(matcher: &str, got: R, want: Option<V>, not: bool, test: &str) {
    if matcher == "toThrow" {
        let ok = match (&got, &want) {
            (Err(_), None) => true,
            (Err(e), Some(V::Str(m))) => { let msg = rt::to_str(&rt::property(e, &s("message")).unwrap_or(V::Undef)).unwrap_or_default(); msg.contains(&**m) }
            (Err(e), Some(k)) => instance_of(e, k),
            _ => false,
        };
        assert!(ok != not, "{test}: expected {}a throw{}, got {}", if not { "no " } else { "" }, want.as_ref().map(|w| format!(" matching {}", t::show(w))).unwrap_or_default(), match &got { Ok(v) => t::show(v), Err(e) => format!("a throw: {}", t::show(e)) });
        return;
    }
    let v = answer(got, test);
    let w = want.clone().unwrap_or(V::Undef);
    let num = |x: &V| rt::to_num(x).unwrap_or(f64::NAN);
    let ok = match matcher {
        "toBe" => t::same_value(&v, &w),
        "toEqual" => deep(&v, &w, false),
        "toStrictEqual" => deep(&v, &w, true),
        "toBeUndefined" => matches!(v, V::Undef), "toBeDefined" => !matches!(v, V::Undef), "toBeNull" => matches!(v, V::Null),
        // an element of the page (a test library's toBeInTheDocument): a found element is one of the drawn page's
        "present" => !matches!(v, V::Undef | V::Null),
        "toBeTruthy" => rt::truthy(&v), "toBeFalsy" => !rt::truthy(&v), "toBeNaN" => matches!(v, V::Num(x) if x.is_nan()),
        "toBeGreaterThan" => num(&v) > num(&w), "toBeLessThan" => num(&v) < num(&w), "toBeGreaterThanOrEqual" => num(&v) >= num(&w), "toBeLessThanOrEqual" => num(&v) <= num(&w),
        "toHaveLength" => t::same_value(&rt::property(&v, &s("length")).unwrap_or(V::Undef), &w),
        "toContain" => match &v { V::Arr(xs) => xs.borrow().iter().any(|x| rt::strict_eq(x, &w)), V::Str(t) => rt::to_str(&w).map(|m| t.contains(&*m)).unwrap_or(false), _ => t::method(&v, "includes", &[w.clone()]).map(|r| rt::truthy(&r)).unwrap_or(false) },
        "toHaveProperty" => rt::has_property(&v, &w).map(|r| rt::truthy(&r)).unwrap_or(false),
        "toBeInstanceOf" => instance_of(&v, &w),
        "toMatchObject" => subset(&v, &w),
        other => panic!("{test}: no check for the matcher {other}"),
    };
    let at = if !ok && !not && matches!(matcher, "toEqual" | "toStrictEqual") { where_differ(&v, &w, matcher == "toStrictEqual", "").map(|d| format!(" (first difference at {d})")).unwrap_or_default() } else { String::new() };
    assert!(ok != not, "{test}: got {}, {}{matcher} {}{at}", t::show(&v), if not { "not " } else { "" }, t::show(&w));
}
/// jest `toMatchObject`: every property the expected object names matches, recursively (lists item by item)
fn subset(a: &V, b: &V) -> bool {
    match (a, b) {
        (_, V::Obj(y)) if !t::is_immutable(b) => {
            if !matches!(a, V::Obj(_) | V::Arr(_) | V::Func(_) | V::Host(_)) { return false; }
            let y = y.borrow();
            y.keys.iter().zip(&y.vals).all(|(k, w)| subset(&rt::property(a, &s(k)).unwrap_or(V::Undef), w))
        }
        (V::Arr(x), V::Arr(y)) => { let (x, y) = (x.borrow(), y.borrow()); x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| subset(p, q)) }
        _ => deep(a, b, false),
    }
}

/// where two values first differ for toEqual / toStrictEqual (a path, and what differs there), for the failure message
fn where_differ(a: &V, b: &V, strict: bool, path: &str) -> Option<String> {
    if deep(a, b, strict) { return None; }
    match (a, b) {
        (V::Arr(x), V::Arr(y)) => {
            let (x, y) = (x.borrow(), y.borrow());
            if x.len() != y.len() { return Some(format!("{path}: length {} vs {}", x.len(), y.len())); }
            x.iter().zip(y.iter()).enumerate().find_map(|(i, (p, q))| where_differ(p, q, strict, &format!("{path}[{i}]")))
        }
        (V::Obj(x), V::Obj(y)) if !t::is_immutable(a) && !t::is_immutable(b) => {
            let (xo, yo) = (x.borrow(), y.borrow());
            if strict && xo.class != yo.class { return Some(format!("{path}: class {:?} vs {:?}", xo.class, yo.class)); }
            for k in xo.keys.iter().chain(yo.keys.iter()) {
                let (p, q) = (xo.get(k).unwrap_or(V::Undef), yo.get(k).unwrap_or(V::Undef));
                if strict && (xo.get(k).is_some() != yo.get(k).is_some()) { return Some(format!("{path}.{k}: present on one side only ({} vs {})", t::show(&p), t::show(&q))); }
                if let Some(d) = where_differ(&p, &q, strict, &format!("{path}.{k}")) { return Some(d); }
            }
            Some(format!("{path}: {} vs {}", t::show(a), t::show(b)))
        }
        _ => Some(format!("{}: {} ({}) vs {} ({})", if path.is_empty() { "the value" } else { path }, t::show(a), rt::to_str(&rt::type_of(a)).unwrap_or_default(), t::show(b), rt::to_str(&rt::type_of(b)).unwrap_or_default())),
    }
}

// ---- recorded uses: the answer in the recorder's encoding (convert/src/record/record-runtime.cjs enc, immutable-js's
// codec adapters/library/immutable/codec.cjs), as the canonical text the proof contract compares (same-call.json) ----
const ERROR_CLASSES: &[&str] = &["Error", "TypeError", "RangeError", "SyntaxError", "ReferenceError", "EvalError", "URIError", "AggregateError"];
/// JSON text of a string as JavaScript's JSON.stringify writes it
fn json_str(t: &str, out: &mut String) {
    out.push('"');
    for c in t.chars() {
        match c { '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"), '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"), '\u{8}' => out.push_str("\\b"), '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)), c => out.push(c) }
    }
    out.push('"');
}
/// a value encoded as the recorder encodes it, written as JSON text with keys in their order
pub fn encode(v: &V, out: &mut String, depth: usize) {
    use ui_schema_rust_json_pointer::adapters::immutable as im;
    if depth > 40 { out.push_str("{\"$deep\":1}"); return; }
    match v {
        V::Undef => out.push_str("{\"$u\":1}"),
        V::Null => out.push_str("null"),
        V::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        V::Num(x) => { let x = *x; if x.is_nan() { out.push_str("{\"$n\":\"NaN\"}") } else if x.is_infinite() { out.push_str(if x > 0.0 { "{\"$n\":\"Inf\"}" } else { "{\"$n\":\"-Inf\"}" }) } else if x == 0.0 && x.is_sign_negative() { out.push_str("{\"$n\":\"-0\"}") } else { out.push_str(&rt::to_str(v).unwrap_or_default()) } }
        V::Str(t) => json_str(t, out),
        V::Arr(xs) => { out.push('['); for (i, x) in xs.borrow().iter().enumerate() { if i > 0 { out.push(','); } encode(x, out, depth + 1); } out.push(']'); }
        V::Func(f) => {
            out.push_str("{\"$fn\":");
            let nm = if STUBS.with(|st| st.borrow().contains(&(std::rc::Rc::as_ptr(f) as *const u8 as usize))) { "aoStub".to_string() } else { match rt::property(v, &s("name")) { Ok(V::Str(t)) => t.to_string(), _ => String::new() } };
            json_str(if nm.is_empty() { "anonymous" } else { &nm }, out); out.push('}');
        }
        _ if im::as_coll(v).is_some() => {
            let c = im::as_coll(v).unwrap();
            let kind = match c.kind { im::Kind::Record => "Record", im::Kind::OrderedMap => "OrderedMap", im::Kind::Map | im::Kind::KeyedSeq => "Map", im::Kind::List | im::Kind::IndexedSeq => "List", _ => "Set" };
            out.push_str("{\"$imm\":"); json_str(kind, out); out.push_str(",\"v\":[");
            // an unordered Map or Set promises no order: its entries in the order of their encoded keys, as the recorded
            // answers are lowered (package/test-lowering.mjs abstractValue); which order a hash put them in is the library's own
            let unordered = kind == "Map" || kind == "Set";
            let mut parts: Vec<(String, String)> = if c.kind.keyed() {
                c.es().iter().map(|(k, x)| { let (mut a, mut b) = (String::new(), String::new()); encode(k, &mut a, depth + 1); encode(x, &mut b, depth + 1); (a.clone(), format!("[{a},{b}]")) }).collect()
            } else { c.xs().iter().map(|x| { let mut a = String::new(); encode(x, &mut a, depth + 1); (a.clone(), a) }).collect() };
            if unordered { parts.sort_by(|a, b| a.0.cmp(&b.0)); }
            out.push_str(&parts.into_iter().map(|p| p.1).collect::<Vec<_>>().join(","));
            out.push_str("]}");
        }
        // a React element or component object ($$typeof): its type's displayName, name, or the type as text
        V::Obj(o) if o.borrow().get("$$typeof").is_some() => {
            let ty = o.borrow().get("type").unwrap_or(V::Undef);
            let named = |k: &str| match rt::property(&ty, &s(k)) { Ok(V::Str(t)) if !t.is_empty() => Some(t.to_string()), _ => None };
            // (React.Fragment is a symbol; the runtime's stand-in for it is written as the symbol it stands for)
            let nm = if matches!(ty, V::Undef | V::Null | V::Bool(_)) { rt::to_str(&ty).unwrap_or_default() } else if matches!(&ty, V::Str(t) if &**t == "ao.fragment") { "Symbol(react.fragment)".to_string() } else if let V::Str(t) = &ty { t.to_string() } else { named("displayName").or_else(|| named("name")).unwrap_or_else(|| rt::to_str(&ty).unwrap_or_default()) };
            // a type with no name of its own (a function's or object's text) is "a component", as the recorded answers
            // are lowered (package/test-lowering.mjs abstractValue): which wrapper the framework used is its own affair
            let unnamed = nm.is_empty() || nm == "[object Object]" || nm.starts_with("function") || nm.starts_with("async function") || nm.starts_with("class");
            out.push_str("{\"$element\":"); json_str(if unnamed { "$component" } else { &nm }, out); out.push('}');
        }
        V::Obj(o) => {
            let o = o.borrow();
            let fields = |out: &mut String| { out.push('{'); for (i, (k, x)) in o.keys.iter().zip(o.vals.iter()).enumerate() { if i > 0 { out.push(','); } json_str(k, out); out.push(':'); encode(x, out, depth + 1); } out.push('}'); };
            match o.class.as_deref() {
                None if o.proto.is_none() => fields(out),
                Some(c) if ERROR_CLASSES.contains(&c) => { out.push_str("{\"$err\":"); json_str(c, out); out.push_str(",\"message\":"); json_str(&rt::to_str(&o.get("message").unwrap_or(V::Undef)).unwrap_or_default(), out); out.push('}'); }
                cls => { out.push_str("{\"$inst\":"); json_str(cls.or(o.proto.as_ref().map(|p| p.name)).unwrap_or("anonymous"), out); out.push_str(",\"v\":"); fields(out); out.push('}'); }
            }
        }
        _ => { out.push_str("{\"$opaque\":"); json_str(&t::show(v), out); out.push('}'); }
    }
}
thread_local! { static STUBS: std::cell::RefCell<std::collections::HashSet<usize>> = std::cell::RefCell::new(std::collections::HashSet::new()); }
/// the recording's stand-in for a callback it passed (fill's aoStub): does nothing, answers undefined, and is written back
/// as {"$fn":"aoStub"} as the recorder wrote it
pub fn ao_stub() -> V {
    let f = lambda(|_args: &[V]| -> R { Ok(V::Undef) });
    if let V::Func(r) = &f { STUBS.with(|st| st.borrow_mut().insert(std::rc::Rc::as_ptr(r) as *const u8 as usize)); }
    let _ = rt::put(&f, &s("name"), s("aoStub"));
    f
}
/// the proof contract's check for one recorded call: the translation's answer (or what it threw), encoded, is the text the
/// original's recorder wrote
/// expect_same for a TypeError about a missing value read out of a data library's own value the call was handed: null
/// and undefined both say "missing" (package/test-lowering.mjs abstractMissing), the rest of the answer exact
pub fn expect_same_missing(got: R, want: &str, threw: bool, test: &str) {
    let (side, v) = match &got { Ok(v) => (false, v.clone()), Err(e) => (true, e.clone()) };
    let mut text = String::new(); encode(&v, &mut text, 0);
    let text = text.replace(" as it is null.", " as it is missing.").replace(" as it is undefined.", " as it is missing.").replace("Cannot read properties of null", "Cannot read properties of a missing value").replace("Cannot read properties of undefined", "Cannot read properties of a missing value");
    assert!(side == threw && text == want, "{test}: the original {} {want}, the translation {} {text}", if threw { "threw" } else { "answered" }, if side { "threw" } else { "answered" });
}
/// the original's random draws for a recorded call, handed back in order while the translation runs it
pub fn with_random(draws: &[f64]) { t::set_random_draws(draws) }
pub fn expect_same(got: R, want: &str, threw: bool, test: &str) {
    let (side, v) = match &got { Ok(v) => (false, v.clone()), Err(e) => (true, e.clone()) };
    let mut text = String::new(); encode(&v, &mut text, 0);
    assert!(side == threw && text == want, "{test}: the original {} {want}, the translation {} {text}", if threw { "threw" } else { "answered" }, if side { "threw" } else { "answered" });
}
