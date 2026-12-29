//! The ECMAScript standard's own functions that need no host: Math's, JSON.parse, Object's integrity levels and property
//! descriptors, Number.parseInt as a value, Array.of, String.raw, Date.parse and Date.UTC. Each answers as the
//! standard says; convert/test/rust-js-standard.test.mjs calls every standard function (the names read from the
//! JavaScript engine running the test) and compares the answers.
use crate::rt::*;
use std::rc::Rc;

/// days since 1970-01-01 of a proleptic Gregorian date (Howard Hinnant's days_from_civil)
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y }; let era = if y >= 0 { y } else { y - 399 } / 400; let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
fn days_in_month(y: i64, m: i64) -> i64 { match m { 2 => if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 } }
/// parseInt(text, radix): the longest run of digits in the radix after white space and a sign (0x: radix 16)
fn parse_int(t: &str, radix: f64) -> f64 {
    let t = t.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let (neg, mut t) = match t.as_bytes().first() { Some(b'-') => (true, &t[1..]), Some(b'+') => (false, &t[1..]), _ => (false, t) };
    let mut r = if radix.is_finite() { (radix.trunc() as i64).rem_euclid(1 << 32) as u32 as i32 } else { 0 };
    let mut strip = true;
    if r != 0 { if !(2..=36).contains(&r) { return f64::NAN; } if r != 16 { strip = false; } } else { r = 10; }
    if strip && (t.starts_with("0x") || t.starts_with("0X")) { t = &t[2..]; r = 16; }
    let mut v = 0f64; let mut any = false;
    for c in t.chars() { match c.to_digit(r as u32) { Some(d) => { v = v * r as f64 + d as f64; any = true; } None => break } }
    if !any { return f64::NAN; }
    if neg { -v } else { v }
}
fn num(args: &[V], i: usize) -> Result<f64, V> { to_num(&arg(args, i)) }
fn to_uint32(x: f64) -> u32 { if !x.is_finite() { 0 } else { x.trunc().rem_euclid(4294967296.0) as u32 } }
fn to_int32(x: f64) -> i32 { to_uint32(x) as i32 }
fn math1(args: &[V], f: fn(f64) -> f64) -> R { num(args, 0).map(|x| n(f(x))) }

/// Math.hypot: Infinity if any argument is infinite (even with a NaN), else NaN if any is NaN, else the square root of
/// the sum of squares, scaled by the largest so it neither overflows nor underflows
fn hypot(args: &[V]) -> R {
    let xs: Vec<f64> = args.iter().map(to_num).collect::<Result<_, _>>()?;
    if xs.iter().any(|x| x.is_infinite()) { return Ok(n(f64::INFINITY)); }
    if xs.iter().any(|x| x.is_nan()) { return Ok(n(f64::NAN)); }
    let big = xs.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    if big == 0.0 { return Ok(n(0.0)); }
    // compensated sum of (x / big)^2, as V8 does
    let (mut sum, mut comp) = (0.0f64, 0.0f64);
    for x in &xs { let r = x / big; let y = r * r - comp; let t = sum + y; comp = (t - sum) - y; sum = t; }
    Ok(n(sum.sqrt() * big))
}

