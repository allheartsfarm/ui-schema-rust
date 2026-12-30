// JavaScript's global objects as the ports a translated library reaches them by (js.<name>, js.new.<Class>), each
// written in Rust from the ECMAScript specification's meaning.
use crate::rt::*;

pub const ERROR_CLASSES: &[&str] = &["Error", "TypeError", "RangeError", "SyntaxError", "ReferenceError", "EvalError", "URIError"];

pub fn port(id: &str, args: &[V]) -> Option<R> {
    let a = |i| arg(args, i);
    Some(match id {
        "Number" => if args.is_empty() { Ok(n(0.0)) } else { to_num(&a(0)).map(n) },
        "Number.isNaN" => Ok(V::Bool(matches!(a(0), V::Num(x) if x.is_nan()))),
        "Number.isFinite" => Ok(V::Bool(matches!(a(0), V::Num(x) if x.is_finite()))),
        "Number.isInteger" => Ok(V::Bool(matches!(a(0), V::Num(x) if x.is_finite() && x.fract() == 0.0))),
        "isNaN" => to_num(&a(0)).map(|x| V::Bool(x.is_nan())),
        "String" => if args.is_empty() { Ok(s("")) } else { to_str(&a(0)).map(|t| s(&t)) },
        "Boolean" => Ok(V::Bool(truthy(&a(0)))),
        "Array.isArray" => Ok(V::Bool(matches!(a(0), V::Arr(_)))),
        // Array(n) / new Array(n): n empty places (holes read as undefined); Array(a, b ...): those values
        "Array" | "new.Array" => match args {
            [V::Num(x)] => if *x >= 0.0 && x.fract() == 0.0 && *x < 4294967296.0 { Ok(arr(vec![V::Undef; *x as usize])) } else { Err(error("RangeError", "Invalid array length")) },
            _ => Ok(arr(args.to_vec())),
        },
        // Object.assign(target, ...sources): each source's own enumerable properties written onto the target in order, in
        // Rust (a host-side assign would write a copy the caller's object is then synced over)
        "Object.assign" => (|| {
            let t = a(0);
            if matches!(t, V::Undef | V::Null) { return Err(type_error("Cannot convert undefined or null to object")); }
            for src in args.iter().skip(1) {
                let es: Vec<(V, V)> = match src {
                    V::Obj(o) => { let ob = o.borrow(); ob.keys.iter().map(|k| (s(k), ob.get(k).unwrap_or(V::Undef))).collect() }
                    V::Arr(xs) => xs.borrow().iter().enumerate().map(|(i, x)| (s(&i.to_string()), x.clone())).collect(),
                    V::Str(t) => u16s(t).into_iter().enumerate().map(|(i, u)| (s(&i.to_string()), s(&String::from_utf16_lossy(&[u])))).collect(),
                    h @ V::Host(_) if js_ref_of(h).is_some() => ref_entries(h).unwrap()?.into_iter().map(|(k, x)| (s(&k), x)).collect(),
                    _ => vec![],
                };
                for (k, x) in es { put(&t, &k, x)?; }
            }
            Ok(t)
        })(),
        // Object.entries / Object.values: own enumerable string-keyed properties in order (keys as Object.keys gives them)
        "Object.entries" | "Object.values" => (|| {
            let x = a(0);
            let keys = match port("Object.keys", &[x.clone()]) { Some(r) => r?, None => arr(vec![]) };
            let keys = match keys { V::Arr(k) => k.borrow().clone(), _ => vec![] };
            let mut out = Vec::with_capacity(keys.len());
            for k in keys { let v = member(&x, &k)?; out.push(if id == "Object.entries" { arr(vec![k, v]) } else { v }); }
            Ok(arr(out))
        })(),
        "Object.keys" => match a(0) { h @ V::Host(_) if js_ref_of(&h).is_some() => ref_entries(&h).unwrap().map(|es| arr(es.into_iter().map(|(k, _)| s(&k)).collect())), V::Obj(o) if !o.borrow().enum_acc.is_empty() => Ok(arr(o.borrow().enum_keys().into_iter().filter(|(k, _)| !k.starts_with(SYM_KEY)).map(|(k, _)| s(&k)).collect())), V::Obj(o) => Ok(arr(o.borrow().keys.iter().filter(|k| !k.starts_with(SYM_KEY)).map(|k| s(k)).collect())), V::Arr(xs) => Ok(arr((0..xs.borrow().len()).map(|i| s(&i.to_string())).collect())), V::Str(t) => Ok(arr((0..len16(&t)).map(|i| s(&i.to_string())).collect())), V::Undef | V::Null => Err(type_error("Cannot convert undefined or null to object")), _ => Ok(arr(vec![])) },
        _ => {
            if let Some(r) = port_more(id, args) { return Some(r); }
            if let Some(r) = port_globals(id, args) { return Some(r); }
            if let Some(c) = id.strip_prefix("new.") {
                if ERROR_CLASSES.contains(&c) { let m = match a(0) { V::Undef => String::new(), x => match to_str(&x) { Ok(t) => t, Err(e) => return Some(Err(e)) } }; return Some(Ok(error(c, &m))); }
            }
            return None;
        }
    })
}

// ---- BigInt, Symbol, Math, Array.from (json-schema thread) ---------------------------------------------------------
use num_bigint::BigInt as Big;
use num_traits::{Zero, Signed, ToPrimitive, FromPrimitive};
use std::rc::Rc;

