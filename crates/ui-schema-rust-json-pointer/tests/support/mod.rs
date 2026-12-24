//! What the generated tests call: one translated export by its model id, the original test's matcher, and the
//! values the original test passes in.
//!
//! Hand-written (not generated): part of the release template in convert/src/steps/writers/rust-api/. The matchers
//! follow jest's: `toBe` is `Object.is`, `toEqual` compares contents and skips undefined properties,
//! `toStrictEqual` also compares undefined properties and classes.
#![allow(dead_code)]
pub use ui_schema_rust_json_pointer::__translated::{arr, n, obj, s, V};
use ui_schema_rust_json_pointer::__translated as t;

/// `undefined`
pub fn undef() -> V { V::Undef }
/// a value the original test builds with a library outside the package (`List([...])`, `Map({...})`)
pub fn port(id: &str, args: &[V]) -> V { t::port(id, args).unwrap_or_else(|e| panic!("{id}: {}", t::show(&e))) }

/// Calls one translated export by its model id, as the original test calls the export.
pub fn call(process: &str, args: &[V]) -> Result<V, V> { t::call_process(process, args) }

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
        _ => t::port(id, args),
    }
}
/// a library function or global used as a value (`xs.every(List.isList)`, `instanceof Function`)
pub fn port_value(id: &str) -> V {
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
    V::Obj(std::rc::Rc::new(std::cell::RefCell::new(o)))
}
/// `await x`: a settled promise's value, any other value itself
pub fn await_v(v: V) -> R { if let V::Obj(o) = &v { let o = o.borrow(); if o.class.as_deref() == Some("Promise") { return Ok(o.get("$value").unwrap_or(V::Undef)); } } Ok(v) }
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
        "toBeTruthy" => rt::truthy(&v), "toBeFalsy" => !rt::truthy(&v), "toBeNaN" => matches!(v, V::Num(x) if x.is_nan()),
        "toBeGreaterThan" => num(&v) > num(&w), "toBeLessThan" => num(&v) < num(&w), "toBeGreaterThanOrEqual" => num(&v) >= num(&w), "toBeLessThanOrEqual" => num(&v) <= num(&w),
        "toHaveLength" => t::same_value(&rt::property(&v, &s("length")).unwrap_or(V::Undef), &w),
        "toContain" => match &v { V::Arr(xs) => xs.borrow().iter().any(|x| rt::strict_eq(x, &w)), V::Str(t) => rt::to_str(&w).map(|m| t.contains(&*m)).unwrap_or(false), _ => t::method(&v, "includes", &[w.clone()]).map(|r| rt::truthy(&r)).unwrap_or(false) },
        "toHaveProperty" => rt::has_property(&v, &w).map(|r| rt::truthy(&r)).unwrap_or(false),
        "toBeInstanceOf" => instance_of(&v, &w),
        "toMatchObject" => subset(&v, &w),
        other => panic!("{test}: no check for the matcher {other}"),
    };
    assert!(ok != not, "{test}: got {}, {}{matcher} {}", t::show(&v), if not { "not " } else { "" }, t::show(&w));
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