/// a JSON value as a JavaScript value (objects in key order, integer-like keys first, a repeated key keeping its first
/// place with its last value)
fn from_plain_json(j: &crate::bridge::J) -> V {
    use crate::bridge::J;
    match j {
        J::Null => V::Null, J::Bool(b) => V::Bool(*b), J::Num(x) => n(*x), J::Str(t) => s(t),
        J::Arr(xs) => arr(xs.iter().map(from_plain_json).collect()),
        J::Obj(kv) => { let mut o = Obj::default(); for (k, x) in kv { o.set(k, from_plain_json(x)); } V::Obj(Rc::new(Marked::new(o))) }
    }
}
/// JSON.parse's reviver walk (InternalizeJSONProperty): children first, a child the reviver answers undefined for is
/// deleted, then the reviver on (key, value)
fn revive(holder: &V, key: &str, f: &V) -> R {
    let val = property(holder, &s(key))?;
    match &val {
        V::Arr(xs) => { let len = xs.borrow().len(); for i in 0..len { let k = i.to_string(); let x = revive(&val, &k, f)?; if matches!(x, V::Undef) { xs.borrow_mut()[i] = V::Undef; } else { put(&val, &s(&k), x)?; } } }
        V::Obj(o) => {
            let keys: Vec<Rc<str>> = o.borrow().keys.iter().filter(|k| !k.starts_with(crate::adapters::js::SYM_KEY)).cloned().collect();
            for k in keys { let x = revive(&val, &k, f)?; if matches!(x, V::Undef) { o.borrow_mut().remove(&k); } else { put(&val, &s(&k), x)?; } }
        }
        _ => {}
    }
    call(f, &[s(key), val])
}
fn json_parse(args: &[V]) -> R {
    let t = to_str(&arg(args, 0))?;
    let j = crate::bridge::parse_json(&t).map_err(|e| error("SyntaxError", &format!("{} is not valid JSON ({})", shorten(&t), e)))?;
    let v = from_plain_json(&j);
    match arg(args, 1) {
        f @ V::Func(_) => { let root = obj(vec![("", v)]); revive(&root, "", &f) }
        _ => Ok(v),
    }
}
fn shorten(t: &str) -> String { let c: String = t.chars().take(30).collect(); if c.len() < t.len() { format!("\"{}\"...", c) } else { format!("\"{}\"", c) } }