/// a JavaScript BigInt: an adapter value with exact integer arithmetic (num-bigint)
pub struct BigIntV(pub Big);
impl Host for BigIntV { fn kind(&self) -> &'static str { "BigInt" } fn as_any(&self) -> &dyn std::any::Any { self } }
/// a JavaScript Symbol: an adapter value equal only to itself
pub struct SymbolV(pub Option<String>);
impl Host for SymbolV { fn kind(&self) -> &'static str { "Symbol" } fn as_any(&self) -> &dyn std::any::Any { self } }

pub fn big(v: &V) -> Option<&Big> { if let V::Host(h) = v { h.as_any().downcast_ref::<BigIntV>().map(|b| &b.0) } else { None } }
pub fn is_bigint(v: &V) -> bool { big(v).is_some() }
pub fn is_symbol(v: &V) -> bool { if let V::Host(h) = v { h.as_any().downcast_ref::<SymbolV>().is_some() || js_ref_of(v).map_or(false, |n| JS_SYMBOLS.with(|s| s.borrow().contains(&n))) } else { false } }
thread_local! { static JS_SYMBOLS: RefCell<std::collections::HashSet<u32>> = RefCell::new(Default::default()); }
/// a host symbol, by its live number: a symbol here (typeof, a property key)
pub fn js_symbol(n: u32) -> V { JS_SYMBOLS.with(|s| s.borrow_mut().insert(n)); js_ref(n) }
pub fn bigint(b: Big) -> V { V::Host(Rc::new(BigIntV(b))) }
pub fn bigint_from_i64(x: i64) -> V { bigint(Big::from(x)) }

/// BigInt(value), as ECMAScript's BigInt ( value ) converts it
pub fn to_bigint(v: &V) -> R {
    match v {
        _ if is_bigint(v) => Ok(v.clone()),
        V::Num(x) => {
            if !x.is_finite() || x.fract() != 0.0 { return Err(error("RangeError", &format!("The number {} cannot be converted to a BigInt because it is not an integer", num_text(*x)))); }
            Ok(bigint(Big::from_f64(*x).unwrap_or_default()))
        }
        V::Bool(b) => Ok(bigint_from_i64(*b as i64)),
        V::Str(t) => parse_bigint(t).map(bigint).ok_or_else(|| error("SyntaxError", &format!("Cannot convert {} to a BigInt", t))),
        V::Undef | V::Null => Err(type_error(&format!("Cannot convert {} to a BigInt", to_str(v).unwrap_or_default()))),
        _ if is_symbol(v) => Err(type_error("Cannot convert a Symbol value to a bigint")),
        _ => { let t = to_str(v)?; parse_bigint(&t).map(bigint).ok_or_else(|| error("SyntaxError", &format!("Cannot convert {} to a BigInt", t))) }
    }
}
/// StringToBigInt: whitespace trimmed, empty is 0, a sign only for decimals, 0x/0o/0b prefixes
pub fn parse_bigint(t: &str) -> Option<Big> {
    let t = t.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if t.is_empty() { return Some(Big::zero()); }
    let lower = t.to_ascii_lowercase();
    for (p, r) in [("0x", 16), ("0o", 8), ("0b", 2)] { if let Some(d) = lower.strip_prefix(p) { return if !d.is_empty() && d.chars().all(|c| c.is_digit(r)) { Big::parse_bytes(d.as_bytes(), r) } else { None }; } }
    let (neg, d) = match t.as_bytes()[0] { b'-' => (true, &t[1..]), b'+' => (false, &t[1..]), _ => (false, t) };
    if d.is_empty() || !d.bytes().all(|b| b.is_ascii_digit()) { return None; }
    let x = Big::parse_bytes(d.as_bytes(), 10)?; Some(if neg { -x } else { x })
}
pub fn bigint_text(b: &Big) -> String { b.to_str_radix(10) }

/// an operator with a BigInt operand: Some(answer) when either side is a BigInt (both must be), else None
pub fn bigint_op(op: &str, a: &V, b: &V) -> Option<R> {
    let (x, y) = (big(a), big(b));
    if x.is_none() && y.is_none() { return None; }
    if matches!(op, "eq") { return Some(Ok(V::Bool(matches!((x, y), (Some(p), Some(q)) if p == q)))); }
    if matches!(op, "lt" | "le" | "gt" | "ge") {
        // a BigInt compares with a number (or text) by mathematical value
        let ord = match (x, y) {
            (Some(p), Some(q)) => Some(p.cmp(q)),
            (Some(p), None) => cmp_num(p, b).map(|o| o),
            (None, Some(q)) => cmp_num(q, a).map(|o| o.reverse()),
            _ => None,
        };
        use std::cmp::Ordering::*;
        return Some(Ok(V::Bool(match (op, ord) { (_, None) => false, ("lt", Some(o)) => o == Less, ("le", Some(o)) => o != Greater, ("gt", Some(o)) => o == Greater, ("ge", Some(o)) => o != Less, _ => false })));
    }
    // + with text joins as text
    if op == "add" && (matches!(a, V::Str(_)) || matches!(b, V::Str(_))) { return None; }
    let (p, q) = match (x, y) { (Some(p), Some(q)) => (p, q), _ => return Some(Err(type_error("Cannot mix BigInt and other types, use explicit conversions"))) };
    Some(Ok(bigint(match op {
        "add" => p + q, "sub" => p - q, "mul" => p * q,
        "div" | "rem" if q.is_zero() => return Some(Err(error("RangeError", "Division by zero"))),
        "div" => p / q, "rem" => p % q,
        "pow" => { if q.is_negative() { return Some(Err(error("RangeError", "Exponent must be non-negative"))); } match q.to_u32() { Some(e) => num_traits::pow(p.clone(), e as usize), None => return Some(Err(error("RangeError", "Maximum BigInt size exceeded"))) } }
        _ => return Some(Err(type_error(&format!("no BigInt operator {}", op)))),
    })))
}
fn cmp_num(p: &Big, other: &V) -> Option<std::cmp::Ordering> {
    let y = match other { V::Str(t) => return parse_bigint(t).map(|q| p.cmp(&q)), _ => to_num(other).ok()? };
    if y.is_nan() { return None; }
    if y == f64::INFINITY { return Some(std::cmp::Ordering::Less); }
    if y == f64::NEG_INFINITY { return Some(std::cmp::Ordering::Greater); }
    let f = y.floor(); let fb = Big::from_f64(f)?;
    Some(match p.cmp(&fb) { std::cmp::Ordering::Equal => if y > f { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }, o => o })
}
pub fn bigint_neg(a: &V) -> Option<R> { big(a).map(|p| Ok(bigint(-p.clone()))) }

/// Math.round: the nearest integer, halves up, -0 kept for -0.5 <= x < 0
fn math_round(x: f64) -> f64 {
    if !x.is_finite() || x == 0.0 { return x; }
    let f = x.floor(); let r = if x - f >= 0.5 { f + 1.0 } else { f };
    if r == 0.0 && x < 0.0 { -0.0 } else { r }
}
fn math_extreme(args: &[V], max: bool) -> R {
    let mut out = if max { f64::NEG_INFINITY } else { f64::INFINITY };
    let mut nan = false;
    for a in args { let x = to_num(a)?; if x.is_nan() { nan = true; continue; }
        if max { if x > out || (x == 0.0 && out == 0.0 && !x.is_sign_negative()) { out = x; } } else if x < out || (x == 0.0 && out == 0.0 && x.is_sign_negative()) { out = x; } }
    Ok(n(if nan { f64::NAN } else { out }))
}
/// Array.from(items, mapFn?): an iterable's values (a list, a text's code points, a collection) or an array-like's
/// the items of a value with a [Symbol.iterator] method: called with the value as this, then next() until done
pub fn iterate_protocol(v: &V) -> Result<Vec<V>, V> {
    let it = crate::rt::method_call(v, &s(crate::rt::SYM_ITERATOR), &[], false, false, "[Symbol.iterator]")?;
    let mut out = vec![];
    for _ in 0..100_000_000u64 {
        let r = crate::rt::method_call(&it, &s("next"), &[], false, false, "next")?;
        if truthy(&property(&r, &s("done"))?) { break; }
        out.push(property(&r, &s("value"))?);
    }
    Ok(out)
}
fn array_from(args: &[V]) -> R {
    let src = arg(args, 0);
    let items: Vec<V> = match &src {
        V::Undef | V::Null => return Err(type_error(&format!("{} is not iterable (cannot read property Symbol(Symbol.iterator))", if matches!(src, V::Null) { "object null" } else { "undefined" }))),
        V::Arr(xs) => xs.borrow().clone(),
        V::Str(t) => t.chars().map(|c| s(&c.to_string())).collect(),
        // an object or host object with no Symbol.iterator is array-like (its length, its indexes)
        V::Host(_) if !(js_ref_of(&src).is_some() && matches!(property(&src, &s(crate::rt::SYM_ITERATOR))?, V::Undef)) => iterate(&src)?.unwrap_or_default(),
        V::Obj(_) if !matches!(crate::rt::find_member(&src, crate::rt::SYM_ITERATOR)?, None | Some(V::Undef)) => iterate_protocol(&src)?,
        V::Obj(_) | V::Host(_) => { let len = to_num(&property(&src, &s("length"))?)?; let len = if len.is_nan() || len <= 0.0 { 0 } else { len.trunc().min(4294967295.0) as usize }; let mut out = Vec::with_capacity(len); for i in 0..len { out.push(property(&src, &n(i as f64))?); } out }
        _ => vec![],
    };
    let f = arg(args, 1);
    if matches!(f, V::Undef) { return Ok(arr(items)); }
    if !matches!(f, V::Func(_)) { return Err(type_error(&format!("{} is not a function", to_str(&f)?))); }
    let mut out = Vec::with_capacity(items.len());
    for (i, x) in items.into_iter().enumerate() { out.push(call(&f, &[x, n(i as f64)])?); }
    Ok(arr(out))
}
/// the json-schema thread's ports, reached from port() for the names it doesn't know
pub fn port_more(id: &str, args: &[V]) -> Option<R> {
    let a = |i| arg(args, i);
    Some(match id {
        // new F(...args) on a value (the reader's js.construct): a record type makes a record; a class of the model
        // comes through class.new, so anything else here isn't a constructor Rust can run
        // a class of the model used as a value (new this.constructor(...)), or a plain function used as a constructor
        "construct" if matches!(a(0), V::Obj(ref o) if o.borrow().class_of.is_some()) => { let c = if let V::Obj(o) = a(0) { o.borrow().class_of.clone().unwrap() } else { unreachable!() }; crate::rt::class_new(c, &args[1..]) }
        "construct" if matches!(a(0), V::Func(ref f) if matches!(&**f, Func::Proc { .. })) => construct_function(&a(0), &args[1..]),
        "instanceof" => instance_of(&a(0), &a(1)),
        "Object.create" => crate::rt::object_create(&a(0), &a(1)),
        "Object.getPrototypeOf" => match a(0) { V::Undef | V::Null => Err(type_error("Cannot convert undefined or null to object")), x => Ok(crate::rt::proto_of_value(&x)) },
        "Object.setPrototypeOf" => crate::rt::set_proto(&a(0), &a(1)),
        "Object.defineProperty" => crate::rt::define_property(&a(0), &a(1), &a(2)),
        "Object.getOwnPropertyNames" => match a(0) { V::Obj(o) => Ok(arr(o.borrow().keys.iter().filter(|k| !k.starts_with(SYM_KEY)).map(|k| s(k)).chain(o.borrow().getters.iter().map(|(k, _, _)| s(k))).collect())), V::Arr(xs) => Ok(arr((0..xs.borrow().len()).map(|i| s(&i.to_string())).chain(std::iter::once(s("length"))).collect())), V::Str(t) => Ok(arr((0..len16(&t)).map(|i| s(&i.to_string())).chain(std::iter::once(s("length"))).collect())), _ => Ok(arr(vec![])) },
        "Object.getOwnPropertySymbols" => match a(0) { V::Obj(o) => Ok(arr(o.borrow().keys.iter().filter_map(|k| symbol_of_key(k)).collect())), _ => Ok(arr(vec![])) },
        "Object.is" => Ok(V::Bool(crate::rt::same_value(&a(0), &a(1)))),
        "Symbol.for" => { let k = match to_str(&a(0)) { Ok(t) => t, Err(e) => return Some(Err(e)) }; Ok(registered_symbol(&k)) }
        // the language's own constructors read as values (new Intl.DateTimeFormat(...), new (x || Date)(t)): the
        // Date global makes a Date; a runtime constructor answers its new object when called
        "construct" if crate::rt::same_value(&a(0), &global_value("Date")) => crate::adapters::intl::construct(&args[1..]),
        "construct" if matches!(a(0), V::Func(ref f) if matches!(&**f, Func::Native(_))) && crate::adapters::immutable::record_type_of(&a(0)).is_none() => crate::rt::call(&a(0), &args[1..]),
        "construct" => match crate::adapters::immutable::record_type_of(&a(0)) {
            Some(rt) => crate::adapters::immutable::new_record(&rt, &a(1)),
            None => Err(type_error(&format!("{} is not a constructor", match a(0) { V::Func(_) => "value".to_string(), x => to_str(&x).unwrap_or_else(|_| "value".into()) }))),
        },
        "BigInt" => to_bigint(&a(0)),
        // const { a, b, ...rest } = src: a new object with src's own keys except the ones taken, in src's order
        "objectRest" => {
            let taken: Vec<String> = match a(1) { V::Arr(xs) => xs.borrow().iter().filter_map(|k| to_str(k).ok()).collect(), _ => vec![] };
            let src = a(0);
            let entries: Vec<(String, V)> = match &src {
                V::Undef | V::Null => return Some(Err(type_error(&format!("Cannot destructure '{}' as it is {}.", to_str(&src).unwrap_or_default(), if matches!(src, V::Null) { "null" } else { "undefined" })))),
                h @ V::Host(_) if js_ref_of(h).is_some() => match ref_entries(h).unwrap() { Ok(es) => es, Err(e) => return Some(Err(e)) },
                V::Obj(o) => { let keys: Vec<String> = o.borrow().keys.iter().map(|k| k.to_string()).collect(); let mut es = vec![]; for k in keys { match property(&src, &s(&k)) { Ok(v) => es.push((k, v)), Err(e) => return Some(Err(e)) } } es }
                V::Arr(xs) => xs.borrow().iter().enumerate().map(|(i, v)| (i.to_string(), v.clone())).collect(),
                // a string's indexes, as Object.keys gives them
                V::Str(t) => u16s(t).into_iter().enumerate().map(|(i, u)| (i.to_string(), s(&String::from_utf16_lossy(&[u])))).collect(),
                _ => vec![],
            };
            let mut o = Obj::default();
            for (k, v) in entries { if !taken.contains(&k) { o.set(&k, v); } }
            Ok(V::Obj(Rc::new(crate::rt::Marked::new(o))))
        }
        // the host's own Math.random, so a host that seeds or stubs it (a recorded replay) is honoured
        "Math.random" => crate::bridge::host_global("Math.random", &[]),
        "Math.round" => to_num(&a(0)).map(|x| n(math_round(x))),
        "Math.floor" => to_num(&a(0)).map(|x| n(x.floor())),
        "Math.ceil" => to_num(&a(0)).map(|x| n(x.ceil())),
        "Math.trunc" => to_num(&a(0)).map(|x| n(x.trunc())),
        "Math.abs" => to_num(&a(0)).map(|x| n(x.abs())),
        "Math.pow" => (|| Ok(n(crate::rt::js_pow(to_num(&a(0))?, to_num(&a(1))?))))(),
        "Math.sqrt" => to_num(&a(0)).map(|x| n(x.sqrt())),
        "Math.cbrt" => to_num(&a(0)).map(|x| n(x.cbrt())),
        // sign keeps -0 and NaN
        "Math.sign" => to_num(&a(0)).map(|x| n(if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { x })),
        "Math.log" => to_num(&a(0)).map(|x| n(x.ln())),
        "Math.log2" => to_num(&a(0)).map(|x| n(x.log2())),
        "Math.log10" => to_num(&a(0)).map(|x| n(x.log10())),
        "Math.exp" => to_num(&a(0)).map(|x| n(x.exp())),
        "Math.sin" => to_num(&a(0)).map(|x| n(x.sin())),
        "Math.cos" => to_num(&a(0)).map(|x| n(x.cos())),
        "Math.tan" => to_num(&a(0)).map(|x| n(x.tan())),
        "Math.atan" => to_num(&a(0)).map(|x| n(x.atan())),
        "Math.atan2" => (|| Ok(n(to_num(&a(0))?.atan2(to_num(&a(1))?))))(),
        "Math.hypot" => (|| { let mut xs = vec![]; for x in args { xs.push(to_num(x)?); } Ok(n(if xs.iter().any(|x| x.is_infinite()) { f64::INFINITY } else { xs.iter().fold(0.0, |acc, x| acc.hypot(*x)) })) })(),
        "Math.max" => math_extreme(args, true),
        "Math.min" => math_extreme(args, false),
        "Array.from" => array_from(args),
        "Symbol" => { let d = match a(0) { V::Undef => None, x => match to_str(&x) { Ok(t) => Some(t), Err(e) => return Some(Err(e)) } }; Ok(V::Host(Rc::new(SymbolV(d)))) }
        _ => return None,
    })
}

// ---- iteration, Map, Set, URL, RegExp, JSON, console (UI Schema core's globals) -----------------------------------
use std::cell::{Cell, RefCell};

/// an iterator over items already worked out (for...of over a list, a Map's entries ...): next() answers {done, value}
pub struct IterV { pub items: Vec<V>, pub pos: Cell<usize>, pub step: RefCell<Option<V>> }
impl Host for IterV { fn kind(&self) -> &'static str { "Iterator" } fn as_any(&self) -> &dyn std::any::Any { self } }
pub fn iterator_over(items: Vec<V>) -> V { V::Host(Rc::new(IterV { items, pos: Cell::new(0), step: RefCell::new(None) })) }
/// the next step of a loop's own iterator (for...of): the loop only reads done and value from each answer before the
/// next, and nothing else sees the iterator, so one answer object is reused (written in place) for every step
fn loop_next(it: &IterV) -> V {
    let i = it.pos.get();
    let (done, value) = if i < it.items.len() { it.pos.set(i + 1); (false, it.items[i].clone()) } else { (true, V::Undef) };
    let mut step = it.step.borrow_mut();
    if let Some(V::Obj(o)) = &*step { { let mut ob = o.borrow_mut(); ob.vals[0] = V::Bool(done); ob.vals[1] = value; drop(ob); return V::Obj(o.clone()); } }
    let mut o = Obj::default(); o.set("done", V::Bool(done)); o.set("value", value);
    let v = V::Obj(Rc::new(crate::rt::Marked::new(o)));
    *step = Some(v.clone());
    v
}
fn iter_next(it: &IterV) -> V {
    let i = it.pos.get();
    let mut o = Obj::default();
    if i < it.items.len() { it.pos.set(i + 1); o.set("done", V::Bool(false)); o.set("value", it.items[i].clone()); } else { o.set("done", V::Bool(true)); o.set("value", V::Undef); }
    V::Obj(Rc::new(crate::rt::Marked::new(o)))
}
/// JavaScript's Map: entries in insertion order, keys compared by SameValueZero
pub struct MapV { pub entries: crate::rt::Marked<Vec<(V, V)>>, pub idx: KeyIndex }
impl Host for MapV { fn kind(&self) -> &'static str { "JsMap" } fn as_any(&self) -> &dyn std::any::Any { self }
    fn trace(&self, f: &mut dyn FnMut(&V)) { if let Ok(es) = self.entries.try_borrow() { for (k, v) in es.iter() { f(k); f(v); } } }
    fn clear(&self) { if let Ok(mut es) = self.entries.try_borrow_mut() { let _gone = std::mem::take(&mut *es); } self.idx.clear(); } }
/// JavaScript's WeakMap: keys are objects, found by identity (the key is held, which only delays its collection)
pub struct WeakMapV { pub entries: RefCell<std::collections::HashMap<usize, (V, V), crate::rt::KeyHash>> }
impl Host for WeakMapV { fn kind(&self) -> &'static str { "JsWeakMap" } fn as_any(&self) -> &dyn std::any::Any { self }
    fn trace(&self, f: &mut dyn FnMut(&V)) { if let Ok(es) = self.entries.try_borrow() { for (k, v) in es.values() { f(k); f(v); } } }
    fn clear(&self) { if let Ok(mut es) = self.entries.try_borrow_mut() { let _gone = std::mem::take(&mut *es); } } }
/// JavaScript's WeakSet: objects by identity (held while the set holds them, as the WeakMap here does)
pub struct WeakSetV { pub entries: RefCell<std::collections::HashMap<usize, V>> }
impl Host for WeakSetV { fn kind(&self) -> &'static str { "JsWeakSet" } fn as_any(&self) -> &dyn std::any::Any { self } }
fn object_addr(v: &V) -> Option<usize> { match v { V::Arr(x) => Some(Rc::as_ptr(x) as *const u8 as usize), V::Obj(x) => Some(Rc::as_ptr(x) as *const u8 as usize), V::Host(x) => Some(Rc::as_ptr(x) as *const u8 as usize), V::Func(x) => Some(Rc::as_ptr(x) as *const u8 as usize), _ => None } }
/// JavaScript's Set: values in insertion order, compared by SameValueZero
pub struct SetV { pub items: crate::rt::Marked<Vec<V>>, pub idx: KeyIndex }
/// the JavaScript Map or Set a value is, if it is one
pub fn as_map(v: &V) -> Option<&MapV> { if let V::Host(h) = v { h.as_any().downcast_ref::<MapV>() } else { None } }
/// m.get(k) / m.has(k) on a JavaScript Map, straight
pub fn map_get(m: &MapV, k: &V) -> V { let es = m.entries.borrow(); m.idx.find(es.len(), |i| &es[i].0, k).map(|i| es[i].1.clone()).unwrap_or(V::Undef) }
pub fn map_has(m: &MapV, k: &V) -> V { let es = m.entries.borrow(); V::Bool(m.idx.find(es.len(), |i| &es[i].0, k).is_some()) }
/// m.set(k, v) on a JavaScript Map (a key -0 is kept as 0, as the Map's own set does)
pub fn map_set(m: &MapV, k: &V, x: &V) {
    let k = match k { V::Num(x) if *x == 0.0 => n(0.0), k => k.clone() };
    let at = { let es = m.entries.borrow(); m.idx.find(es.len(), |i| &es[i].0, &k) };
    match at { Some(i) => m.entries.borrow_mut()[i].1 = x.clone(), None => m.entries.borrow_mut().push((k, x.clone())) }
}
pub fn as_set(v: &V) -> Option<&SetV> { if let V::Host(h) = v { h.as_any().downcast_ref::<SetV>() } else { None } }
/// Where each key of a Map or Set is, by a SameValueZero hash, so a lookup is one probe, not a scan. It covers the first
/// `len` entries and adds the ones pushed since; anything that reorders or replaces entries calls clear().
#[derive(Default)]
pub struct KeyIndex { at: RefCell<std::collections::HashMap<u64, usize, crate::rt::KeyHash>>, len: std::cell::Cell<usize> }
impl KeyIndex {
    pub fn clear(&self) { self.at.borrow_mut().clear(); self.len.set(0); }
    pub fn find<'a>(&self, n: usize, key: impl Fn(usize) -> &'a V, k: &V) -> Option<usize> {
        if n <= 8 { return (0..n).position(|i| same_value_zero(key(i), k)); }
        let mut at = self.at.borrow_mut();
        if self.len.get() > n { at.clear(); self.len.set(0); }
        for i in self.len.get()..n { at.entry(svz_hash(key(i))).or_insert(i); }
        self.len.set(n);
        match at.get(&svz_hash(k)) {
            None => None,
            Some(&i) if i < n && same_value_zero(key(i), k) => Some(i),
            // two keys with one hash (rare): look through them all
            Some(_) => (0..n).position(|i| same_value_zero(key(i), k)),
        }
    }
}
/// a hash that agrees with SameValueZero: texts and numbers by value (-0 as 0, every NaN alike), the rest by identity
fn svz_hash(v: &V) -> u64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = crate::rt::KeyHash.build_hasher();
    match v {
        V::Undef => h.write_u8(0), V::Null => h.write_u8(1), V::Bool(b) => h.write_u8(2 + *b as u8),
        V::Num(x) => { h.write_u8(4); h.write_u64(if x.is_nan() { 0x7ff8_0000_0000_0000 } else if *x == 0.0 { 0 } else { x.to_bits() }) }
        V::Str(x) => { h.write_u8(5); h.write(x.as_bytes()) }
        V::Arr(x) => h.write_usize(Rc::as_ptr(x) as *const u8 as usize), V::Obj(x) => h.write_usize(Rc::as_ptr(x) as *const u8 as usize),
        V::Func(x) => if let Func::Host(p) = &**x { h.write_u8(6); h.write_u32(*p) } else { h.write_usize(Rc::as_ptr(x) as *const u8 as usize) },
        // bigints are equal by value: all in one bucket, told apart by same_value_zero
        V::Host(_) if is_bigint(v) => h.write_u8(7),
        V::Host(x) => h.write_usize(Rc::as_ptr(x) as *const u8 as usize),
    }
    h.finish()
}
impl Host for SetV { fn kind(&self) -> &'static str { "JsSet" } fn as_any(&self) -> &dyn std::any::Any { self }
    fn trace(&self, f: &mut dyn FnMut(&V)) { if let Ok(es) = self.items.try_borrow() { for v in es.iter() { f(v); } } }
    fn clear(&self) { if let Ok(mut es) = self.items.try_borrow_mut() { let _gone = std::mem::take(&mut *es); } self.idx.clear(); } }
/// a parsed URL (the WHATWG URL standard's parts UI Schema reads)
pub struct UrlV { pub protocol: String, pub host: String, pub hostname: String, pub port: String, pub pathname: String, pub search: String, pub hash: String, pub special: bool, pub opaque: bool }
impl Host for UrlV { fn kind(&self) -> &'static str { "URL" } fn as_any(&self) -> &dyn std::any::Any { self } }
/// encodeURI / encodeURIComponent: each code point outside the kept set as its UTF-8 bytes, %XX each; a lone surrogate
/// throws URIError
pub fn uri_encode(t: &V, keep: &str) -> R {
    let us: Vec<u16> = to_str(t)?.encode_utf16().collect();
    let mut out = String::new(); let mut i = 0;
    while i < us.len() {
        let u = us[i];
        let c = if (0xD800..0xDC00).contains(&u) { if i + 1 < us.len() && (0xDC00..0xE000).contains(&us[i + 1]) { i += 1; 0x10000 + (((u as u32) - 0xD800) << 10) + ((us[i] as u32) - 0xDC00) } else { return Err(error("URIError", "URI malformed")); } } else if (0xDC00..0xE000).contains(&u) { return Err(error("URIError", "URI malformed")); } else { u as u32 };
        let ch = char::from_u32(c).unwrap();
        if ch.is_ascii_alphanumeric() || "-_.!~*'()".contains(ch) || keep.contains(ch) { out.push(ch); } else { let mut b = [0u8; 4]; for x in ch.encode_utf8(&mut b).bytes() { out.push_str(&format!("%{:02X}", x)); } }
        i += 1;
    }
    Ok(s(&out))
}
/// decodeURI / decodeURIComponent: %XX runs read as UTF-8; an escape that decodes to a reserved character stays as written
/// (decodeURI's set); malformed escapes or UTF-8 throw URIError
pub fn uri_decode(t: &V, reserved: &str) -> R {
    let t = to_str(t)?; let b = t.as_bytes(); let mut out: Vec<u8> = Vec::with_capacity(b.len()); let mut i = 0;
    let hex = |i: usize| -> Option<u8> { if i + 2 < b.len() && b[i] == b'%' { u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).ok()?, 16).ok() } else { None } };
    let bad = || error("URIError", "URI malformed");
    while i < b.len() {
        if b[i] != b'%' { out.push(b[i]); i += 1; continue; }
        let x = hex(i).ok_or_else(bad)?;
        if x < 0x80 { if reserved.contains(x as char) { out.extend_from_slice(&b[i..i + 3]); } else { out.push(x); } i += 3; continue; }
        let n = if x & 0xE0 == 0xC0 { 2 } else if x & 0xF0 == 0xE0 { 3 } else if x & 0xF8 == 0xF0 { 4 } else { return Err(bad()); };
        let mut bytes = vec![x]; let mut j = i + 3;
        for _ in 1..n { let y = hex(j).ok_or_else(bad)?; if y & 0xC0 != 0x80 { return Err(bad()); } bytes.push(y); j += 3; }
        let st = std::str::from_utf8(&bytes).map_err(|_| bad())?; out.extend_from_slice(st.as_bytes()); i = j;
    }
    String::from_utf8(out).map(|x| s(&x)).map_err(|_| bad())
}
/// a regular expression (ECMAScript semantics through regress), with lastIndex for the g and y flags
pub struct WeakV { pub map: bool, pub entries: RefCell<Vec<(V, V)>> }
impl Host for WeakV { fn kind(&self) -> &'static str { if self.map { "JsWeakMap" } else { "JsWeakSet" } } fn as_any(&self) -> &dyn std::any::Any { self } }
fn weak_key(k: &V) -> Result<(), V> { if matches!(k, V::Obj(_) | V::Arr(_) | V::Func(_) | V::Host(_)) && !is_bigint(k) && !is_symbol(k) { Ok(()) } else { Err(type_error(&format!("Invalid value used {}", "as weak map key"))) } }
pub struct RegExpV { pub source: String, pub flags: String, pub last: Cell<usize> }
impl Host for RegExpV { fn kind(&self) -> &'static str { "RegExp" } fn as_any(&self) -> &dyn std::any::Any { self } }

pub fn host_of<T: 'static>(v: &V) -> Option<&T> { if let V::Host(h) = v { h.as_any().downcast_ref::<T>() } else { None } }

/// the value's items in order, as for...of sees them; None when it isn't iterable
pub fn iterate(v: &V) -> Result<Option<Vec<V>>, V> {
    Ok(match v {
        V::Arr(xs) => Some(xs.borrow().clone()),
        V::Str(t) => Some(t.chars().map(|c| s(&c.to_string())).collect()),
        V::Host(_) => {
            if let Some(xs) = crate::adapters::immutable::items(v) { return Ok(Some(xs)); }
            if let Some(m) = host_of::<MapV>(v) { return Ok(Some(m.entries.borrow().iter().map(|(k, x)| arr(vec![k.clone(), x.clone()])).collect())); }
            if let Some(m) = host_of::<SetV>(v) { return Ok(Some(m.items.borrow().clone())); }
            if let Some(it) = host_of::<IterV>(v) { let i = it.pos.get(); it.pos.set(it.items.len()); return Ok(Some(it.items[i..].to_vec())); }
            if let Some(r) = js_ref_of(v) { return match ref_op("__ref.items", r, &[])? { V::Arr(xs) => Ok(Some(xs.borrow().clone())), _ => Ok(None) }; }
            None
        }
        _ => None,
    })
}
fn not_iterable(v: &V, text: &V) -> V { let t = match text { V::Str(t) => t.to_string(), _ => to_str(v).unwrap_or_else(|_| "object".into()) }; type_error(&format!("{} is not iterable", t)) }

fn url_default_port(scheme: &str) -> Option<&'static str> { match scheme { "http:" | "ws:" => Some("80"), "https:" | "wss:" => Some("443"), "ftp:" => Some("21"), _ => None } }
fn remove_dots(path: &str) -> String {
    let mut out: Vec<&str> = vec![];
    let segs: Vec<&str> = path.split('/').skip(1).collect();
    for (i, seg) in segs.iter().enumerate() {
        let last = i + 1 == segs.len();
        match *seg { "." | "%2e" | "%2E" => { if last { out.push(""); } } ".." | ".%2e" | "%2e." | "%2e%2e" => { out.pop(); if last { out.push(""); } } x => out.push(x) }
    }
    format!("/{}", out.join("/"))
}
/// new URL(input, base?): the parts of an absolute URL, or of input resolved against base; TypeError "Invalid URL" else
pub fn parse_url(input: &str, base: Option<&UrlV>) -> Result<UrlV, V> {
    let input = input.trim_matches(|c: char| c <= ' ').replace(['\t', '\n', '\r'], "").replace('\\', "/");
    let bad = || type_error("Invalid URL");
    let scheme_end = input.find(':').filter(|&i| i > 0 && input[..i].chars().next().unwrap().is_ascii_alphabetic() && input[..i].chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c)));
    let (mut rest, frag) = match input.find('#') { Some(i) => (input[..i].to_string(), input[i..].to_string()), None => (input.clone(), String::new()) };
    let hash = if frag.len() > 1 { frag } else { String::new() };
    let mut search = String::new();
    if let Some(i) = rest.find('?') { let q = rest[i..].to_string(); rest.truncate(i); search = if q.len() > 1 { q } else { String::new() }; }
    let (protocol, after) = match scheme_end {
        Some(i) => (input[..=i].to_ascii_lowercase(), rest[i + 1..].to_string()),
        None => {
            let b = base.ok_or_else(bad)?;
            if b.opaque { return Err(bad()); }
            let mut u = UrlV { protocol: b.protocol.clone(), host: b.host.clone(), hostname: b.hostname.clone(), port: b.port.clone(), pathname: b.pathname.clone(), search: b.search.clone(), hash, special: b.special, opaque: false };
            if rest.starts_with("//") { let x = parse_url(&format!("{}{}{}{}", b.protocol, rest, search, u.hash), None)?; return Ok(x); }
            if rest.starts_with('/') { u.pathname = remove_dots(&rest); u.search = search; }
            else if !rest.is_empty() { let dir = &b.pathname[..b.pathname.rfind('/').map(|i| i + 1).unwrap_or(0)]; u.pathname = remove_dots(&format!("{}{}", if dir.is_empty() { "/" } else { dir }, rest)); u.search = search; }
            else if !search.is_empty() { u.search = search; }
            return Ok(u);
        }
    };
    let special = matches!(protocol.as_str(), "http:" | "https:" | "ws:" | "wss:" | "ftp:" | "file:");
    if special || after.starts_with("//") {
        let a = after.trim_start_matches('/');
        let a = if special { a } else { &after[2..] };
        let (auth, path) = match a.find('/') { Some(i) => (&a[..i], a[i..].to_string()), None => (a, String::new()) };
        let hostport = auth.rsplit('@').next().unwrap_or("");
        let (hn, port) = match hostport.rfind(':') { Some(i) if !hostport.ends_with(']') => (&hostport[..i], &hostport[i + 1..]), _ => (hostport, "") };
        if special && protocol != "file:" && hn.is_empty() { return Err(bad()); }
        if !port.is_empty() && !port.chars().all(|c| c.is_ascii_digit()) { return Err(bad()); }
        let port = if Some(port) == url_default_port(&protocol) { String::new() } else { port.trim_start_matches('0').to_string() };
        let hostname = if special { hn.to_ascii_lowercase() } else { hn.to_string() };
        let host = if port.is_empty() { hostname.clone() } else { format!("{}:{}", hostname, port) };
        let pathname = if path.is_empty() { if special { "/".into() } else { String::new() } } else { remove_dots(&path) };
        return Ok(UrlV { protocol, host, hostname, port, pathname, search, hash, special, opaque: false });
    }
    Ok(UrlV { protocol, host: String::new(), hostname: String::new(), port: String::new(), pathname: after, search, hash, special: false, opaque: true })
}
fn url_origin(u: &UrlV) -> String { if u.special && u.protocol != "file:" { format!("{}//{}", u.protocol, u.host) } else { "null".into() } }
fn url_href(u: &UrlV) -> String { if u.opaque { format!("{}{}{}{}", u.protocol, u.pathname, u.search, u.hash) } else { format!("{}//{}{}{}{}", u.protocol, u.host, u.pathname, u.search, u.hash) } }

thread_local! { static REGEX_CACHE: RefCell<std::collections::HashMap<(String, String), Rc<regress::Regex>>> = RefCell::new(std::collections::HashMap::new()); }
/// a pattern compiled once per source and flags (pattern checks run the same few patterns many times)
/// a RegExp value's pattern source (its flags don't change how split cuts), or None for any other value
pub fn regexp_source(v: &V) -> Option<String> { host_of::<RegExpV>(v).map(|r| r.source.clone()) }
fn regex_of(r: &RegExpV) -> Result<Rc<regress::Regex>, V> {
    let key = (r.source.clone(), r.flags.clone());
    if let Some(re) = REGEX_CACHE.with(|c| c.borrow().get(&key).cloned()) { return Ok(re); }
    let re = Rc::new(regress::Regex::with_flags(&r.source, r.flags.replace(['g', 'y', 'd'], "").as_str()).map_err(|e| error("SyntaxError", &format!("Invalid regular expression: /{}/{}: {}", r.source, r.flags, e)))?);
    REGEX_CACHE.with(|c| { let mut c = c.borrow_mut(); if c.len() > 512 { c.clear(); } c.insert(key, re.clone()); });
    Ok(re)
}
/// RegExp.prototype.exec: the match as [whole, ...groups] (index and input are not kept on the array yet), or null
fn regexp_exec(r: &RegExpV, t: &str) -> R {
    let re = regex_of(r)?;
    let global = r.flags.contains('g') || r.flags.contains('y');
    // regress counts in UTF-8 bytes; lastIndex counts UTF-16 units
    let u16_to_byte = |k: usize| -> usize { let mut units = 0; for (b, c) in t.char_indices() { if units >= k { return b; } units += c.len_utf16(); } t.len() };
    let start = if global { r.last.get() } else { 0 };
    if start > len16(t) { r.last.set(0); return Ok(V::Null); }
    let m = re.find_from(t, u16_to_byte(start)).next();
    let m = match m { Some(m) if !r.flags.contains('y') || m.range().start == u16_to_byte(start) => m, _ => { if global { r.last.set(0); } return Ok(V::Null); } };
    if global { r.last.set(len16(&t[..m.range().end])); }
    let mut out = vec![s(&t[m.range()])];
    for g in m.groups().skip(1) { out.push(match g { Some(rg) => s(&t[rg]), None => V::Undef }); }
    Ok(arr(out))
}

/// String.prototype.replace / replaceAll: a RegExp or text pattern; the replacement a function (match, ...groups,
/// offset, text) or text with $$ $& $` $' $n $<name> patterns
pub fn string_replace(t: &str, pat: &V, rep: &V, all: bool) -> R {
    // each match: its byte range and its groups' byte ranges (None for a group that took no part)
    let mut found: Vec<(std::ops::Range<usize>, Vec<Option<std::ops::Range<usize>>>, Vec<(String, Option<std::ops::Range<usize>>)>)> = vec![];
    if let Some(r) = host_of::<RegExpV>(pat) {
        if all && !r.flags.contains('g') { return Err(type_error("replaceAll must be called with a global RegExp")); }
        let re = regex_of(r)?;
        let global = r.flags.contains('g');
        let mut from = 0;
        while from <= t.len() {
            let Some(m) = re.find_from(t, from).next() else { break };
            let groups: Vec<_> = m.groups().skip(1).collect();
            let names = m.named_groups().map(|(n, g)| (n.to_string(), g)).collect();
            let rg = m.range();
            from = if rg.is_empty() { rg.end + t[rg.end..].chars().next().map(|c| c.len_utf8()).unwrap_or(1) } else { rg.end };
            found.push((rg, groups, names));
            if !global { break; }
        }
        if global { r.last.set(0); }
    } else {
        let p = to_str(pat)?;
        if p.is_empty() { found.push((0..0, vec![], vec![])); } else {
            let mut from = 0;
            while let Some(i) = t[from..].find(&p) { let st = from + i; found.push((st..st + p.len(), vec![], vec![])); from = st + p.len(); if !all { break; } }
        }
        if p.is_empty() && all { found = (0..=t.len()).filter(|i| t.is_char_boundary(*i)).map(|i| (i..i, vec![], vec![])).collect(); }
    }
    let rep_fn = matches!(crate::rt::type_of(rep), V::Str(ref x) if &**x == "function");
    let rep_text = if rep_fn { String::new() } else { to_str(rep)? };
    let mut out = String::new(); let mut last = 0;
    for (rg, groups, names) in &found {
        out.push_str(&t[last..rg.start]);
        if rep_fn {
            let mut args = vec![s(&t[rg.clone()])];
            for g in groups { args.push(match g { Some(g) => s(&t[g.clone()]), None => V::Undef }); }
            args.push(n(len16(&t[..rg.start]) as f64)); args.push(s(t));
            if !names.is_empty() { let mut o = crate::rt::Obj::default(); for (k, g) in names { o.set(k, match g { Some(g) => s(&t[g.clone()]), None => V::Undef }); } args.push(V::Obj(std::rc::Rc::new(crate::rt::Marked::new(o)))); }
            out.push_str(&to_str(&crate::rt::call(rep, &args)?)?);
        } else {
            let cs: Vec<char> = rep_text.chars().collect(); let mut i = 0;
            while i < cs.len() {
                if cs[i] == '$' && i + 1 < cs.len() {
                    let c = cs[i + 1];
                    match c {
                        '$' => { out.push('$'); i += 2; continue; }
                        '&' => { out.push_str(&t[rg.clone()]); i += 2; continue; }
                        '`' => { out.push_str(&t[..rg.start]); i += 2; continue; }
                        '\'' => { out.push_str(&t[rg.end..]); i += 2; continue; }
                        '<' if !names.is_empty() => { if let Some(e) = cs[i + 2..].iter().position(|c| *c == '>') { let name: String = cs[i + 2..i + 2 + e].iter().collect(); if let Some((_, Some(g))) = names.iter().find(|(k, _)| *k == name) { out.push_str(&t[g.clone()]); } i += 3 + e; continue; } }
                        d if d.is_ascii_digit() => {
                            let two = if i + 2 < cs.len() && cs[i + 2].is_ascii_digit() { Some((d as usize - 48) * 10 + cs[i + 2] as usize - 48) } else { None };
                            let (k, w) = match two { Some(k) if k >= 1 && k <= groups.len() => (k, 3), _ => (d as usize - 48, 2) };
                            if k >= 1 && k <= groups.len() { if let Some(g) = &groups[k - 1] { out.push_str(&t[g.clone()]); } i += w; continue; }
                        }
                        _ => {}
                    }
                }
                out.push(cs[i]); i += 1;
            }
        }
        last = rg.end;
    }
    out.push_str(&t[last..]);
    Ok(s(&out))
}

/// a member read on one of these host values (url.origin, map.size, re.source ...)
pub fn member_of(v: &V, k: &str) -> Option<R> {
    if let Some(r) = js_ref_of(v) { return Some(ref_op("__ref.get", r, &[s(k)])); }
    // a Map's or Set's methods read as values: one per name (map.entries === map[Symbol.iterator], set.keys === set.values)
    if let Some(m) = host_of::<MapV>(v) { return Some(Ok(match k { "size" => n(m.entries.borrow().len() as f64), "get" | "set" | "has" | "delete" | "clear" | "forEach" | "keys" | "values" | "entries" => crate::rt::builtin_value(format!("Map.prototype.{}", k)), _ => V::Undef })); }
    if let Some(m) = host_of::<SetV>(v) { return Some(Ok(match k { "size" => n(m.items.borrow().len() as f64), "keys" | "values" => crate::rt::builtin_value("Set.prototype.values".into()), "add" | "has" | "delete" | "clear" | "forEach" | "entries" => crate::rt::builtin_value(format!("Set.prototype.{}", k)), _ => V::Undef })); }
    if host_of::<IterV>(v).is_some() && k == "next" { return Some(Ok(crate::rt::builtin_value("Iterator.prototype.next".into()))); }
    if let Some(u) = host_of::<UrlV>(v) {
        return Some(Ok(s(&match k { "origin" => url_origin(u), "href" => url_href(u), "protocol" => u.protocol.clone(), "host" => u.host.clone(), "hostname" => u.hostname.clone(), "port" => u.port.clone(), "pathname" => u.pathname.clone(), "search" => u.search.clone(), "hash" => u.hash.clone(), _ => return Some(Ok(V::Undef)) })));
    }
    if let Some(r) = host_of::<RegExpV>(v) {
        return Some(Ok(match k { "source" => s(&r.source), "flags" => s(&r.flags), "global" => V::Bool(r.flags.contains('g')), "lastIndex" => n(r.last.get() as f64), _ => V::Undef }));
    }
    if host_of::<IterV>(v).is_some() { return Some(Ok(V::Undef)); }
    // a symbol's description (the text it was made with, undefined when none)
    if let Some(y) = host_of::<SymbolV>(v) { return Some(Ok(match (k, &y.0) { ("description", Some(d)) => s(d), _ => V::Undef })); }
    None
}
/// a method called on one of these host values
pub fn method_of(v: &V, name: &str, args: &[V], text: &str) -> Option<R> {
    let a = |i| arg(args, i);
    let bad = || Some(Err(type_error(&format!("{} is not a function", if text.is_empty() { name } else { text }))));
    if let Some(r) = js_ref_of(v) { let mut a = vec![s(name), s(text)]; a.extend(args.iter().cloned()); return Some(ref_op("__ref.callAs", r, &a)); }
    if let Some(m) = host_of::<WeakMapV>(v) {
        let key = object_addr(&a(0));
        return Some(Ok(match (name, key) {
            ("get", Some(k)) => m.entries.borrow().get(&k).map(|e| e.1.clone()).unwrap_or(V::Undef),
            ("has", Some(k)) => V::Bool(m.entries.borrow().contains_key(&k)),
            ("delete", Some(k)) => V::Bool(m.entries.borrow_mut().remove(&k).is_some()),
            ("set", Some(k)) => { m.entries.borrow_mut().insert(k, (a(0), a(1))); v.clone() }
            ("set", None) => return Some(Err(type_error("Invalid value used as weak map key"))),
            ("get" | "has" | "delete", None) => if name == "get" { V::Undef } else { V::Bool(false) },
            _ => return bad(),
        }));
    }
    if let Some(m) = host_of::<WeakSetV>(v) {
        let key = object_addr(&a(0));
        return Some(Ok(match (name, key) {
            ("has", Some(k)) => V::Bool(m.entries.borrow().contains_key(&k)),
            ("delete", Some(k)) => V::Bool(m.entries.borrow_mut().remove(&k).is_some()),
            ("add", Some(k)) => { m.entries.borrow_mut().insert(k, a(0)); v.clone() }
            ("add", None) => return Some(Err(type_error("Invalid value used in weak set"))),
            ("has" | "delete", None) => V::Bool(false),
            _ => return bad(),
        }));
    }
    if let Some(m) = host_of::<MapV>(v) {
        let pos = |k: &V| { let es = m.entries.borrow(); m.idx.find(es.len(), |i| &es[i].0, k) };
        return Some(Ok(match name {
            "get" => pos(&a(0)).map(|i| m.entries.borrow()[i].1.clone()).unwrap_or(V::Undef),
            "has" => V::Bool(pos(&a(0)).is_some()),
            "set" => { let k = match a(0) { V::Num(x) if x == 0.0 => n(0.0), k => k }; match pos(&k) { Some(i) => m.entries.borrow_mut()[i].1 = a(1), None => m.entries.borrow_mut().push((k, a(1))) } v.clone() }
            "delete" => match pos(&a(0)) { Some(i) => { m.entries.borrow_mut().remove(i); m.idx.clear(); V::Bool(true) } None => V::Bool(false) },
            "clear" => { m.entries.borrow_mut().clear(); m.idx.clear(); V::Undef }
            "forEach" => { let es = m.entries.borrow().clone(); for (k, x) in es { if let Err(e) = call(&a(0), &[x, k, v.clone()]) { return Some(Err(e)); } } V::Undef }
            "keys" => iterator_over(m.entries.borrow().iter().map(|(k, _)| k.clone()).collect()),
            "values" => iterator_over(m.entries.borrow().iter().map(|(_, x)| x.clone()).collect()),
            "entries" => iterator_over(m.entries.borrow().iter().map(|(k, x)| arr(vec![k.clone(), x.clone()])).collect()),
            _ => return bad(),
        }));
    }
    if let Some(m) = host_of::<SetV>(v) {
        let pos = |k: &V| { let xs = m.items.borrow(); m.idx.find(xs.len(), |i| &xs[i], k) };
        return Some(Ok(match name {
            "has" => V::Bool(pos(&a(0)).is_some()),
            "add" => { if pos(&a(0)).is_none() { m.items.borrow_mut().push(match a(0) { V::Num(x) if x == 0.0 => n(0.0), k => k }); } v.clone() }
            "delete" => match pos(&a(0)) { Some(i) => { m.items.borrow_mut().remove(i); m.idx.clear(); V::Bool(true) } None => V::Bool(false) },
            "clear" => { m.items.borrow_mut().clear(); m.idx.clear(); V::Undef }
            "forEach" => { let xs = m.items.borrow().clone(); for x in xs { if let Err(e) = call(&a(0), &[x.clone(), x, v.clone()]) { return Some(Err(e)); } } V::Undef }
            "values" | "keys" => iterator_over(m.items.borrow().clone()),
            "entries" => iterator_over(m.items.borrow().iter().map(|x| arr(vec![x.clone(), x.clone()])).collect()),
            _ => return bad(),
        }));
    }
    if let Some(u) = host_of::<UrlV>(v) { return match name { "toString" | "toJSON" => Some(Ok(s(&url_href(u)))), _ => bad() }; }
    if let Some(r) = host_of::<RegExpV>(v) {
        let t = match to_str(&a(0)) { Ok(t) => t, Err(e) => return Some(Err(e)) };
        return match name { "exec" => Some(regexp_exec(r, &t)), "test" => Some(regexp_exec(r, &t).map(|m| V::Bool(!matches!(m, V::Null)))), "toString" => Some(Ok(s(&format!("/{}/{}", r.source, r.flags)))), _ => bad() };
    }
    if let Some(it) = host_of::<IterV>(v) { return match name { "next" => Some(Ok(iter_next(it))), _ => bad() }; }
    if let Some(d) = host_of::<crate::adapters::intl::DateV>(v) { return crate::adapters::intl::method(d, name, args).or_else(bad); }
    None
}
/// JSON.stringify of one of these host values (a Map or Set writes {}, a URL its href)
pub fn host_json(v: &V) -> Option<String> {
    if let Some(u) = host_of::<UrlV>(v) { return Some(crate::bridge::json_string(&url_href(u))); }
    if crate::adapters::js::is_bigint(v) { return None; }
    Some("{}".into())
}
/// the text String(x) gives one of these host values
pub fn text_of(v: &V) -> Option<String> {
    if let Some(r) = js_ref_of(v) { return ref_op("__ref.text", r, &[]).ok().map(|t| to_str(&t).unwrap_or_default()); }
    if let Some(u) = host_of::<UrlV>(v) { return Some(url_href(u)); }
    if let Some(r) = host_of::<RegExpV>(v) { return Some(format!("/{}/{}", r.source, r.flags)); }
    if let Some(d) = host_of::<crate::adapters::intl::DateV>(v) { return Some(crate::adapters::intl::date_text(d.0.get())); }
    if host_of::<MapV>(v).is_some() { return Some("[object Map]".into()); }
    if host_of::<WeakMapV>(v).is_some() { return Some("[object WeakMap]".into()); }
    if host_of::<WeakSetV>(v).is_some() { return Some("[object WeakSet]".into()); }
    if host_of::<SetV>(v).is_some() { return Some("[object Set]".into()); }
    if host_of::<IterV>(v).is_some() { return Some("[object Array Iterator]".into()); }
    None
}

/// the globals added for UI Schema core, reached from port() for names it doesn't know
pub fn port_globals(id: &str, args: &[V]) -> Option<R> {
    if let Some(r) = crate::adapters::standard::port(id, args) { return Some(r); }
    let a = |i| arg(args, i);
    Some(match id {
        "JSON.stringify" => json_stringify(&a(0), &a(2)),
        // const { a, b, ...rest } = o: a new object of o's own enumerable keys and values but the taken ones, in order
        "objectRest" => match a(0) {
            V::Undef | V::Null => Err(type_error(&format!("Cannot destructure '{}' as it is {}.", to_str(&a(0)).unwrap_or_default(), to_str(&a(0)).unwrap_or_default()))),
            o => (|| {
                let taken: Vec<String> = spread(&a(1)).iter().map(to_str).collect::<Result<_, _>>()?;
                let mut out = Obj::default();
                // its own enumerable keys as Object.keys gives them (a string's indexes too)
                let keys = match port("Object.keys", &[o.clone()]) { Some(r) => r?, None => keys_of(&o)? };
                for k in spread(&keys) { let k = to_str(&k)?; if !taken.contains(&k) { let x = member(&o, &s(&k))?; out.set(&k, x); } }
                Ok(V::Obj(Rc::new(crate::rt::Marked::new(out))))
            })(),
        },
        "console.warn" | "console.log" | "console.error" | "console.info" | "console.debug" => crate::bridge::host_global(id, args),
        "items" => match iterate(&a(0)) { Ok(Some(xs)) => Ok(arr(xs)), Ok(None) => Err(not_iterable(&a(0), &a(1))), Err(e) => Err(e) },
        "iterator" => match iterate(&a(0)) { Ok(Some(xs)) => Ok(iterator_over(xs)), Ok(None) => Err(not_iterable(&a(0), &a(1))), Err(e) => Err(e) },
        "next" if host_of::<IterV>(&a(0)).is_some() => Ok(loop_next(host_of::<IterV>(&a(0)).unwrap())),
        "next" => match method_call(&a(0), &s("next"), &[], false, false, "next") { Ok(r @ V::Obj(_)) => Ok(r), Ok(r) => Err(type_error(&format!("Iterator result {} is not an object", to_str(&r).unwrap_or_default()))), Err(e) => Err(e) },
        "iteratorClose" => Ok(V::Undef), // our iterators have no return()
        // a global the host owns (timers, message channels, the event loop): the host's own value, read when the code
        // reads it, so a test's fake timers installed before are the ones used, as with the original
        g if g.starts_with("value.") && HOST_VALUES.contains(&&g[6..]) => crate::bridge::host_global("__global.get", &[s(&g[6..])]),
        g if g.starts_with("value.") => Ok(global_value(&g[6..])),
        // the host's own globals (js-globals.mjs global.<name>, globalTypeof, globalNamed): asked of the host when read
        "globalTypeof" => crate::bridge::host_global("__global.typeof", args),
        // the clock is the host's (a test's fake Date.now included)
        "Date.now" => crate::bridge::host_global("Date.now", args),
        // the language's Date (adapters/intl.rs)
        "new.Date" => crate::adapters::intl::construct(args),
        "Date.UTC" => crate::adapters::intl::utc(args),
        "Date.parse" => to_str(&a(0)).map(|t| n(crate::adapters::intl::parse(&t))),
        // new C(...a) on a value the reader can't see (a host class): made by the host
        "construct" => match a(0) {
            V::Func(ref f) if matches!(&**f, Func::Host(_)) => crate::bridge::host_global("__construct", args),
            _ => return None,
        },
        // d.getTime(), d.setUTCHours(...) ... as a method port, receiver first: the Date's own method
        m if crate::adapters::intl::date_of(&a(0)).is_some() && crate::adapters::intl::is_method(m) => crate::adapters::intl::method(crate::adapters::intl::date_of(&a(0)).unwrap(), m, &args[1..]).unwrap(),
        "globalNamed" => crate::bridge::host_global("__global.named", args),
        // promises are the host's (its event loop runs them): new Promise(executor) and Promise.resolve/reject/all/race there
        "new.Promise" => { let p = match crate::bridge::host_global("__global.get", &[s("Promise")]) { Ok(p) => p, Err(e) => return Some(Err(e)) }; let mut a2 = vec![p]; a2.extend(args.iter().cloned()); crate::bridge::host_global("__construct", &a2) }
        "Promise.resolve" | "Promise.reject" | "Promise.all" | "Promise.allSettled" | "Promise.race" | "Promise.any" => crate::bridge::host_global(id, args),
        // a promise's then/catch/finally (receiver first): on the host's promise there, else as a method of the value
        "then" | "catch" | "finally" => match js_ref_of(&a(0)) {
            Some(r) => { let mut a2 = vec![s(id)]; a2.extend(args.iter().skip(1).cloned()); ref_op("__ref.call", r, &a2) }
            None => method_call(&a(0), &s(id), &args[1.min(args.len())..], false, false, id),
        },
        // v instanceof C against a class the host owns (window.Element ...): asked of the host, where the value lives
        "instanceof" => match a(1) {
            V::Func(ref f) if matches!(&**f, Func::Host(_)) => crate::bridge::host_global("__instanceof", args),
            _ => return None,
        },
        // the language's own globals are the runtime's, with a host or without (new Date, Intl.DateTimeFormat, RegExp(...)
        // answer as the runtime's own values do natively), the platform's the host's
        "global.Intl" => Ok(crate::adapters::intl::intl()),
        g if matches!(&g[g.len().min(7)..], "Date" | "Math" | "Number" | "Object" | "Symbol" | "Array" | "JSON" | "String" | "Boolean" | "BigInt" | "RegExp" | "isNaN" | "parseFloat" | "parseInt") && g.starts_with("global.") => Ok(global_value(&g[7..])),
        g if g.starts_with("global.") => crate::bridge::host_global("__global.get", &[s(&g[7..])]),
        // delete o[k] (js.deleteProperty; js.delete in older models): the key leaves, true (our objects are never frozen)
        "deleteProperty" | "delete" => match a(0) {
            V::Obj(o) => { let k = match key_of(&a(1)) { Ok(k) => k.into_owned(), Err(e) => return Some(Err(e)) }; o.borrow_mut().remove(&k); Ok(V::Bool(true)) }
            V::Arr(xs) => { if let Ok(V::Num(i)) = to_num(&a(1)).map(n) { let i = i as usize; let mut xs = xs.borrow_mut(); if i < xs.len() { xs[i] = V::Undef; } } Ok(V::Bool(true)) }
            V::Undef | V::Null => Err(type_error("Cannot convert undefined or null to object")),
            // m.delete(k) on a Map or Set (a method port, receiver first): the collection's own delete
            V::Host(_) if id == "delete" => method_of(&a(0), "delete", &args[1.min(args.len())..], "delete").unwrap_or(Ok(V::Bool(true))),
            _ => Ok(V::Bool(true)),
        },
        // x instanceof TypeError (or another built-in error class): an error made in Rust by its class (every one is an
        // Error); a value the host keeps is the host's to answer
        i if i.starts_with("instanceof.") && ERROR_CLASSES.contains(&&i[11..]) => match a(0) {
            V::Obj(o) => { let c = o.borrow().class.clone(); Ok(V::Bool(matches!(c, Some(c) if &i[11..] == "Error" || c == i[11..]))) }
            V::Host(_) | V::Func(_) => return None,
            _ => Ok(V::Bool(false)),
        },
        // x instanceof Object / Array / Function on a value made in Rust: Object.prototype on its chain (not an
        // Object.create(null) object), an array, a function or class
        "instanceof.Object" | "instanceof.Array" | "instanceof.Function" if !matches!(a(0), V::Host(_)) => {
            let v = a(0);
            let class = matches!(&v, V::Obj(o) if o.borrow().class_of.is_some());
            Ok(V::Bool(match &id[11..] {
                "Array" => matches!(v, V::Arr(_)),
                "Function" => matches!(v, V::Func(_)) || class,
                _ => matches!(v, V::Arr(_) | V::Func(_)) || class || (matches!(v, V::Obj(_)) && crate::rt::in_chain(&v, &crate::rt::object_proto())),
            }))
        }
        // { get g() {...}, set g(v) {...} } (the reader's js.accessor, one call per half): kept on the object in Rust, the
        // half not given staying as it was
        "accessor" => match a(0) {
            V::Obj(o) => (|| {
                let key = key_of(&a(1))?.into_owned(); let (get, set) = (a(2), a(3));
                let mut ob = o.borrow_mut();
                let (g0, s0) = ob.getters.iter().find(|(k, _, _)| *k == key).map(|(_, g, s)| (g.clone(), s.clone())).unwrap_or((V::Undef, V::Undef));
                let (g, st) = (if matches!(get, V::Undef | V::Null) { g0 } else { get }, if matches!(set, V::Undef | V::Null) { s0 } else { set });
                ob.remove(&key); ob.getters.retain(|(k, _, _)| *k != key); ob.getters.push((key.clone(), g, st));
                if !ob.enum_acc.iter().any(|(_, k)| *k == key) { let at = ob.keys.len(); ob.enum_acc.push((at, key)); }
                drop(ob); Ok(a(0))
            })(),
            _ => return None,
        },
        // String.fromCharCode: each argument's ToUint16 a code unit; String.fromCodePoint: each a whole code point
        "String.fromCharCode" => (|| { let mut us = Vec::with_capacity(args.len()); for x in args { let v = to_num(x)?; us.push(if v.is_finite() { v.trunc().rem_euclid(65536.0) as u16 } else { 0 }); } Ok(s(&from_u16(&us))) })(),
        "String.fromCodePoint" => (|| {
            let mut us = Vec::with_capacity(args.len());
            for x in args {
                let v = to_num(x)?;
                if !(v.fract() == 0.0 && (0.0..=1114111.0).contains(&v)) { return Err(error("RangeError", &format!("Invalid code point {}", to_str(x)?))); }
                let c = v as u32; if c < 0x10000 { us.push(c as u16); } else { let c = c - 0x10000; us.push(0xD800 + (c >> 10) as u16); us.push(0xDC00 + (c & 0x3FF) as u16); }
            }
            Ok(s(&from_u16(&us)))
        })(),
        "Number.isSafeInteger" => Ok(V::Bool(matches!(a(0), V::Num(x) if x.is_finite() && x.fract() == 0.0 && x.abs() <= 9007199254740991.0))),
        "Number.parseFloat" | "parseFloat" => to_str(&a(0)).map(|t| n(parse_float_prefix(&t))),
        "Number.parseInt" | "parseInt" => (|| { let t = to_str(&a(0))?; let r = match a(1) { V::Undef => 0.0, x => to_num(&x)? }; Ok(n(parse_int_prefix(&t, r))) })(),
        "encodeURIComponent" => uri_encode(&a(0), ""),
        "encodeURI" => uri_encode(&a(0), ";/?:@&=+$,#"),
        "decodeURIComponent" => uri_decode(&a(0), ""),
        "decodeURI" => uri_decode(&a(0), ";/?:@&=+$,#"),
        "new.Map" => { let m = crate::rt::tracked_host(Rc::new(MapV { entries: crate::rt::Marked::new(vec![]), idx: KeyIndex::default() })); match iterate(&a(0)) { Ok(Some(es)) => { for e in es { let (k, x) = (member(&e, &n(0.0)), member(&e, &n(1.0))); match (k, x) { (Ok(k), Ok(x)) => { let _ = method_of(&m, "set", &[k, x], ""); } (Err(e), _) | (_, Err(e)) => return Some(Err(e)) } } Ok(m) } Ok(None) if matches!(a(0), V::Undef | V::Null) => Ok(m), Ok(None) => Err(not_iterable(&a(0), &V::Undef)), Err(e) => Err(e) } }
        // new Array(n): n empty places; new Array(a, b ...): those items
        "new.Array" | "Array" => match (args.len(), a(0)) {
            (1, V::Num(x)) => if x >= 0.0 && x.fract() == 0.0 && x <= 4294967295.0 { Ok(arr(vec![V::Undef; x as usize])) } else { Err(error("RangeError", "Invalid array length")) },
            _ => Ok(arr(args.to_vec())),
        },
        // Object(x): an object as itself, a new empty object for null or undefined (a primitive stays as it is here)
        "Object" | "new.Object" => Ok(match a(0) { V::Undef | V::Null => obj(vec![]), x => x }),
        "new.WeakMap" => Ok(crate::rt::tracked_host(Rc::new(WeakMapV { entries: RefCell::new(Default::default()) }))),
        "new.WeakSet" => { let w = V::Host(Rc::new(WeakSetV { entries: RefCell::new(Default::default()) })); match iterate(&a(0)) { Ok(Some(xs)) => { for x in xs { if let Some(Err(e)) = method_of(&w, "add", &[x], "") { return Some(Err(e)); } } Ok(w) } Ok(None) if matches!(a(0), V::Undef | V::Null) => Ok(w), Ok(None) => Err(not_iterable(&a(0), &V::Undef)), Err(e) => Err(e) } }
        "new.Set" => { let m = crate::rt::tracked_host(Rc::new(SetV { items: crate::rt::Marked::new(vec![]), idx: KeyIndex::default() })); match iterate(&a(0)) { Ok(Some(xs)) => { for x in xs { let _ = method_of(&m, "add", &[x], ""); } Ok(m) } Ok(None) if matches!(a(0), V::Undef | V::Null) => Ok(m), Ok(None) => Err(not_iterable(&a(0), &V::Undef)), Err(e) => Err(e) } }
        "new.URL" => {
            let input = match to_str(&a(0)) { Ok(t) => t, Err(e) => return Some(Err(e)) };
            let base = match a(1) { V::Undef => None, b => match host_of::<UrlV>(&b) { Some(u) => Some(UrlV { protocol: u.protocol.clone(), host: u.host.clone(), hostname: u.hostname.clone(), port: u.port.clone(), pathname: u.pathname.clone(), search: u.search.clone(), hash: u.hash.clone(), special: u.special, opaque: u.opaque }), None => match to_str(&b).map(|t| parse_url(&t, None)) { Ok(Ok(u)) => Some(u), Ok(Err(e)) | Err(e) => return Some(Err(e)) } } };
            parse_url(&input, base.as_ref()).map(|u| V::Host(Rc::new(u)))
        }
        // RegExp(x) called without new: a new RegExp the same (a RegExp handed alone, with no flags, is that one)
        "RegExp" if args.len() < 2 && host_of::<RegExpV>(&a(0)).is_some() => Ok(a(0)),
        "new.RegExp" | "RegExp" => {
            let (src, fl) = match host_of::<RegExpV>(&a(0)) { Some(r) => (r.source.clone(), r.flags.clone()), None => (match a(0) { V::Undef => "(?:)".into(), x => match to_str(&x) { Ok(t) => t, Err(e) => return Some(Err(e)) } }, String::new()) };
            let fl = match a(1) { V::Undef => fl, x => match to_str(&x) { Ok(t) => t, Err(e) => return Some(Err(e)) } };
            let r = RegExpV { source: src, flags: fl, last: Cell::new(0) };
            if let Err(e) = regex_of(&r) { return Some(Err(e)); }
            Ok(V::Host(Rc::new(r)))
        }
        _ => return None,
    })
}
/// a JavaScript global used as a value (Number, Math, JSON ...): one function per global, kept for good so it stays the
/// same value; calling it calls the global's port, its constants are properties, and its methods are functions calling
/// "<global>.<method>" (a port no adapter fills still answers its TypeError when called)
/// globals only the host has: Rust can't run a timer or an event loop of its own, so these are always the host's
const HOST_VALUES: &[&str] = &["setTimeout", "clearTimeout", "setInterval", "clearInterval", "setImmediate", "clearImmediate", "queueMicrotask", "requestAnimationFrame", "cancelAnimationFrame", "MessageChannel", "reportError"];
pub fn global_value(g: &str) -> V {
    thread_local! { static GLOBALS: RefCell<Vec<(String, V)>> = RefCell::new(vec![]); }
    if let Some(v) = GLOBALS.with(|c| c.borrow().iter().find(|(k, _)| k == g).map(|(_, v)| v.clone())) { return v; }
    let name = g.to_string();
    let f = native(move |args| match port(&name, args) { Some(r) => r, None => Err(type_error(&format!("{} is not a function", name))) });
    let consts: &[(&str, f64)] = match g {
        "Number" => &[("MAX_SAFE_INTEGER", 9007199254740991.0), ("MIN_SAFE_INTEGER", -9007199254740991.0), ("EPSILON", f64::EPSILON), ("MAX_VALUE", f64::MAX), ("MIN_VALUE", 5e-324), ("POSITIVE_INFINITY", f64::INFINITY), ("NEGATIVE_INFINITY", f64::NEG_INFINITY), ("NaN", f64::NAN)],
        "Math" => &[("PI", std::f64::consts::PI), ("E", std::f64::consts::E), ("LN2", std::f64::consts::LN_2), ("LN10", std::f64::consts::LN_10), ("LOG2E", std::f64::consts::LOG2_E), ("LOG10E", std::f64::consts::LOG10_E), ("SQRT2", std::f64::consts::SQRT_2), ("SQRT1_2", std::f64::consts::FRAC_1_SQRT_2)],
        _ => &[],
    };
    for (k, x) in consts { let _ = put(&f, &s(k), n(*x)); }
    // its name, as the host's own global has it (({}).constructor.name is "Object")
    let _ = put(&f, &s("name"), s(g));
    let methods: &[&str] = match g {
        // every function the standard (through ES2023) puts on these globals (rust-js-standard.test.mjs checks the list
        // against the JavaScript engine's own)
        "Number" => &["isNaN", "isFinite", "isInteger", "isSafeInteger", "parseFloat", "parseInt"],
        "Math" => &["abs", "acos", "acosh", "asin", "asinh", "atan", "atan2", "atanh", "cbrt", "ceil", "clz32", "cos", "cosh", "exp", "expm1", "floor", "fround", "hypot", "imul", "log", "log10", "log1p", "log2", "max", "min", "pow", "random", "round", "sign", "sin", "sinh", "sqrt", "tan", "tanh", "trunc"],
        "Object" => &["assign", "create", "defineProperties", "defineProperty", "entries", "freeze", "fromEntries", "getOwnPropertyDescriptor", "getOwnPropertyDescriptors", "getOwnPropertyNames", "getOwnPropertySymbols", "getPrototypeOf", "hasOwn", "is", "isExtensible", "isFrozen", "isSealed", "keys", "preventExtensions", "seal", "setPrototypeOf", "values"],
        "Symbol" => &["for"],
        "Array" => &["isArray", "from", "of"],
        "String" => &["fromCharCode", "fromCodePoint", "raw"],
        "JSON" => &["stringify", "parse"],
        "Date" => &["now", "parse", "UTC"],
        "Promise" => &["all", "allSettled", "any", "race", "reject", "resolve"],
        _ => &[],
    };
    match g {
        "Object" => { let _ = put(&f, &s("prototype"), crate::rt::object_proto()); }
        "Array" => { let _ = put(&f, &s("prototype"), crate::rt::array_proto()); }
        "Symbol" => { for w in ["iterator", "asyncIterator", "hasInstance", "toPrimitive", "toStringTag"] { let _ = put(&f, &s(w), well_known_symbol(w)); } }
        _ => {}
    }
    for m in methods { let id = format!("{}.{}", g, m); let _ = put(&f, &s(m), native(move |args| match port(&id, args) { Some(r) => r, None => Err(type_error(&format!("{} is not a function", id))) })); }
    GLOBALS.with(|c| c.borrow_mut().push((g.to_string(), f.clone())));
    f
}
/// parseInt(text, radix): white space, a sign, the radix (0 or none = 10, or 16 after 0x), then the longest run of that
/// radix's digits; none, or a radix outside 2..36, = NaN (ECMA-262 parseInt)
fn parse_int_prefix(t: &str, radix: f64) -> f64 {
    let t = t.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let (neg, t) = match t.as_bytes().first() { Some(b'-') => (true, &t[1..]), Some(b'+') => (false, &t[1..]), _ => (false, t) };
    let r = if radix.is_finite() { (radix.trunc() as i64 as i32) as i64 } else { 0 };
    let (mut r, mut strip) = (r, true);
    if r != 0 { if !(2..=36).contains(&r) { return f64::NAN; } if r != 16 { strip = false; } } else { r = 10; }
    let t = if strip && (t.starts_with("0x") || t.starts_with("0X")) { r = 16; &t[2..] } else { t };
    let ds: Vec<u32> = t.chars().map_while(|c| c.to_digit(r as u32)).collect();
    if ds.is_empty() { return f64::NAN; }
    let v = if r == 10 { t[..ds.len()].parse::<f64>().unwrap_or(f64::NAN) } else { ds.iter().fold(0.0, |acc, d| acc * r as f64 + *d as f64) };
    if neg { -v } else { v }
}
/// parseFloat: the longest leading decimal number after white space (Infinity included), else NaN
fn parse_float_prefix(t: &str) -> f64 {
    let t = t.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    for w in ["Infinity", "+Infinity", "-Infinity"] { if t.starts_with(w) { return if w.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY }; } }
    let b = t.as_bytes(); let mut i = 0; let mut best = None;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') { i += 1; }
    let (mut digits, mut dot) = (false, false);
    while i < b.len() { let c = b[i]; if c.is_ascii_digit() { digits = true; i += 1; best = Some(i); } else if c == b'.' && !dot { dot = true; i += 1; if digits { best = Some(i); } } else { break; } }
    if digits && i < b.len() && (b[i] == b'e' || b[i] == b'E') { let mut j = i + 1; if j < b.len() && (b[j] == b'+' || b[j] == b'-') { j += 1; } let st = j; while j < b.len() && b[j].is_ascii_digit() { j += 1; } if j > st { best = Some(j); } }
    match best { Some(e) => t[..e].trim_end_matches('.').parse::<f64>().or_else(|_| t[..e].parse::<f64>()).unwrap_or(f64::NAN), None => f64::NAN }
}
/// String.prototype.match(pattern): a RegExp's exec (every match when global), anything else made a RegExp first
pub fn is_regexp(v: &V) -> bool { host_of::<RegExpV>(v).is_some() }
pub fn string_match(t: &str, p: &V) -> R {
    let made;
    let r = match host_of::<RegExpV>(p) { Some(r) => r, None => { made = RegExpV { source: match p { V::Undef => "(?:)".into(), x => to_str(x)? }, flags: String::new(), last: Cell::new(0) }; regex_of(&made)?; &made } };
    if !r.flags.contains('g') { return regexp_exec(r, t); }
    let re = regex_of(r)?; r.last.set(0);
    let all: Vec<V> = re.find_iter(t).map(|m| s(&t[m.range()])).collect();
    Ok(if all.is_empty() { V::Null } else { arr(all) })
}