/// an object's integrity level: 0 extensible, 1 not extensible, 2 sealed, 3 frozen (Object.preventExtensions, seal,
/// freeze); kept on the object, raised only
fn set_level(v: &V, level: u8) -> R {
    if let V::Obj(o) = v { let mut ob = o.borrow_mut(); if ob.integrity < level { ob.integrity = level; } }
    Ok(v.clone())
}
fn level_at_least(v: &V, level: u8) -> bool {
    match v {
        V::Obj(o) => { let ob = o.borrow(); ob.integrity >= level || (ob.integrity >= 1 && ob.keys.is_empty() && ob.getters.is_empty()) }
        // a primitive is frozen, sealed and not extensible
        V::Arr(_) | V::Func(_) | V::Host(_) => false,
        _ => true,
    }
}
fn descriptor(o: &V, key: &str) -> R {
    let V::Obj(r) = o else {
        return match o { V::Arr(xs) => Ok(if key == "length" { obj(vec![("value", n(xs.borrow().len() as f64)), ("writable", V::Bool(true)), ("enumerable", V::Bool(false)), ("configurable", V::Bool(false))]) }
            else if let Ok(i) = key.parse::<usize>() { match xs.borrow().get(i) { Some(x) => obj(vec![("value", x.clone()), ("writable", V::Bool(true)), ("enumerable", V::Bool(true)), ("configurable", V::Bool(true))]), None => V::Undef } } else { V::Undef }),
            V::Undef | V::Null => Err(type_error("Cannot convert undefined or null to object")), _ => Ok(V::Undef) };
    };
    let ob = r.borrow();
    let level = ob.integrity;
    if let Some((_, g, st)) = ob.getters.iter().find(|(k, _, _)| k == key) {
        let enumerable = ob.enum_acc.iter().any(|(_, k)| k == key);
        return Ok(obj(vec![("get", g.clone()), ("set", st.clone()), ("enumerable", V::Bool(enumerable)), ("configurable", V::Bool(level < 2))]));
    }
    match ob.get(key) {
        Some(x) => Ok(obj(vec![("value", x), ("writable", V::Bool(level < 3)), ("enumerable", V::Bool(true)), ("configurable", V::Bool(level < 2))])),
        None => Ok(V::Undef),
    }
}
/// String.raw: the template's raw pieces with the substitutions between them
fn string_raw(args: &[V]) -> R {
    let raw = property(&arg(args, 0), &s("raw"))?;
    let len = to_num(&property(&raw, &s("length"))?)?;
    let len = if len.is_nan() || len <= 0.0 { 0 } else { len as usize };
    let mut out = String::new();
    for i in 0..len {
        out.push_str(&to_str(&property(&raw, &n(i as f64))?)?);
        if i + 1 < len && i + 1 < args.len() { out.push_str(&to_str(&args[i + 1])?); }
    }
    Ok(s(&out))
}
/// Date.UTC(year, month?, day?, h?, min?, s?, ms?): the instant in ms (a two-digit year is 1900 + it)
fn date_utc(args: &[V]) -> R {
    let mut p = [f64::NAN, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    for (i, slot) in p.iter_mut().enumerate() { if i < args.len() { *slot = to_num(&args[i])?; } }
    if p.iter().any(|x| !x.is_finite()) { return Ok(n(f64::NAN)); }
    let mut y = p[0].trunc(); if (0.0..=99.0).contains(&y) { y += 1900.0; }
    let m = p[1].trunc(); let ym = y + (m / 12.0).floor(); let mn = m.rem_euclid(12.0);
    let days = days_from_civil(ym as i64, mn as i64 + 1, 1) as f64 + p[2].trunc() - 1.0;
    let t = days * 86_400_000.0 + p[3].trunc() * 3_600_000.0 + p[4].trunc() * 60_000.0 + p[5].trunc() * 1000.0 + p[6].trunc();
    Ok(n(if t.abs() <= 8.64e15 { t } else { f64::NAN }))
}
/// Date.parse for the standard's own form (YYYY, YYYY-MM, YYYY-MM-DD, then THH:mm, :ss, .sss and Z or ±HH:mm; a date
/// alone is UTC, a date-time without an offset local time, which is UTC here) and the RFC 2822 form toUTCString
/// writes; anything else NaN
fn date_parse(args: &[V]) -> R {
    let t = to_str(&arg(args, 0))?;
    Ok(n(parse_iso(t.trim()).or_else(|| parse_utc_string(t.trim())).unwrap_or(f64::NAN)))
}
fn parse_iso(t: &str) -> Option<f64> {
    let b = t.as_bytes(); let mut i = 0;
    let digits = |i: &mut usize, k: usize| -> Option<f64> { if *i + k > b.len() || !b[*i..*i + k].iter().all(|c| c.is_ascii_digit()) { return None; } let v = t[*i..*i + k].parse::<f64>().ok(); *i += k; v };
    let year = if b.first() == Some(&b'+') || b.first() == Some(&b'-') { let neg = b[0] == b'-'; i = 1; let y = digits(&mut i, 6)?; if neg { -y } else { y } } else { digits(&mut i, 4)? };
    let (mut mo, mut d, mut h, mut mi, mut sec, mut ms) = (1.0, 1.0, 0.0, 0.0, 0.0, 0.0);
    if i < b.len() && b[i] == b'-' { i += 1; mo = digits(&mut i, 2)?; if i < b.len() && b[i] == b'-' { i += 1; d = digits(&mut i, 2)?; } }
    let mut offset = Some(0.0);
    if i < b.len() && (b[i] == b'T' || b[i] == b't') {
        i += 1; h = digits(&mut i, 2)?; if b.get(i) != Some(&b':') { return None; } i += 1; mi = digits(&mut i, 2)?;
        if b.get(i) == Some(&b':') { i += 1; sec = digits(&mut i, 2)?; if b.get(i) == Some(&b'.') { i += 1; let st = i; while i < b.len() && b[i].is_ascii_digit() { i += 1; } if i == st { return None; } ms = format!("0.{}", &t[st..i]).parse::<f64>().ok()? * 1000.0; ms = ms.trunc(); } }
        offset = None;
        if i < b.len() {
            if b[i] == b'Z' || b[i] == b'z' { i += 1; offset = Some(0.0); }
            else if b[i] == b'+' || b[i] == b'-' { let sign = if b[i] == b'-' { -1.0 } else { 1.0 }; i += 1; let oh = digits(&mut i, 2)?; if b.get(i) != Some(&b':') { return None; } i += 1; let om = digits(&mut i, 2)?; offset = Some(sign * (oh * 60.0 + om)); }
        }
    }
    if i != b.len() { return None; }
    if !(1.0..=12.0).contains(&mo) || d < 1.0 || d > days_in_month(year as i64, mo as i64) as f64 || h > 24.0 || mi > 59.0 || sec > 59.0 || (h == 24.0 && (mi > 0.0 || sec > 0.0 || ms > 0.0)) { return None; }
    let utc = date_utc(&[n(year), n(mo - 1.0), n(d), n(h), n(mi), n(sec), n(ms)]).ok()?;
    let mut t = match utc { V::Num(x) => x, _ => return None };
    // (a two-digit-looking year here is a real year: Date.UTC's 1900 rule doesn't apply to this form)
    if (0.0..=99.0).contains(&year) { t -= (days_from_civil(year as i64 + 1900, 1, 1) - days_from_civil(year as i64, 1, 1)) as f64 * 86_400_000.0; }
    // a local time is UTC here (the runtime's zone without a host)
    Some(t - offset.unwrap_or(0.0) * 60_000.0)
}
fn parse_utc_string(t: &str) -> Option<f64> {
    // "Tue, 29 Dec 2026 06:45:00 GMT"
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let w: Vec<&str> = t.split(|c: char| c == ' ' || c == ',').filter(|x| !x.is_empty()).collect();
    if w.len() < 5 { return None; }
    let (d, m, y) = (w[1].parse::<f64>().ok()?, MONTHS.iter().position(|x| x.eq_ignore_ascii_case(w[2]))? as f64, w[3].parse::<f64>().ok()?);
    let hms: Vec<f64> = w[4].split(':').map(|x| x.parse::<f64>()).collect::<Result<_, _>>().ok()?;
    if hms.len() < 2 || w.get(5).is_some_and(|z| *z != "GMT" && *z != "UTC" && *z != "Z") { return None; }
    match date_utc(&[n(y), n(m), n(d), n(hms[0]), n(hms[1]), n(*hms.get(2).unwrap_or(&0.0))]).ok()? { V::Num(x) if x.is_finite() => Some(x), _ => None }
}

/// structuredClone(v): a deep copy of plain objects, arrays, Maps, Sets, Dates and primitives, each value copied once
/// (shared parts stay shared, cycles stay cycles); class instances become plain objects of their own keys; a function
/// or a symbol throws DataCloneError
fn structured_clone(v: &V, seen: &mut std::collections::HashMap<usize, V, KeyHash>) -> R {
    use crate::adapters::js::{MapV, SetV, host_of, iterate, port_globals};
    let addr = |p: *const u8| p as usize;
    match v {
        V::Undef | V::Null | V::Bool(_) | V::Num(_) | V::Str(_) => Ok(v.clone()),
        V::Arr(xs) => {
            if let Some(c) = seen.get(&addr(Rc::as_ptr(xs) as *const u8)) { return Ok(c.clone()); }
            let out = arr(vec![]); seen.insert(addr(Rc::as_ptr(xs) as *const u8), out.clone());
            let items: Vec<V> = xs.borrow().clone();
            let copied: Vec<V> = items.iter().map(|x| structured_clone(x, seen)).collect::<Result<_, _>>()?;
            if let V::Arr(o) = &out { *o.borrow_mut() = copied; }
            Ok(out)
        }
        V::Obj(o) => {
            if let Some(c) = seen.get(&addr(Rc::as_ptr(o) as *const u8)) { return Ok(c.clone()); }
            let out = obj(vec![]); seen.insert(addr(Rc::as_ptr(o) as *const u8), out.clone());
            let (keys, vals) = { let ob = o.borrow(); (ob.keys.clone(), ob.vals.clone()) };
            for (k, x) in keys.iter().zip(vals.iter()) { if k.starts_with(crate::adapters::js::SYM_KEY) { continue; } let c = structured_clone(x, seen)?; put(&out, &s(k), c)?; }
            Ok(out)
        }
        V::Host(h) if host_of::<MapV>(v).is_some() || host_of::<SetV>(v).is_some() => {
            let a = addr(Rc::as_ptr(h) as *const u8);
            if let Some(c) = seen.get(&a) { return Ok(c.clone()); }
            let is_map = host_of::<MapV>(v).is_some();
            let out = port_globals(if is_map { "new.Map" } else { "new.Set" }, &[]).unwrap_or_else(|| Ok(V::Undef))?; seen.insert(a, out.clone());
            for e in iterate(v)?.unwrap_or_default() {
                if is_map { let (k, x) = (property(&e, &n(0.0))?, property(&e, &n(1.0))?); let (k, x) = (structured_clone(&k, seen)?, structured_clone(&x, seen)?); method_call(&out, &s("set"), &[k, x], false, false, "")?; }
                else { let x = structured_clone(&e, seen)?; method_call(&out, &s("add"), &[x], false, false, "")?; }
            }
            Ok(out)
        }
        _ => Err(error("DataCloneError", &format!("{} could not be cloned.", to_str(v).unwrap_or_else(|_| "value".into())))),
    }
}

pub fn port(id: &str, args: &[V]) -> Option<R> {
    let a = |i| arg(args, i);
    Some(match id {
        "Math.acos" => math1(args, f64::acos), "Math.acosh" => math1(args, f64::acosh), "Math.asin" => math1(args, f64::asin), "Math.asinh" => math1(args, |x| if x == 0.0 { x } else { x.asinh() }),
        "Math.atan" => math1(args, f64::atan), "Math.atanh" => math1(args, f64::atanh), "Math.cbrt" => math1(args, f64::cbrt), "Math.cos" => math1(args, f64::cos), "Math.cosh" => math1(args, f64::cosh),
        "Math.exp" => math1(args, f64::exp), "Math.expm1" => math1(args, f64::exp_m1), "Math.log" => math1(args, f64::ln), "Math.log10" => math1(args, f64::log10), "Math.log1p" => math1(args, f64::ln_1p),
        "Math.log2" => math1(args, f64::log2), "Math.sin" => math1(args, f64::sin), "Math.sinh" => math1(args, f64::sinh), "Math.sqrt" => math1(args, f64::sqrt), "Math.tan" => math1(args, f64::tan),
        "Math.tanh" => math1(args, f64::tanh), "Math.fround" => math1(args, |x| x as f32 as f64),
        "Math.sign" => math1(args, |x| if x.is_nan() || x == 0.0 { x } else { x.signum() }),
        "Math.atan2" => (|| Ok(n(num(args, 0)?.atan2(num(args, 1)?))))(),
        "Math.pow" => (|| Ok(n(js_pow(num(args, 0)?, num(args, 1)?))))(),
        "Math.imul" => (|| Ok(n(to_int32(num(args, 0)?).wrapping_mul(to_int32(num(args, 1)?)) as f64)))(),
        "Math.clz32" => math1(args, |x| to_uint32(x).leading_zeros() as f64),
        "Math.hypot" => hypot(args),
        "JSON.parse" => json_parse(args),
        "structuredClone" | "js.structuredClone" => structured_clone(&a(0), &mut Default::default()),
        "Number.parseInt" | "parseInt" => (|| { let t = to_str(&a(0))?; let r = if matches!(a(1), V::Undef) { 0.0 } else { to_num(&a(1))? }; Ok(n(parse_int(&t, r))) })(),
        "Array.of" => Ok(arr(args.to_vec())),
        "String.raw" => string_raw(args),
        "Date.UTC" => date_utc(args),
        "Date.parse" => date_parse(args),
        "Object.hasOwn" => match a(0) { V::Undef | V::Null => Err(type_error("Cannot convert undefined or null to object")), o => has_own(&o, &a(1)) },
        "Object.fromEntries" => (|| { let mut o = Obj::default(); for e in crate::adapters::js::iterate(&a(0))?.ok_or_else(|| type_error("object is not iterable"))? { o.set(&key_of(&property(&e, &n(0.0))?)?, property(&e, &n(1.0))?); } Ok(V::Obj(Rc::new(Marked::new(o)))) })(),
        "Object.preventExtensions" => set_level(&a(0), 1), "Object.seal" => set_level(&a(0), 2), "Object.freeze" => set_level(&a(0), 3),
        "Object.isExtensible" => Ok(V::Bool(!level_at_least(&a(0), 1))), "Object.isSealed" => Ok(V::Bool(level_at_least(&a(0), 2))), "Object.isFrozen" => Ok(V::Bool(level_at_least(&a(0), 3))),
        "Object.getOwnPropertyDescriptor" => (|| descriptor(&a(0), &key_of(&a(1))?))(),
        "Object.getOwnPropertyDescriptors" => (|| {
            let o = a(0); let mut out = Obj::default();
            let names = match crate::adapters::js::port_more("Object.getOwnPropertyNames", &[o.clone()]) { Some(r) => r?, None => arr(vec![]) };
            for k in spread(&names) { let k = to_str(&k)?; out.set(&k, descriptor(&o, &k)?); }
            Ok(V::Obj(Rc::new(Marked::new(out))))
        })(),
        "Object.defineProperties" => (|| {
            let (o, props) = (a(0), a(1));
            for k in spread(&keys_of(&props)?) { let d = property(&props, &k)?; define_property(&o, &k, &d)?; }
            Ok(o)
        })(),
        _ => return None,
    })
}