/// String.prototype.search(pattern): the code unit index of the first match (a RegExp's own flags but g; anything else
/// made into a RegExp), -1 when none; lastIndex is left as it was
pub fn string_search(t: &str, p: &V) -> R {
    let made = match host_of::<RegExpV>(p) { Some(r) => RegExpV { source: r.source.clone(), flags: r.flags.replace('g', ""), last: Cell::new(0) }, None => RegExpV { source: match p { V::Undef => "(?:)".into(), x => to_str(x)? }, flags: String::new(), last: Cell::new(0) } };
    let re = regex_of(&made)?;
    Ok(n(match re.find_from(t, 0).next() { Some(m) if !made.flags.contains('y') || m.range().start == 0 => len16(&t[..m.range().start]) as f64, _ => -1.0 }))
}

// ---- live JavaScript objects --------------------------------------------------------------------------------------
/// a JavaScript object of the caller's own class (not one of ours): it stays on the JavaScript side, and Rust reads,
/// writes and calls its members there, so its prototype's methods and its own changes stay the caller's
pub struct JsRef(pub u32);
impl Host for JsRef { fn kind(&self) -> &'static str { "JsRef" } fn as_any(&self) -> &dyn std::any::Any { self } }
thread_local! { static REFS: RefCell<std::collections::HashMap<u32, V>> = RefCell::new(std::collections::HashMap::new()); }
/// the one value for a JavaScript object's number (so === holds between two crossings of it)
pub fn js_ref(n: u32) -> V { REFS.with(|r| r.borrow_mut().entry(n).or_insert_with(|| V::Host(Rc::new(JsRef(n)))).clone()) }
/// Object.prototype.toString's tag of a host object, as the host gives it ("[object Math]", "[object Arguments]")
pub fn js_ref_tag(v: &V) -> Option<String> { js_ref_of(v).and_then(|r| ref_op("__ref.tag", r, &[]).ok()).and_then(|t| to_str(&t).ok()) }
pub fn js_ref_of(v: &V) -> Option<u32> { host_of::<JsRef>(v).map(|r| r.0) }
/// a live JavaScript object's own enumerable keys and values, in order (Object.entries there); None for any other value
pub fn ref_entries(v: &V) -> Option<Result<Vec<(String, V)>, V>> {
    let r = js_ref_of(v)?;
    Some(ref_op("__ref.entries", r, &[]).and_then(|es| {
        let es = match es { V::Arr(xs) => xs.borrow().clone(), _ => vec![] };
        es.iter().map(|e| Ok((to_str(&member(e, &n(0.0))?)?, member(e, &n(1.0))?))).collect()
    }))
}
fn ref_op(op: &str, r: u32, rest: &[V]) -> R { let mut a = vec![n(r as f64)]; a.extend(rest.iter().cloned()); crate::bridge::host_global(op, &a) }

// ---- symbols as keys, constructors, instanceof (Immutable.js) -------------------------------------------------------
/// an object key that is a symbol: a prefix no text key has, then the symbol's identity (a well-known one by name)
pub const SYM_KEY: &str = "\u{0}sym:";
thread_local! {
    static WELL_KNOWN: RefCell<Vec<(String, V)>> = RefCell::new(Vec::new());
    static REGISTERED: RefCell<Vec<(String, V)>> = RefCell::new(Vec::new());
    static SYM_BY_KEY: RefCell<Vec<(String, V)>> = RefCell::new(Vec::new());
}
/// Symbol.iterator and the other well-known symbols: one value each
pub fn well_known_symbol(name: &str) -> V {
    if let Some(v) = WELL_KNOWN.with(|m| m.borrow().iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())) { return v; }
    let v = V::Host(Rc::new(SymbolV(Some(format!("Symbol.{}", name)))));
    WELL_KNOWN.with(|m| m.borrow_mut().push((name.to_string(), v.clone())));
    v
}
/// Symbol.for(key): one symbol per key
fn registered_symbol(k: &str) -> V {
    if let Some(v) = REGISTERED.with(|m| m.borrow().iter().find(|(x, _)| x == k).map(|(_, v)| v.clone())) { return v; }
    let v = V::Host(Rc::new(SymbolV(Some(k.to_string()))));
    REGISTERED.with(|m| m.borrow_mut().push((k.to_string(), v.clone())));
    v
}
/// the key a symbol is kept under on an object
pub fn symbol_key(v: &V) -> String {
    let V::Host(h) = v else { return String::new() };
    // a well-known symbol by its name (the host's face maps "Symbol.iterator" back to its own), any other by identity
    let known = WELL_KNOWN.with(|m| m.borrow().iter().find(|(_, x)| matches!(x, V::Host(y) if Rc::ptr_eq(y, h))).map(|(n, _)| n.clone()));
    let k = match known { Some(n) => format!("{}Symbol.{}", SYM_KEY, n), None => format!("{}{:p}", SYM_KEY, Rc::as_ptr(h) as *const u8) };
    SYM_BY_KEY.with(|m| { let mut m = m.borrow_mut(); if !m.iter().any(|(x, _)| *x == k) { m.push((k.clone(), v.clone())); } });
    k
}
/// the symbol a key stands for (Object.getOwnPropertySymbols)
pub fn symbol_of_key(k: &str) -> Option<V> { if !k.starts_with(SYM_KEY) { return None; } SYM_BY_KEY.with(|m| m.borrow().iter().find(|(x, _)| x == k).map(|(_, v)| v.clone())) }
/// new F(...args) on a plain function: an object whose prototype is F.prototype, F run with it as this; an object F
/// returns is the answer instead (Record.js's RecordType)
pub fn construct_function(f: &V, args: &[V]) -> R {
    let p = crate::rt::member(f, &s("prototype"))?;
    let o = crate::rt::object_create(&if matches!(p, V::Obj(_)) { p } else { crate::rt::object_proto() }, &V::Undef)?;
    let r = crate::rt::call_this(f, &o, args)?;
    Ok(if matches!(r, V::Obj(_) | V::Arr(_) | V::Func(_)) { r } else { o })
}
/// v instanceof C: C's prototype on v's chain (a class value, or a function's prototype)
pub fn instance_of(v: &V, c: &V) -> R {
    #[cfg(feature = "ui-page")]
    if let Some(b) = crate::adapters::page_dom::instance_of(v, c) { return Ok(V::Bool(b)); }
    match c {
        V::Obj(o) if o.borrow().class_of.is_some() => { let p = crate::rt::proto_object(o.borrow().class_of.as_ref().unwrap()); Ok(V::Bool(crate::rt::in_chain(v, &p))) }
        // a host constructor (ShadowRoot, the caller's class): the host answers, as only it knows its objects' chains
        V::Func(f) if matches!(&**f, Func::Host(_)) => if matches!(v, V::Obj(_) | V::Arr(_) | V::Func(_) | V::Host(_)) { crate::bridge::host_global("__instanceof", &[v.clone(), c.clone()]) } else { Ok(V::Bool(false)) },
        V::Func(_) => { let p = crate::rt::member(c, &s("prototype"))?; Ok(V::Bool(matches!(p, V::Obj(_)) && crate::rt::in_chain(v, &p))) }
        _ => Err(type_error("Right-hand side of 'instanceof' is not callable")),
    }
}
