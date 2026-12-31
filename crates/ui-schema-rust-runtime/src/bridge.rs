// How a host calls a library written to Rust, and how the library calls the host's functions back. One JSON form for
// values both ways (the same in WebAssembly and in the native runner):
//   null true 1.5 "text"   as they are         {"u":1} undefined          {"n":"NaN"|"Inf"|"-Inf"|"-0"}
//   {"a":[...]} an array   {"o":[[k, v]...]} an object   {"e":"TypeError","m":"...","o":[...]} an Error
//   {"i":"List"|"Map"|"OrderedMap"|"Set"|"OrderedSet"|"Record","v":[...],"name"?,"c"?} an immutable value (t: the record type of ours it is of; c: a record of
//   a class of ours that extends a record type, made from the face's class on the host)
//   {"f":n} the host's function n (called back)   {"r":n,"m"?} a function of ours the host holds (called in by number;
//   m: it reads this, called as "this:<n>" with this first)   {"rt":n,"name","v":[[k, default]...]} a record type of ours
// A call answers {"ok": value} or {"throw": value}.
use crate::rt::*;
use crate::adapters::immutable as im;
use std::cell::RefCell;
use std::rc::Rc;

// ---- JSON ---------------------------------------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub enum J { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<J>), Obj(Vec<(String, J)>) }
impl J {
    pub fn field(&self, k: &str) -> Option<&J> { if let J::Obj(es) = self { es.iter().find(|(x, _)| x == k).map(|(_, v)| v) } else { None } }
}
pub fn json_string(t: &str) -> String {
    let mut b = String::from("\"");
    for ch in t.chars() {
        match ch {
            '"' => b.push_str("\\\""), '\\' => b.push_str("\\\\"), '\n' => b.push_str("\\n"), '\r' => b.push_str("\\r"),
            '\t' => b.push_str("\\t"), '\u{8}' => b.push_str("\\b"), '\u{c}' => b.push_str("\\f"),
            c if (c as u32) < 0x20 => b.push_str(&format!("\\u{:04x}", c as u32)),
            c => match crate::rt::lone_unit(c) { Some(u) => b.push_str(&format!("\\u{:04x}", u)), None => b.push(c) },
        }
    }
    b.push('"'); b
}
pub fn write_json(j: &J, out: &mut String) {
    match j {
        J::Null => out.push_str("null"), J::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        J::Num(x) => out.push_str(&num_text(*x)), J::Str(t) => out.push_str(&json_string(t)),
        J::Arr(xs) => { out.push('['); for (i, x) in xs.iter().enumerate() { if i > 0 { out.push(','); } write_json(x, out); } out.push(']'); }
        J::Obj(es) => { out.push('{'); for (i, (k, x)) in es.iter().enumerate() { if i > 0 { out.push(','); } out.push_str(&json_string(k)); out.push(':'); write_json(x, out); } out.push('}'); }
    }
}
/// how deep JSON text may nest arrays and objects: one level per `JSON_LEVEL_BYTES` of the stack the thread has left
/// (rt::stack_room), at least `MIN_JSON_DEPTH`. Deeper text is refused with an error rather than read by recursion
/// that could overflow the stack (which would end the whole program, where JavaScript would throw); the room covers
/// reading it, turning it into values, writing it back and dropping it, each one frame per level.
pub const JSON_LEVEL_BYTES: usize = 1024;
pub const MIN_JSON_DEPTH: usize = 64;
/// the stack a nested level must still find left as it is read (a debug build's frames are bigger than the
/// release build's that `JSON_LEVEL_BYTES` is sized for)
pub const JSON_STACK_RESERVE: usize = 256 << 10;
/// how deep JSON text read now may nest (one level per `JSON_LEVEL_BYTES` of the stack the thread has left)
pub fn json_depth_max() -> usize { (crate::rt::stack_room() / JSON_LEVEL_BYTES).max(MIN_JSON_DEPTH) }
pub fn parse_json(t: &str) -> Result<J, String> {
    // read as bytes: JSON's own marks are ASCII, and a text without escapes is copied as it stands (other bytes of
    // UTF-8 can't be mistaken for a mark)
    let b = t.as_bytes(); let mut i = 0;
    fn ws(t: &str, b: &[u8], i: &mut usize) {
        while *i < b.len() {
            if b[*i].is_ascii_whitespace() { *i += 1; continue; }
            if b[*i] >= 0x80 { if let Some(c) = t[*i..].chars().next() { if c.is_whitespace() { *i += c.len_utf8(); continue; } } }
            break;
        }
    }
    fn text(t: &str, b: &[u8], i: &mut usize) -> Result<String, String> {
        *i += 1; let st = *i;
        while *i < b.len() && b[*i] != b'"' && b[*i] != b'\\' { *i += 1; }
        if *i >= b.len() || b[*i] == b'"' { let s = t[st..*i].to_string(); *i += 1; return Ok(s); }
        // a text with escapes, as UTF-16 code units, so an escaped lone surrogate ("\ud83d") stays one (crate::rt::from_u16)
        let mut units: Vec<u16> = t[st..*i].encode_utf16().collect(); let mut buf = [0u16; 2];
        while *i < b.len() && b[*i] != b'"' {
            if b[*i] == b'\\' { let e = b[*i + 1]; *i += 2; match e {
                b'n' => units.push(0x0a), b't' => units.push(0x09), b'r' => units.push(0x0d), b'b' => units.push(0x08), b'f' => units.push(0x0c),
                b'u' => { let h = t.get(*i..*i + 4).ok_or("end of JSON")?; *i += 4; units.push(u16::from_str_radix(h, 16).map_err(|e| e.to_string())?); }
                _ => { let c = t[*i - 1..].chars().next().unwrap_or('\0'); units.extend_from_slice(c.encode_utf16(&mut buf)); *i += c.len_utf8() - 1; } } }
            else { let c = t[*i..].chars().next().unwrap_or('\0'); units.extend_from_slice(c.encode_utf16(&mut buf)); *i += c.len_utf8(); }
        }
        *i += 1; Ok(crate::rt::from_u16(&units))
    }
    fn val(t: &str, b: &[u8], i: &mut usize, d: usize, max: usize) -> Result<J, String> {
        ws(t, b, i);
        if *i >= b.len() { return Err("end of JSON".into()); }
        if (b[*i] == b'[' || b[*i] == b'{') && (d >= max || crate::rt::stack_room() < JSON_STACK_RESERVE) { return Err(format!("JSON nested deeper than {max} levels (the most this thread's stack holds)")); }
        match b[*i] {
            b'n' => { *i += 4; Ok(J::Null) } b't' => { *i += 4; Ok(J::Bool(true)) } b'f' => { *i += 5; Ok(J::Bool(false)) }
            b'"' => Ok(J::Str(text(t, b, i)?)),
            b'[' => { *i += 1; let mut xs = vec![]; ws(t, b, i); if b.get(*i) == Some(&b']') { *i += 1; return Ok(J::Arr(xs)); }
                loop { xs.push(val(t, b, i, d + 1, max)?); ws(t, b, i); if b.get(*i) == Some(&b',') { *i += 1; } else { *i += 1; break; } } Ok(J::Arr(xs)) }
            b'{' => { *i += 1; let mut es = vec![]; ws(t, b, i); if b.get(*i) == Some(&b'}') { *i += 1; return Ok(J::Obj(es)); }
                loop { ws(t, b, i); let k = if b.get(*i) == Some(&b'"') { text(t, b, i)? } else { match val(t, b, i, d + 1, max)? { J::Str(k) => k, _ => return Err("key".into()) } };
                    ws(t, b, i); *i += 1; let v = val(t, b, i, d + 1, max)?; es.push((k, v)); ws(t, b, i); if b.get(*i) == Some(&b',') { *i += 1; } else { *i += 1; break; } }
                Ok(J::Obj(es)) }
            _ => { let st = *i; while *i < b.len() && b"+-0123456789.eE".contains(&b[*i]) { *i += 1; } let n = &t[st..*i]; n.parse::<f64>().map(J::Num).map_err(|e| format!("{}: {}", n, e)) }
        }
    }
    let max = json_depth_max();
    let v = val(t, b, &mut i, 0, max)?; Ok(v)
}

// ---- values <-> JSON ----------------------------------------------------------------------------------------------
thread_local! {
    static OURS: RefCell<Vec<V>> = RefCell::new(Vec::new());
    static FN_NUMBERS: RefCell<std::collections::HashMap<usize, u32, crate::rt::KeyHash>> = RefCell::new(Default::default());
    // objects and arrays made in Rust that crossed to the host, by number for good: when one comes back, or crosses
    // again, it is the same object on both sides (identity holds, and either side's changes reach the other)
    static KEEP: RefCell<(Vec<V>, std::collections::HashMap<usize, u32, crate::rt::KeyHash>)> = RefCell::new((Vec::new(), Default::default()));
    // in one message: the kept objects already written (a later mention is the number alone, so cycles end)
    static SEEN: RefCell<std::collections::HashSet<u32>> = RefCell::new(std::collections::HashSet::new());
    // in one call: the kept objects the host sent, whose state goes back with the answer
    static TOUCHED: RefCell<Vec<Vec<u32>>> = RefCell::new(Vec::new());
    // values the host handed in with a number ({"h": n} beside the value): handed back unchanged by that number, so
    // the host gets its own object again (identity kept, as a JavaScript library returns what it was given). Held
    // (not just their addresses) until the outermost call ends, so no address is reused meanwhile.
    // per host call (calls nest through callbacks): the values the host handed in, by address, with the host's number
    static ORIGIN: RefCell<Vec<(Vec<(V, u32)>, std::collections::HashMap<usize, u32, crate::rt::KeyHash>)>> = RefCell::new(Vec::new());
}
fn addr(v: &V) -> Option<usize> { match v { V::Arr(x) => Some(Rc::as_ptr(x) as *const u8 as usize), V::Obj(x) => Some(Rc::as_ptr(x) as *const u8 as usize), V::Host(x) => Some(Rc::as_ptr(x) as *const u8 as usize), _ => None } }
fn remember(j: &J, v: V) -> V { if let (Some(J::Num(h)), Some(a)) = (j.field("h"), addr(&v)) { ORIGIN.with(|o| { if let Some(top) = o.borrow_mut().last_mut() { if !top.1.contains_key(&a) { top.0.push((v.clone(), *h as u32)); top.1.insert(a, *h as u32); } } }); } v }
/// a handed-in list, object, Map or Set given its new contents in place (false: some other kind, decoded afresh)
fn refresh(old: &V, j: &J) -> bool {
    match old {
        V::Arr(xs) => { let Some(J::Arr(items)) = j.field("a") else { return false }; let new: Vec<V> = items.iter().map(from_json).collect(); *xs.borrow_mut() = new; true }
        V::Obj(o) => { let Some(es) = j.field("o") else { return false }; let new: Vec<(String, V)> = pairs(es).into_iter().filter_map(|(k, x)| if let J::Str(k) = k { Some((k, from_json(&x))) } else { None }).collect(); let mut o = o.borrow_mut(); let msg = if o.class.is_some() { o.get("message") } else { None }; o.keys.clear(); o.vals.clear(); if let Some(m) = msg { o.set("message", m); } for (k, x) in new { o.set(&k, x); } true }
        V::Host(h) => {
            if let (Some(m), Some(J::Arr(es))) = (h.as_any().downcast_ref::<crate::adapters::js::MapV>(), j.field("jm")) { let new: Vec<(V, V)> = pairs(&J::Arr(es.clone())).iter().map(|(k, x)| (from_json(k), from_json(x))).collect(); *m.entries.borrow_mut() = new; m.idx.clear(); return true; }
            if let (Some(m), Some(J::Arr(xs))) = (h.as_any().downcast_ref::<crate::adapters::js::SetV>(), j.field("js")) { let new: Vec<V> = xs.iter().map(from_json).collect(); *m.items.borrow_mut() = new; m.idx.clear(); return true; }
            false
        }
        _ => false,
    }
}
/// {"hr": n}: a value already handed in for this call, met again (a cycle, or the same object twice): that same value
fn handed_again(h: u32) -> V { ORIGIN.with(|o| o.borrow().last().and_then(|t| t.0.iter().find(|(_, n)| *n == h).map(|(v, _)| v.clone())).unwrap_or(V::Undef)) }
fn pairs(j: &J) -> Vec<(J, J)> { if let J::Arr(xs) = j { xs.iter().filter_map(|e| if let J::Arr(p) = e { Some((p[0].clone(), p[1].clone())) } else { None }).collect() } else { vec![] } }
pub fn from_json(j: &J) -> V { let v = decode(j); if matches!(j, J::Obj(_)) { remember(j, v) } else { v } }
fn decode(j: &J) -> V {
    match j {
        J::Null => V::Null, J::Bool(b) => V::Bool(*b), J::Num(x) => V::Num(*x), J::Str(t) => s(t),
        J::Arr(xs) => arr(xs.iter().map(from_json).collect()),
        J::Obj(_) => {
            if let Some(J::Num(r)) = j.field("rid") { return kept_from(j, *r as u32); }
            if let Some(J::Num(n)) = j.field("rt") { if let Some(v) = KEEP.with(|k| k.borrow().0.get(*n as usize).cloned()) { return v; } }
            if let (Some(J::Num(n)), None) = (j.field("iid"), j.field("i")) { if let Some(v) = KEEP.with(|k| k.borrow().0.get(*n as usize).cloned()) { return v; } }
            if j.field("u").is_some() { return V::Undef; }
            // a built-in prototype (Object.prototype ...): Rust's own
            if let Some(J::Str(b)) = j.field("bp") { return match b.as_str() { "Array" => array_proto(), "Function" => function_proto(), _ => object_proto() }; }
            // one of our class values, prototype objects or live instances, as the host holds it
            if let Some(J::Str(c)) = j.field("cls") { return crate::model::class(c).map(|c| class_value(&c)).unwrap_or(V::Undef); }
            if let Some(J::Num(n)) = j.field("pr").or_else(|| j.field("ho")) { if let Some(v) = KEEP.with(|k| k.borrow().0.get(*n as usize).cloned()) { return v; } }
            if let Some(J::Str(t)) = j.field("n") { return n(match t.as_str() { "NaN" => f64::NAN, "Inf" => f64::INFINITY, "-Inf" => f64::NEG_INFINITY, _ => -0.0 }); }
            if let Some(J::Num(h)) = j.field("hr") { return handed_again(*h as u32); }
            // a value handed in earlier in this call, sent again with its contents now: written into the same value
            if let (Some(_), Some(J::Num(h))) = (j.field("re"), j.field("h")) { let old = handed_again(*h as u32); if refresh(&old, j) { return old; } }
            if let Some(J::Str(t)) = j.field("b") { return crate::adapters::js::to_bigint(&s(t)).unwrap_or(V::Undef); }
            // a list or object is known by its number before its contents are read, so a cycle inside comes back to it
            if let Some(J::Arr(xs)) = j.field("a") { let v = remember(j, arr(vec![])); let items: Vec<V> = xs.iter().map(from_json).collect(); if let V::Arr(a) = &v { *a.borrow_mut() = items; } if let Some(J::Arr(ps)) = j.field("ap") { for p in ps { if let J::Arr(p) = p { if let (Some(J::Str(k)), Some(x)) = (p.get(0), p.get(1)) { crate::rt::set_arr_prop(&v, k, from_json(x)); } } } } return v; }
            if let Some(J::Num(h)) = j.field("f") { return V::Func(Rc::new(Func::Host(*h as u32))); }
            if let Some(J::Num(r)) = j.field("jh") { return crate::adapters::js::js_ref(*r as u32); }
            if let Some(J::Arr(es)) = j.field("jm") { let m = crate::adapters::js::port("new.Map", &[]).unwrap().unwrap_or(V::Undef); for e in es { if let J::Arr(p) = e { let _ = method_call(&m, &s("set"), &[from_json(&p[0]), from_json(&p[1])], false, false, ""); } } return m; }
            if let Some(J::Arr(xs)) = j.field("js") { let m = crate::adapters::js::port("new.Set", &[]).unwrap().unwrap_or(V::Undef); for x in xs { let _ = method_call(&m, &s("add"), &[from_json(x)], false, false, ""); } return m; }
            if let Some(J::Num(x)) = j.field("x") { return OURS.with(|o| o.borrow().get(*x as usize).cloned().unwrap_or(V::Undef)); }
            if let Some(J::Num(r)) = j.field("r") { return OURS.with(|o| o.borrow().get(*r as usize).cloned().unwrap_or(V::Undef)); }
            if let Some(J::Str(kind)) = j.field("i") {
                let v = j.field("v").cloned().unwrap_or(J::Arr(vec![]));
                let items = || if let J::Arr(xs) = &v { xs.iter().map(from_json).collect() } else { vec![] };
                return match kind.as_str() {
                    "List" => im::list(items()),
                    "Map" | "OrderedMap" => im::map(kind == "OrderedMap", pairs(&v).iter().map(|(k, x)| (from_json(k), from_json(x))).collect::<Vec<_>>()),
                    "Set" | "OrderedSet" => im::set(kind == "OrderedSet", items()),
                    "IndexedSeq" => im::coll(im::Kind::IndexedSeq, items(), vec![]),
                    "SetSeq" => im::coll(im::Kind::SetSeq, items(), vec![]),
                    "KeyedSeq" => im::coll(im::Kind::KeyedSeq, vec![], pairs(&v).iter().map(|(k, x)| (from_json(k), from_json(x))).collect::<Vec<_>>()),
                    // a record of a class of ours (c: the class extends a record type): of that class's record type again
                    _ => { let es = pairs(&v).iter().map(|(k, x)| (from_json(k), from_json(x))).collect::<Vec<_>>();
                        let typed = j.field("c").and_then(|c| if let J::Str(c) = c { crate::model::class(c) } else { None }).and_then(|c| class_record_type(&c))
                            .or_else(|| j.field("t").and_then(|t| im::record_type_of(&from_json(t))));
                        match typed {
                            Some(rt) => im::record_typed(Some(rt.clone()), &rt.name, es),
                            None => im::record(match j.field("name") { Some(J::Str(t)) => t, _ => "Record" }, es),
                        } }
                };
            }
            let v = remember(j, V::Obj(Rc::new(crate::rt::Marked::new(Obj::default()))));
            let V::Obj(cell) = &v else { return v };
            if let Some(J::Str(c)) = j.field("c") { cell.borrow_mut().proto = crate::model::class(c); }
            // an object with no prototype at all (Object.create(null))
            if j.field("np").is_some() { cell.borrow_mut().pobj = Some(V::Null); }
            if let Some(J::Str(c)) = j.field("e") { cell.borrow_mut().class = Some(c.clone()); if let Some(J::Str(m)) = j.field("m") { cell.borrow_mut().set("message", s(m)); } }
            for (k, x) in pairs(j.field("o").unwrap_or(&J::Arr(vec![]))) { if let J::Str(k) = k { let x = from_json(&x); cell.borrow_mut().set(&k, x); } }
            // its symbol keys, each with the symbol
            for (k, x) in pairs(j.field("sy").unwrap_or(&J::Arr(vec![]))) { if let Ok(k) = key_of(&from_json(&k)) { let x = from_json(&x); cell.borrow_mut().set(&k, x); } }
            v
        }
    }
}
/// one value per record type, so the type crosses under one number whether it goes as itself or with a record of it
fn rt_value(rt: &Rc<im::RecordType>, given: Option<&V>) -> V {
    thread_local! { static RTS: RefCell<Vec<(Rc<im::RecordType>, V)>> = RefCell::new(Vec::new()); }
    RTS.with(|m| {
        if let Some((_, v)) = m.borrow().iter().find(|(r, _)| Rc::ptr_eq(r, rt)) { return v.clone(); }
        let v = given.cloned().unwrap_or_else(|| V::Host(Rc::new(im::RecordTypeV(rt.clone()))));
        m.borrow_mut().push((rt.clone(), v.clone()));
        v
    })
}
fn keep(v: &V) -> u32 {
    let a = addr(v).unwrap();
    KEEP.with(|k| { let mut k = k.borrow_mut(); if let Some(n) = k.1.get(&a) { return *n; } let n = k.0.len() as u32; k.0.push(v.clone()); k.1.insert(a, n); n })
}
fn new_message() { SEEN.with(|s| s.borrow_mut().clear()); }
/// a kept object the host sent back: the same Rust object, its contents now the host's
fn kept_from(j: &J, n: u32) -> V {
    let v = KEEP.with(|k| k.borrow().0.get(n as usize).cloned()).unwrap_or(V::Undef);
    TOUCHED.with(|t| { if let Some(top) = t.borrow_mut().last_mut() { if !top.contains(&n) { top.push(n); } } });
    match (&v, j.field("a"), j.field("o")) {
        (V::Arr(xs), Some(J::Arr(items)), _) => { let new: Vec<V> = items.iter().map(from_json).collect(); *xs.borrow_mut() = new; }
        (V::Host(h), _, _) if j.field("jm").is_some() || j.field("js").is_some() => {
            if let (Some(m), Some(J::Arr(es))) = (h.as_any().downcast_ref::<crate::adapters::js::MapV>(), j.field("jm")) { let new: Vec<(V, V)> = pairs(&J::Arr(es.clone())).iter().map(|(k, x)| (from_json(k), from_json(x))).collect(); *m.entries.borrow_mut() = new; m.idx.clear(); }
            if let (Some(m), Some(J::Arr(xs))) = (h.as_any().downcast_ref::<crate::adapters::js::SetV>(), j.field("js")) { let new: Vec<V> = xs.iter().map(from_json).collect(); *m.items.borrow_mut() = new; m.idx.clear(); }
        }
        (V::Obj(o), _, Some(es)) => { let mut keys = vec![]; let mut vals = vec![]; for (k, x) in pairs(es) { if let J::Str(k) = k { keys.push(key_text(&k)); vals.push(from_json(&x)); } } let mut o = o.borrow_mut(); let msg = if o.class.is_some() { o.get("message") } else { None }; o.keys = keys.into(); o.vals = vals; if let Some(m) = msg { if o.get("message").is_none() { o.set("message", m); } } }
        _ => {}
    }
    if j.field("a").is_some() || j.field("o").is_some() { adopted_seen(n, &v); }
    v
}
fn builtin_proto_name(v: &V) -> Option<&'static str> {
    if strict_eq(v, &object_proto()) { Some("Object") } else if strict_eq(v, &array_proto()) { Some("Array") } else if strict_eq(v, &function_proto()) { Some("Function") } else { None }
}
// ---- the host's objects Rust keeps ----------------------------------------------------------------------------------
// A plain object or array the host hands in is a copy here; one Rust still holds once the call is over is adopted: kept
// under a number for good (KEEP, so it crosses back by rid and stays one object both ways), with what the host last
// saw of it, so a write Rust makes in a later call (ref.current = v in a kept closure) goes back as that change alone.
#[derive(Clone)]
enum Seen { Keys(Vec<(String, V)>), Items(Vec<V>) }
thread_local! { static ADOPTED: RefCell<Vec<(u32, V, Seen)>> = RefCell::new(Vec::new()); }
/// whether v still holds what was recorded, without making a new record
fn seen_same(v: &V, was: &Seen) -> bool {
    match (v, was) {
        (V::Obj(o), Seen::Keys(a)) => { let o = o.borrow(); o.keys.len() == a.len() && o.keys.iter().zip(o.vals.iter()).zip(a.iter()).all(|((k, x), (k0, x0))| &**k == k0.as_str() && same_value(x0, x)) }
        (V::Arr(xs), Seen::Items(a)) => { let xs = xs.borrow(); xs.len() == a.len() && xs.iter().zip(a.iter()).all(|(x, y)| same_value(y, x)) }
        _ => true,
    }
}
fn seen_now(v: &V) -> Option<Seen> {
    match v {
        V::Obj(o) => { let o = o.borrow(); Some(Seen::Keys(o.keys.iter().map(|k| k.to_string()).zip(o.vals.iter().cloned()).collect())) }
        V::Arr(xs) => Some(Seen::Items(xs.borrow().clone())),
        _ => None,
    }
}
/// the handed plain objects and arrays of this call that something in Rust still holds: each one's references, less the
/// one ORIGIN holds and those from other handed values (its parents, which hand it on only if they are held themselves)
fn adopt_retained() -> Vec<J> {
    ORIGIN.with(|o| {
        let o = o.borrow();
        let Some(top) = o.last() else { return vec![] };
        let mut from_parents: std::collections::HashMap<usize, usize, crate::rt::KeyHash> = Default::default();
        let mut count = |x: &V| { if let Some(a) = addr(x) { if top.1.contains_key(&a) { *from_parents.entry(a).or_insert(0) += 1; } } };
        for (v, _) in &top.0 {
            match v { V::Obj(ob) => for x in ob.borrow().vals.iter() { count(x) }, V::Arr(xs) => for x in xs.borrow().iter() { count(x) }, _ => {} }
        }
        // decided for all first: the records taken after hold their values too
        let held: Vec<(V, u32)> = top.0.iter().filter(|(v, _)| {
            let (strong, plain) = match v { V::Obj(ob) => (Rc::strong_count(ob), ob.borrow().class.is_none() && ob.borrow().proto.is_none()), V::Arr(xs) => (Rc::strong_count(xs), true), _ => return false };
            let a = addr(v).unwrap();
            plain && !KEEP.with(|k| k.borrow().1.contains_key(&a)) && strong > 1 + from_parents.get(&a).copied().unwrap_or(0)
        }).cloned().collect();
        held.into_iter().map(|(v, h)| {
            let id = keep(&v);
            ADOPTED.with(|m| m.borrow_mut().push((id, v.clone(), seen_now(&v).unwrap())));
            J::Arr(vec![J::Num(h as f64), J::Num(id as f64)])
        }).collect()
    })
}
/// an adopted object's contents as the host now has them (it sent them in): nothing to send back for them
/// a kept object of ours whose contents the host now has (its copy stands for ours): Rust's later writes to it go back
/// with each answer (kd) as an adopted object's do
fn watch_sent(id: u32, v: &V) {
    let Some(now) = seen_now(v) else { return };
    ADOPTED.with(|m| { let mut m = m.borrow_mut(); if let Some(e) = m.iter_mut().find(|e| e.0 == id) { e.2 = now; } else { m.push((id, v.clone(), now)); } });
}
fn adopted_seen(n: u32, v: &V) { ADOPTED.with(|m| { if let Some(e) = m.borrow_mut().iter_mut().find(|e| e.0 == n) { if let Some(s) = seen_now(v) { e.2 = s; } } }); }
/// each adopted object Rust changed since the host last saw it: [rid, [[key, value]...], [deleted keys]] for an object,
/// [rid, {"a": items}] for an array; adopted objects nothing in Rust holds any more are let go of here
fn adopted_changes() -> Vec<J> {
    let list: Vec<(u32, V, Seen)> = ADOPTED.with(|m| { let mut m = m.borrow_mut(); m.retain(|(_, v, _)| match v { V::Obj(o) => Rc::strong_count(o) > 2, V::Arr(x) => Rc::strong_count(x) > 2, _ => false });
        // only the ones whose contents moved since last seen (compared in place: most calls change none)
        m.iter().filter(|(_, v, was)| !seen_same(v, was)).map(|(id, v, was)| (*id, v.clone(), was.clone())).collect() });
    let mut out = vec![];
    for (id, v, was) in list {
        let now = seen_now(&v).unwrap();
        let change = match (&was, &now) {
            (Seen::Keys(a), Seen::Keys(b)) => {
                let set: Vec<J> = b.iter().filter(|(k, x)| !a.iter().any(|(k0, x0)| k0 == k && same_value(x0, x))).map(|(k, x)| J::Arr(vec![J::Str(k.clone()), to_json(x)])).collect();
                let del: Vec<J> = a.iter().filter(|(k, _)| !b.iter().any(|(k1, _)| k1 == k)).map(|(k, _)| J::Str(k.clone())).collect();
                if set.is_empty() && del.is_empty() { None } else { Some(J::Arr(vec![J::Num(id as f64), J::Arr(set), J::Arr(del)])) }
            }
            (Seen::Items(a), Seen::Items(b)) => if a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same_value(x, y)) { None } else { Some(J::Arr(vec![J::Num(id as f64), tag("a", J::Arr(b.iter().map(to_json).collect()))])) },
            _ => None,
        };
        if let Some(c) = change { out.push(c); ADOPTED.with(|m| { if let Some(e) = m.borrow_mut().iter_mut().find(|e| e.0 == id) { e.2 = now; } }); }
    }
    out
}
fn tag(k: &str, v: J) -> J { J::Obj(vec![(k.to_string(), v)]) }
pub fn to_json(v: &V) -> J {
    if let Some(a) = addr(v) { if let Some(h) = ORIGIN.with(|o| o.borrow().last().and_then(|t| t.1.get(&a).copied())) { return tag("h", J::Num(h as f64)); } }
    match v {
        V::Undef => tag("u", J::Num(1.0)), V::Null => J::Null, V::Bool(b) => J::Bool(*b),
        V::Num(x) => if x.is_nan() { tag("n", J::Str("NaN".into())) } else if x.is_infinite() { tag("n", J::Str(if *x > 0.0 { "Inf" } else { "-Inf" }.into())) } else if *x == 0.0 && x.is_sign_negative() { tag("n", J::Str("-0".into())) } else { J::Num(*x) },
        V::Str(t) => J::Str(t.to_string()),
        V::Arr(xs) => {
            let id = keep(v);
            if SEEN.with(|s| !s.borrow_mut().insert(id)) { return tag("rid", J::Num(id as f64)); }
            let mut fs = vec![("a".into(), J::Arr(xs.borrow().iter().map(to_json).collect())), ("rid".into(), J::Num(id as f64))];
            let ps = crate::rt::arr_props(v); if !ps.is_empty() { fs.push(("ap".into(), J::Arr(ps.iter().map(|(k, x)| J::Arr(vec![J::Str(k.clone()), to_json(x)])).collect()))); }
            // a DOM list an adapter made: the host gives it item(i)
            if crate::adapters::is_node_list(v) { fs.push(("nl".into(), J::Bool(true))); }
            J::Obj(fs)
        }
        // a built-in prototype: the host's own of that name
        V::Obj(_) if builtin_proto_name(v).is_some() => tag("bp", J::Str(builtin_proto_name(v).unwrap().into())),
        // a class of ours as a value: the host's face class for it
        V::Obj(ob) if crate::model::live_objects() && ob.borrow().class_of.is_some() => tag("cls", J::Str(ob.borrow().class_of.as_ref().unwrap().id.to_string())),
        // a class's prototype object: the host keeps one stand-in for it, its members asked for once (__info)
        V::Obj(ob) if crate::model::live_objects() && ob.borrow().proto_of.is_some() => tag("pr", J::Num(keep(v) as f64)),
        // an object with a prototype of its own (a class instance, Object.create(p)): live, by number for good; the host
        // reads and writes it through a stand-in whose prototype is its prototype's stand-in
        V::Obj(ob) if crate::model::live_objects() && ob.borrow().class.is_none() && (ob.borrow().proto.is_some() || matches!(ob.borrow().pobj, Some(V::Obj(_)))) => {
            let p = proto_of_value(v);
            J::Obj(vec![("ho".into(), J::Num(keep(v) as f64)), ("p".into(), if strict_eq(&p, &object_proto()) { J::Null } else { to_json(&p) })])
        }
        // a class of ours as a value: the host's face class for it
        V::Obj(ob) if crate::model::live_objects() && ob.borrow().class_of.is_some() => tag("cls", J::Str(ob.borrow().class_of.as_ref().unwrap().id.to_string())),
        // a class's prototype object: the host keeps one stand-in for it, its members asked for once (__info)
        V::Obj(ob) if crate::model::live_objects() && ob.borrow().proto_of.is_some() => tag("pr", J::Num(keep(v) as f64)),
        // an object with a prototype of its own (a class instance, Object.create(p)): live, by number for good; the host
        // reads and writes it through a stand-in whose prototype is its prototype's stand-in
        V::Obj(ob) if crate::model::live_objects() && ob.borrow().class.is_none() && (ob.borrow().proto.is_some() || matches!(ob.borrow().pobj, Some(V::Obj(_)) | Some(V::Host(_)))) => {
            let p = proto_of_value(v);
            J::Obj(vec![("ho".into(), J::Num(keep(v) as f64)), ("p".into(), if strict_eq(&p, &object_proto()) { J::Null } else { to_json(&p) })])
        }
        V::Obj(ob) => {
            let id = keep(v);
            if SEEN.with(|s| !s.borrow_mut().insert(id)) { return tag("rid", J::Num(id as f64)); }
            let o = ob.borrow();
            let es = J::Arr(o.keys.iter().zip(&o.vals).filter(|(k, _)| !(o.class.is_some() && &***k == "message")).map(|(k, x)| J::Arr(vec![J::Str(k.to_string()), to_json(x)])).collect());
            let mut out = match &o.class { Some(c) => vec![("e".into(), J::Str(c.clone())), ("m".into(), J::Str(o.get("message").map(|m| to_str(&m).unwrap_or_default()).unwrap_or_default())), ("o".into(), es)], None => vec![("o".into(), es)] };
            if let Some(c) = &o.proto { out.push(("c".into(), J::Str(c.id.to_string()))); }
            out.push(("rid".into(), J::Num(id as f64)));
            J::Obj(out)
        }
        V::Func(f) => match &**f {
            Func::Host(h) => tag("f", J::Num(*h as f64)),
            other => {
                let name = match other { Func::Proc { name, .. } => name.clone(), _ => String::new() };
                // one number per Rust function for good (the host keeps one JavaScript function for it)
                let a = Rc::as_ptr(f) as *const u8 as usize;
                // sent now: its properties go with this answer (the host may have let its copy go)
                crate::rt::fn_props_touched(a);
                let r = OURS.with(|o| { let mut o = o.borrow_mut(); if let Some(n) = FN_NUMBERS.with(|m| m.borrow().get(&a).copied()) { return n; } o.push(v.clone()); let n = (o.len() - 1) as u32; FN_NUMBERS.with(|m| m.borrow_mut().insert(a, n)); n });
                let mut es = vec![("r".into(), J::Num(r as f64)), ("name".into(), J::Str(name))];
                // a function that reads this: the host calls it with its this ("this:<n>")
                if matches!(other, Func::Proc { method: true, .. }) { es.push(("m".into(), J::Bool(true))); }
                // its own properties, once per crossing: a function its own properties lead back to (F.prototype.constructor
                // is F) crosses by its number alone the second time
                thread_local! { static FN_CROSSING: RefCell<Vec<usize>> = RefCell::new(vec![]); }
                if !FN_CROSSING.with(|c| c.borrow().contains(&a)) {
                    if let Some(ps) = fn_props(v) {
                        FN_CROSSING.with(|c| c.borrow_mut().push(a));
                        let p = J::Arr(ps.iter().map(|(k, x)| J::Arr(vec![J::Str(k.clone()), to_json(x)])).collect());
                        FN_CROSSING.with(|c| c.borrow_mut().retain(|x| *x != a));
                        es.push(("p".into(), p));
                    }
                }
                // an adapter's class (the page window's MouseEvent, Document ...): the host makes it a real class, new
                // through __page_new, its prototype the one that class's live values have (pc: it and what it extends)
                if let Some(c) = crate::adapters::live_ctor(v) { es.push(("pc".into(), J::Arr(crate::adapters::live_chain(&c).into_iter().map(J::Str).collect()))); }
                J::Obj(es)
            }
        },
        V::Host(_) if crate::adapters::js::big(v).is_some() => tag("b", J::Str(crate::adapters::js::bigint_text(crate::adapters::js::big(v).unwrap()))),
        // a record type made here (Record({...}, name)): kept for good under one number; the host makes one
        // Immutable.Record factory for it from its defaults and name, so records of it come back as that type
        V::Host(_) if im::record_type_of(v).is_some() => {
            let rt = im::record_type_of(v).unwrap();
            J::Obj(vec![("rt".into(), J::Num(keep(&rt_value(&rt, Some(v))) as f64)), ("name".into(), J::Str(rt.name.clone())), ("v".into(), J::Arr(rt.defaults.iter().map(|(k, x)| J::Arr(vec![to_json(k), to_json(x)])).collect()))])
        }
        V::Host(_) => {
            let kind = J::Str(match v { V::Host(h) => h.kind().to_string(), _ => unreachable!() });
            if let Some(c) = im::as_coll(v) {
                // an Immutable value made or held here (not a mutable one): kept for good under one number, so the host
                // keeps one JavaScript value for it (x.value() === x.value()); immutable, so its contents never need syncing
                let iid = if c.mutable.get() { None } else { Some(keep(v)) };
                if let Some(id) = iid { if SEEN.with(|s| !s.borrow_mut().insert(id)) { return tag("iid", J::Num(id as f64)); } }
                let body = if c.kind.keyed() { J::Arr(c.es().iter().map(|(k, x)| J::Arr(vec![to_json(k), to_json(x)])).collect()) } else { J::Arr(c.xs().iter().map(to_json).collect()) };
                let mut es = vec![("i".into(), kind), ("v".into(), body)];
                if c.kind == im::Kind::Record { es.push(("name".into(), J::Str(c.name.clone()))); }
                if let Some(cls) = c.rtype.as_ref().and_then(|rt| rt.class) { es.push(("c".into(), J::Str(cls.to_string()))); }
                // a record of a record type made here (Record({...})): its type with it (t), so the host makes it of
                // that type's factory and not of another unnamed one that shares the name "Record"
                else if let Some(rt) = &c.rtype { es.push(("t".into(), to_json(&rt_value(rt, None)))); }
                if let Some(id) = iid { es.push(("iid".into(), J::Num(id as f64))); }
                return J::Obj(es);
            }
            if let Some(r) = crate::adapters::js::js_ref_of(v) { return tag("jh", J::Num(r as f64)); }
            // a live host value of an adapter (the page's window, document, an element): by number for good, read,
            // written and called through the host's stand-in (pk: its class name, pm: the methods it answers)
            if let Some(k) = crate::adapters::live_kind(v) {
                let chain = J::Arr(crate::adapters::live_chain(&k).into_iter().map(J::Str).collect());
                return J::Obj(vec![("ho".into(), J::Num(keep(v) as f64)), ("p".into(), J::Null), ("pk".into(), J::Str(k)), ("pc".into(), chain), ("pm".into(), J::Arr(crate::adapters::live_methods(v).iter().map(|m| J::Str((*m).into())).collect())),
                    // pmc: the class whose prototype holds each method (Node, Element, Document ...), as a browser's
                    ("pmc".into(), J::Arr(crate::adapters::live_methods(v).iter().map(|m| crate::adapters::live_method_home(v, m).map_or(J::Null, |c| J::Str(c.into()))).collect()))]);
            }
            // a JavaScript Map or Set made in Rust: kept for good like objects (rid), so the host's copy stays the same Map
            if let V::Host(h) = v { let is_map = h.as_any().downcast_ref::<crate::adapters::js::MapV>().is_some(); if is_map || h.as_any().downcast_ref::<crate::adapters::js::SetV>().is_some() {
                let id = keep(v);
                if SEEN.with(|s| !s.borrow_mut().insert(id)) { return tag("rid", J::Num(id as f64)); }
                let body = if let Some(m) = h.as_any().downcast_ref::<crate::adapters::js::MapV>() { ("jm", J::Arr(m.entries.borrow().iter().map(|(k, x)| J::Arr(vec![to_json(k), to_json(x)])).collect())) }
                    else { let m = h.as_any().downcast_ref::<crate::adapters::js::SetV>().unwrap(); ("js", J::Arr(m.items.borrow().iter().map(to_json).collect())) };
                return J::Obj(vec![(body.0.into(), body.1), ("rid".into(), J::Num(id as f64))]);
            } }
            // a host value of ours with no JSON form (a JS Map, a URL ...): handed over as a function-like handle
            OURS.with(|o| { let mut o = o.borrow_mut(); o.push(v.clone()); J::Obj(vec![("x".into(), J::Num((o.len() - 1) as f64)), ("kind".into(), kind)]) })
        }
    }
}
pub fn answer_json(r: &R) -> String {
    new_message();
    let j = match r { Ok(v) => J::Obj(vec![("ok".into(), to_json(v))]), Err(e) => J::Obj(vec![("throw".into(), to_json(e))]) };
    let mut out = String::new(); write_json(&j, &mut out); out
}
fn answer_from(j: &J) -> R {
    let r = if let Some(t) = j.field("throw") { Err(from_json(t)) } else { Ok(from_json(j.field("ok").unwrap_or(&J::Null))) };
    // kept objects the host's callback was handed: their state after it ran (a change it made is seen here)
    if let Some(J::Arr(ks)) = j.field("kept") { for k in ks { let _ = from_json(k); } }
    r
}

/// one call by a host: a process of the model by id, or a function of ours it holds ({"r": n}), with JSON arguments
pub fn call_json(target: &str, args: &str) -> String {
    ORIGIN.with(|o| o.borrow_mut().push((Vec::new(), Default::default())));
    TOUCHED.with(|t| t.borrow_mut().push(Vec::new()));
    let r = call_json_inner(target, args);
    new_message();
    // the answer, then each object or array the host handed in as it is now: the host writes back what Rust changed
    // (JavaScript callers share their objects with the function they call)
    let mut es = vec![match &r { Ok(v) => ("ok".to_string(), to_json(v)), Err(e) => ("throw".to_string(), to_json(e)) }];
    let handed: Vec<(V, u32)> = ORIGIN.with(|o| o.borrow().last().map(|t| t.0.clone()).unwrap_or_default());
    // Immutable values the host handed in: their numbers here, so the host's own value is the one that comes back later
    let imm: Vec<J> = handed.iter().filter(|(v, _)| im::coll_raw(v).map(|c| !c.mutable.get()).unwrap_or(false)).map(|(v, h)| J::Arr(vec![J::Num(*h as f64), J::Num(keep(v) as f64)])).collect();
    if !imm.is_empty() { es.push(("imm".into(), J::Arr(imm))); }
    // in a model leaning on the object model, the plain objects and arrays the host handed in are kept here for good
    // under a number, the host's own object its twin: handed again unchanged it is the same Rust object (a WeakMap key,
    // a hash), and Rust handing it back gives the host its own object (===); each is watched as an adopted object is,
    // so a write Rust makes to it in a later call (group.locked = ... in a setter) reaches the host's object (kd)
    if crate::model::live_objects() {
        let adopt: Vec<J> = handed.iter().filter(|(v, _)| matches!(v, V::Arr(_)) || matches!(v, V::Obj(o) if { let o = o.borrow(); o.class.is_none() && o.proto.is_none() && o.class_of.is_none() && o.proto_of.is_none() })).map(|(v, h)| { let id = keep(v); watch_sent(id, v); J::Arr(vec![J::Num(*h as f64), J::Num(id as f64)]) }).collect();
        if !adopt.is_empty() { es.push(("adopt".into(), J::Arr(adopt))); }
    }
    let sync: Vec<J> = handed.iter().filter_map(|(v, h)| {
        let body = match v {
            V::Arr(xs) => tag("a", J::Arr(xs.borrow().iter().map(to_json).collect())),
            V::Obj(o) => { let o = o.borrow(); tag("o", J::Arr(o.keys.iter().zip(&o.vals).map(|(k, x)| J::Arr(vec![J::Str(k.to_string()), to_json(x)])).collect())) }
            V::Host(x) if x.as_any().is::<crate::adapters::js::MapV>() || x.as_any().is::<crate::adapters::js::SetV>() => { let j = { ORIGIN.with(|o| { let mut o = o.borrow_mut(); let a = addr(v).unwrap(); let t = o.last_mut().unwrap(); let k = t.1.remove(&a); (k, a) }) }; let body = to_json(v); ORIGIN.with(|o| { if let (Some(k), Some(t)) = (j.0, o.borrow_mut().last_mut()) { t.1.insert(j.1, k); } }); body }
            _ => return None,
        };
        Some(J::Arr(vec![J::Num(*h as f64), body]))
    }).collect();
    if !sync.is_empty() { es.push(("sync".into(), J::Arr(sync))); }
    // handed objects Rust keeps past this call (a closure, a kept object, module state hold them): kept for good under
    // a number (rid), the host's own object standing for them, so Rust's later writes reach the caller's object
    drop(handed); drop(r);
    let adopt = adopt_retained();
    if !adopt.is_empty() { es.push(("adopt".into(), J::Arr(adopt))); }
    // kept objects the host sent in: their state now (written whole unless this answer already wrote them)
    let touched = TOUCHED.with(|t| t.borrow_mut().pop().unwrap_or_default());
    let back: Vec<J> = touched.iter().filter_map(|n| KEEP.with(|k| k.borrow().0.get(*n as usize).cloned())).map(|v| to_json(&v)).collect();
    if !back.is_empty() { es.push(("kept".into(), J::Arr(back))); }
    // what Rust wrote since onto the host's objects it keeps: only the keys it changed, so the caller's own writes stay
    let kd = adopted_changes();
    if !kd.is_empty() { es.push(("kd".into(), J::Arr(kd))); }
    // properties of Rust functions the host holds, as they are now
    // only those touched since the last answer (written, or sent again), never every function the host holds
    let fnp: Vec<J> = crate::rt::fn_props_take().into_iter().filter_map(|a| FN_NUMBERS.with(|m| m.borrow().get(&a).copied())).filter_map(|n| {
        let f = OURS.with(|o| o.borrow().get(n as usize).cloned())?; let ps = fn_props(&f)?;
        Some(J::Arr(vec![J::Num(n as f64), J::Arr(ps.iter().map(|(k, x)| J::Arr(vec![J::Str(k.clone()), to_json(x)])).collect())]))
    }).collect();
    if !fnp.is_empty() { es.push(("fnp".into(), J::Arr(fnp))); }
    ORIGIN.with(|o| { o.borrow_mut().pop(); });
    let mut out = String::new(); write_json(&J::Obj(es), &mut out); out
}
fn call_json_inner(target: &str, args: &str) -> R {
    // a face loading module by module: init:*mode once, then init:<module> as each module loads
    if target == "init:*mode" { crate::rt::module_loads(); return Ok(V::Undef); }
    if let Some(m) = target.strip_prefix("init:") { return crate::model::init_module(m).map(|_| V::Undef); }
    // the library's module top levels first (a mixin onto a prototype), once
    crate::model::init_library()?;
    let args = match parse_json(args) { Ok(J::Arr(xs)) => xs.iter().map(from_json).collect::<Vec<_>>(), Ok(_) => vec![], Err(e) => return Err(error("SyntaxError", &e)) };
    if let Ok(id) = target.parse::<usize>() { let f = OURS.with(|o| o.borrow().get(id).cloned().unwrap_or(V::Undef)); return call(&f, &args); }
    // a function of ours that reads this, called by the host with its this first
    // new f(...) on the host, f a Rust function reading this (an ES5 constructor): the instance made here, its prototype
    // f.prototype, so it crosses live with its methods
    if let Some(Ok(id)) = target.strip_prefix("newfn:").map(|t| t.parse::<usize>()) { let f = OURS.with(|o| o.borrow().get(id).cloned().unwrap_or(V::Undef)); return crate::adapters::js::construct_function(&f, &args); }
    if let Some(Ok(id)) = target.strip_prefix("this:").map(|t| t.parse::<usize>()) { let f = OURS.with(|o| o.borrow().get(id).cloned().unwrap_or(V::Undef)); return call_this(&f, &arg(&args, 0), args.get(1..).unwrap_or(&[])); }
    // new <class>(...args) from the JavaScript face
    // render:egui(type, props): the AccessKit rows of one egui frame drawing the element (ui-egui builds)
    #[cfg(feature = "ui-egui")]
    if target == "render:egui" { let el = crate::adapters::react::element(&args)?; return crate::adapters::egui::accessibility(&el); }
    // render:counts(): [function components rendered, places whose slots a commit dropped] since the last call (ui-native builds)
    #[cfg(feature = "ui-native")]
    if target == "render:counts" { let [a, b] = crate::adapters::react::render_counts(); return Ok(arr(vec![V::Num(a as f64), V::Num(b as f64)])); }
    // render:egui-drive(type, props, steps): rows after the first frame and after each click/type step
    #[cfg(feature = "ui-egui")]
    if target == "render:egui-drive" { let el = crate::adapters::react::element(&args[..2.min(args.len())])?; let steps = match args.get(2) { Some(V::Arr(a)) => a.borrow().iter().cloned().collect::<Vec<_>>(), _ => vec![] }; return crate::adapters::egui::drive(&el, &steps); }
    // page:steps([[kind, ...], ...]): input gestures raised on the page as a browser raises them (ui-page builds)
    #[cfg(feature = "ui-page")]
    if target == "page:steps" { return crate::adapters::page_input::run_steps(&spread(&arg(&args, 0))); }
    // page:windows(): the windows pages opened, [{page, name, rect, open}]; page:close-window(page): the user closed one
    #[cfg(feature = "ui-page")]
    if target == "page:windows" { return Ok(arr(crate::adapters::page_dom::popouts().into_iter().map(|w| obj(vec![("page", n(w.page as f64)), ("name", s(&w.name)), ("rect", arr(w.rect.iter().map(|x| n(*x)).collect())), ("open", V::Bool(w.open))])).collect())); }
    #[cfg(feature = "ui-page")]
    if target == "page:close-window" { let p = to_num(&arg(&args, 0))? as usize; crate::adapters::page_dom::close_window(p); crate::adapters::page_input::forget_screen(p); return Ok(V::Undef); }
    // page:global(name, page?): the page's window or document (or any page global), live, for a test host to use as its own
    #[cfg(feature = "ui-page")]
    if target == "page:global" {
        let p = match arg(&args, 1) { V::Num(p) => p as usize, _ => 0 };
        let name = to_str(&arg(&args, 0))?;
        let w = crate::adapters::page_dom::window_value(p);
        return if name == "window" { Ok(w) } else { member(&w, &s(&name)) };
    }
    // page:ax(page): the page's accessibility tree as rows {role, name, value?, level?, checked?, selected?, expanded?,
    // disabled?, focused?, depth}, in tree order, to compare with a browser's accessibility snapshot
    #[cfg(feature = "ui-page")]
    if target == "page:ax" { return Ok(crate::adapters::page_ax::rows(to_num(&arg(&args, 0)).unwrap_or(0.0) as usize)); }
    // page:dump(page): what the page paints, element by element (page_dom::dump)
    #[cfg(feature = "ui-page")]
    if target == "page:dump" { return Ok(crate::adapters::page_dom::dump(to_num(&arg(&args, 0)).unwrap_or(0.0) as usize)); }
    // page:layout("none" | "flow"): whether pages lay out ("none": the page a test environment without layout gives)
    #[cfg(feature = "ui-page")]
    if target == "page:layout" { let m = to_str(&arg(&args, 0))?; if m != "none" && m != "flow" { return Err(type_error(&format!("page:layout: {m} is not none or flow"))); } crate::adapters::page_dom::set_layout(m == "flow"); return Ok(V::Undef); }
    // page:url(url): the address pages start at (a test environment's url, as jsdom's http://localhost/), kept across resets
    #[cfg(feature = "ui-page")]
    if target == "page:url" { let u = to_str(&arg(&args, 0))?; crate::adapters::page_dom::set_page_url(&u); return Ok(V::Undef); }
    // page:reset(): a fresh page, no listeners or observers
    #[cfg(feature = "ui-page")]
    if target == "page:reset" { crate::adapters::page_dom::reset(); return Ok(V::Undef); }
    // page:picture(w, h): the page painted by egui on a w x h screen (ui-page + ui-egui builds), as render:egui-drive's
    // pictures (meshes and textures a host paints)
    #[cfg(all(feature = "ui-page", feature = "ui-egui"))]
    if target == "page:picture" { return crate::adapters::page_egui::picture(to_num(&arg(&args, 0))? as f32, to_num(&arg(&args, 1))? as f32, match arg(&args, 2) { V::Num(p) => Some(p as usize), _ => None }); }
    // page:font-face(family, weight, style, base64 bytes): an app font file, as @font-face gives a browser (ui-page + ui-egui)
    #[cfg(all(feature = "ui-page", feature = "ui-egui"))]
    if target == "page:font-face" { crate::adapters::page_egui::add_font_face(&to_str(&arg(&args, 0))?, to_num(&arg(&args, 1))?, to_str(&arg(&args, 2))? == "italic", crate::adapters::page_egui::from_base64(&to_str(&arg(&args, 3))?)); return Ok(V::Undef); }
    // render:markup(type, props): the element rendered by the Rust runtime, as react-dom/server writes it (ui-native builds)
    #[cfg(feature = "ui-native")]
    if target == "render:markup" { let el = crate::adapters::react::element(&args)?; return crate::adapters::react::render_markup(&el); }
    // the host's stand-ins for our objects: a prototype's or class's members, and reads and writes on a live object
    if let Some(r) = live_target(target, &args) { return r; }
    if let Some(c) = target.strip_prefix("new:") { return match crate::model::class(c) { Some(c) => class_new(c, &args), None => Err(type_error(&format!("no class {} in the model", c))) }; }
    match crate::model::process(target) { Some((f, _)) => f(&[], &args), None => Err(type_error(&format!("no process {} in the model", target))) }
}

// ---- calling the host back ----------------------------------------------------------------------------------------
fn args_json(args: &[V]) -> String { new_message(); let mut out = String::new(); write_json(&J::Arr(args.iter().map(to_json).collect()), &mut out); out }

// the proof harness's host (a JavaScript module named "ao" the WebAssembly imports): only with the proof-bridge feature,
// which the translator's own builds turn on; an app's WebAssembly (a web page) imports nothing of ours and answers the
// host's globals itself, as a native app does
#[cfg(all(target_arch = "wasm32", feature = "proof-bridge"))]
mod wasm {
    #[link(wasm_import_module = "ao")]
    extern "C" {
        pub fn host_call(handle: u32, ptr: *const u8, len: usize) -> u64;
        pub fn trace_begin(pp: *const u8, pl: usize, ap: *const u8, al: usize) -> u64;
        pub fn trace_end(token: u32, ap: *const u8, al: usize);
    }
    /// the host turns call recording on (1) or off (0)
    #[no_mangle] pub extern "C" fn ao_trace(on: u32) { crate::rt::TRACE.with(|t| t.set(on != 0)); }
    #[no_mangle] pub extern "C" fn ao_alloc(len: usize) -> *mut u8 { let mut v = Vec::<u8>::with_capacity(len.max(1)); let p = v.as_mut_ptr(); std::mem::forget(v); p }
    #[no_mangle] pub unsafe extern "C" fn ao_free(p: *mut u8, len: usize) { drop(Vec::from_raw_parts(p, 0, len.max(1))); }
    pub unsafe fn take(p: *mut u8, len: usize) -> String { let v = Vec::from_raw_parts(p, len, len.max(1)); String::from_utf8(v).unwrap_or_default() }
    pub fn give(t: String) -> u64 { let mut b = t.into_bytes(); b.shrink_to_fit(); let (p, l) = (b.as_mut_ptr(), b.len()); std::mem::forget(b); ((p as u64) << 32) | l as u64 }
    /// ao_call(target, args JSON) -> (pointer << 32 | length) of the answer JSON; the host frees it with ao_free
    // a host calling in by name (the "by-name" feature); an app calling only the typed API has no names to call
    #[cfg(feature = "by-name")] #[no_mangle] pub unsafe extern "C" fn ao_call(tp: *mut u8, tl: usize, ap: *mut u8, al: usize) -> u64 {
        let (t, a) = (take(tp, tl), take(ap, al));
        give(super::call_json(&t, &a))
    }
}
#[cfg(all(target_arch = "wasm32", feature = "proof-bridge"))]
pub fn host_call(h: u32, args: &[V]) -> R {
    let a = args_json(args);
    let packed = unsafe { wasm::host_call(h, a.as_ptr(), a.len()) };
    // a host that answers nothing (0) hands no memory: nothing to take back
    if packed >> 32 == 0 { return Err(type_error("the JavaScript host gave no answer")); }
    let text = unsafe { wasm::take((packed >> 32) as usize as *mut u8, (packed & 0xffff_ffff) as usize) };
    match parse_json(&text) { Ok(j) => answer_from(&j), Err(e) => Err(error("SyntaxError", &e)) }
}
#[cfg(all(target_arch = "wasm32", feature = "proof-bridge"))]
pub fn trace_begin(pid: &str, args: &[V]) -> Option<(u32, Vec<V>)> {
    let a = args_json(args);
    let packed = unsafe { wasm::trace_begin(pid.as_ptr(), pid.len(), a.as_ptr(), a.len()) };
    if packed >> 32 == 0 { return None; }
    let text = unsafe { wasm::take((packed >> 32) as usize as *mut u8, (packed & 0xffff_ffff) as usize) };
    let j = parse_json(&text).ok()?;
    let token = match j.field("t") { Some(J::Num(x)) => *x as u32, _ => return None };
    let given = match j.field("args") { Some(J::Arr(xs)) => xs.iter().map(from_json).collect(), _ => args.to_vec() };
    Some((token, given))
}
#[cfg(all(target_arch = "wasm32", feature = "proof-bridge"))]
pub fn trace_end(token: u32, r: &R) { let a = answer_json(r); unsafe { wasm::trace_end(token, a.as_ptr(), a.len()) } }
#[cfg(not(all(target_arch = "wasm32", feature = "proof-bridge")))]
pub fn trace_begin(_pid: &str, _args: &[V]) -> Option<(u32, Vec<V>)> { None }
#[cfg(not(all(target_arch = "wasm32", feature = "proof-bridge")))]
pub fn trace_end(_token: u32, _r: &R) {}

/// a JavaScript global the host keeps (console.warn ...): called on the host as a callback with handle u32::MAX
pub fn host_global(name: &str, args: &[V]) -> R { crate::rt::unsteady(); let mut a = vec![s(name)]; a.extend(args.iter().cloned()); host_call(u32::MAX, &a) }

// a native build answers its host over stdin/stdout only under the runner (run_lines); an app on its own (an egui form,
// a crate's tests) has no JavaScript host, so the globals only a host has are answered here: the clock is the system's,
// timers wait in a queue egui.rs runs each frame (run_due_timers), and anything else a host would give is a TypeError
// naming it (never a read of stdin that would hang the app)
#[cfg(not(all(target_arch = "wasm32", feature = "proof-bridge")))]
thread_local! { static PIPED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
struct Timer { id: u32, due: f64, seq: u64, f: V, args: Vec<V>, every: Option<f64> }
thread_local! { static TIMERS: RefCell<(Vec<Timer>, u32, u64)> = const { RefCell::new((Vec::new(), 0, 0)) }; }
/// the clock in milliseconds: the system's natively, the host's in WebAssembly (which has no clock of its own)
#[cfg(all(target_arch = "wasm32", target_os = "unknown", not(feature = "proof-bridge")))]
pub fn clock_ms() -> f64 { js_sys::Date::now() }
#[cfg(not(any(all(target_arch = "wasm32", feature = "proof-bridge"), all(target_arch = "wasm32", target_os = "unknown"))))]
pub fn clock_ms() -> f64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64() * 1000.0).unwrap_or(0.0) }
#[cfg(all(target_arch = "wasm32", feature = "proof-bridge"))]
pub fn clock_ms() -> f64 { match host_global("Date.now", &[]) { Ok(V::Num(x)) => x, _ => 0.0 } }
fn set_timer(args: &[V], every: bool) -> R {
    let f = arg(args, 0);
    if !matches!(f, V::Func(_)) { return Ok(n(0.0)); }
    let wait = match arg(args, 1) { V::Num(x) if x.is_finite() && x > 0.0 => x, _ => 0.0 };
    let rest = args.get(2..).map(|a| a.to_vec()).unwrap_or_default();
    Ok(n(TIMERS.with(|t| { let mut t = t.borrow_mut(); t.1 += 1; t.2 += 1; let (id, seq) = (t.1, t.2); t.0.push(Timer { id, due: clock_ms() + wait, seq, f, args: rest, every: if every { Some(wait.max(1.0)) } else { None } }); id }) as f64))
}
fn clear_timer(args: &[V]) -> R { if let V::Num(id) = arg(args, 0) { TIMERS.with(|t| t.borrow_mut().0.retain(|x| x.id != id as u32)); } Ok(V::Undef) }
/// the timers JavaScript set that are due now, run in the order they come due (time, then the order they were set),
/// an interval set again; answers whether any ran and how many milliseconds until the next is due (None: none waiting)
pub fn run_due_timers() -> Result<(bool, Option<f64>), V> {
    let mut ran = false;
    loop {
        let now = clock_ms();
        let next = TIMERS.with(|t| { let mut t = t.borrow_mut(); let i = t.0.iter().enumerate().filter(|(_, x)| x.due <= now).min_by(|a, b| a.1.due.partial_cmp(&b.1.due).unwrap().then(a.1.seq.cmp(&b.1.seq))).map(|(i, _)| i)?; let x = t.0.remove(i);
            if let Some(every) = x.every { t.2 += 1; let seq = t.2; t.0.push(Timer { id: x.id, due: now + every, seq, f: x.f.clone(), args: x.args.clone(), every: x.every }); }
            Some((x.f, x.args)) });
        match next { Some((f, a)) => { ran = true; call(&f, &a)?; } None => break }
    }
    Ok((ran, TIMERS.with(|t| t.borrow().0.iter().map(|x| x.due).fold(None, |m: Option<f64>, d| Some(m.map_or(d, |m| m.min(d))))).map(|d| (d - clock_ms()).max(0.0))))
}
thread_local! { static DRAWS: RefCell<std::collections::VecDeque<f64>> = const { RefCell::new(std::collections::VecDeque::new()) }; }
/// the random numbers the next Math.random calls answer, in order (a recorded call's own draws, replayed so the
/// translation draws what the original drew: the same fixed source on both sides); after them, the generator's own
pub fn set_random_draws(draws: &[f64]) { DRAWS.with(|d| { let mut d = d.borrow_mut(); d.clear(); d.extend(draws.iter().copied()); }); }
// Math.random without a host: the draws handed in first, else xorshift64* seeded from the clock (not for secrets, as
// Math.random isn't)
fn random() -> f64 {
    if let Some(x) = DRAWS.with(|d| d.borrow_mut().pop_front()) { return x; }
    thread_local! { static SEED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
    SEED.with(|c| {
        let mut x = c.get();
        if x == 0 { x = (clock_ms() * 1000.0) as u64 | 1; }
        x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
        c.set(x);
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    })
}
/// the browser globals an app on its own has (no JavaScript host): the timers, and a window (also globalThis and self)
/// holding them with a location at "/", an empty document, a navigator and a localStorage kept in memory for the run
/// (UI Schema's schema cache, a debounced value's layout effect and drag and drop's merge timer read these)
thread_local! { static DEFINED: RefCell<Vec<(String, V)>> = const { RefCell::new(Vec::new()) }; }
/// a global the program's surroundings give it by name, read before any other (a test runner's own object, `jest`,
/// that the original's test classes name)
pub fn define_global(g: &str, v: V) { DEFINED.with(|d| { let mut d = d.borrow_mut(); d.retain(|(k, _)| k != g); d.push((g.to_string(), v)); }); }
fn hostless_global(g: &str) -> Option<V> {
    thread_local! { static MADE: RefCell<Vec<(String, V)>> = const { RefCell::new(Vec::new()) }; }
    if let Some(v) = DEFINED.with(|d| d.borrow().iter().find(|(k, _)| k == g).map(|(_, v)| v.clone())) { return Some(v); }
    if let Some(v) = MADE.with(|m| m.borrow().iter().find(|(k, _)| k == g).map(|(_, v)| v.clone())) { return Some(v); }
    let v = match g {
        "setTimeout" | "setImmediate" | "queueMicrotask" | "requestAnimationFrame" => native(|a| set_timer(a, false)),
        "setInterval" => native(|a| set_timer(a, true)),
        "clearTimeout" | "clearInterval" | "clearImmediate" | "cancelAnimationFrame" => native(clear_timer),
        "localStorage" | "sessionStorage" => {
            let store = Rc::new(RefCell::new(Vec::<(String, String)>::new()));
            let (a, b, c, d) = (store.clone(), store.clone(), store.clone(), store);
            obj(vec![
                ("getItem", native(move |x| { let k = to_str(&arg(x, 0))?; Ok(a.borrow().iter().find(|(kk, _)| *kk == k).map(|(_, v)| s(v)).unwrap_or(V::Null)) })),
                ("setItem", native(move |x| { let (k, v) = (to_str(&arg(x, 0))?, to_str(&arg(x, 1))?); let mut st = b.borrow_mut(); st.retain(|(kk, _)| *kk != k); st.push((k, v)); Ok(V::Undef) })),
                ("removeItem", native(move |x| { let k = to_str(&arg(x, 0))?; c.borrow_mut().retain(|(kk, _)| *kk != k); Ok(V::Undef) })),
                ("clear", native(move |_| { d.borrow_mut().clear(); Ok(V::Undef) })),
            ])
        }
        // the language's own globals read as values (options.now ?? Date.now, JSON, Math ...): the runtime's own, as
        // a host would hand over its own; performance.now is the same clock as Date.now
        "Date" | "Math" | "Number" | "Object" | "Symbol" | "Array" | "JSON" | "String" | "Boolean" | "BigInt" | "RegExp"
        | "isNaN" | "parseFloat" | "parseInt" => crate::adapters::js::global_value(g),
        // the language's Intl, answered from the language table (adapters/intl.rs)
        "Intl" => crate::adapters::intl::intl(),
        // the global constants (isFloating() ? Infinity : 8)
        "Infinity" => n(f64::INFINITY),
        "NaN" => n(f64::NAN),
        "undefined" => return Some(V::Undef),
        "performance" => obj(vec![("now", native(|_| Ok(n(clock_ms())))), ("timeOrigin", n(0.0))]),
        "location" => obj(vec![("href", s("app:/")), ("origin", s("app:")), ("protocol", s("app:")), ("host", s("")), ("hostname", s("")), ("pathname", s("/")), ("search", s("")), ("hash", s(""))]),
        "navigator" => obj(vec![("language", s("en-US")), ("languages", arr(vec![s("en-US")])), ("userAgent", s("ui-schema-rust")), ("onLine", V::Bool(true))]),
        "document" => obj(vec![]),
        "window" | "globalThis" | "self" => {
            let w = obj(vec![]);
            for k in ["setTimeout", "setInterval", "clearTimeout", "clearInterval", "queueMicrotask", "requestAnimationFrame", "cancelAnimationFrame", "localStorage", "sessionStorage", "location", "navigator", "document"] { if let Some(x) = hostless_global(k) { let _ = put(&w, &s(k), x); } }
            for k in ["window", "globalThis", "self"] { MADE.with(|m| m.borrow_mut().push((k.into(), w.clone()))); }
            return Some(w);
        }
        _ => return None,
    };
    MADE.with(|m| m.borrow_mut().push((g.into(), v.clone())));
    Some(v)
}
/// a host global answered without a host (see PIPED)
// what a build with no JavaScript host could not answer (a port with no Rust adapter, a global only a host has), in the
// order first asked: the release's check runs the crates' cases and its probe and expects none (unanswered_so_far)
thread_local! { static UNANSWERED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) }; }
#[cfg_attr(all(target_arch = "wasm32", feature = "proof-bridge"), allow(dead_code))]
fn unanswered(what: &str) { UNANSWERED.with(|u| { let mut u = u.borrow_mut(); if !u.iter().any(|x| x == what) { u.push(what.to_string()); } }) }
/// Every request this thread made that only a JavaScript host could answer (each once), for checks and logs.
pub fn unanswered_so_far() -> Vec<String> { UNANSWERED.with(|u| u.borrow().clone()) }
/// a console line where the app runs: the browser's console in a web page (as JavaScript's console.error would),
/// standard error elsewhere
#[cfg_attr(all(target_arch = "wasm32", feature = "proof-bridge"), allow(dead_code))]
fn console_line(level: &str, text: &str) {
    #[cfg(all(target_arch = "wasm32", target_os = "unknown", not(feature = "proof-bridge")))]
    {
        use js_sys::{Function, Reflect, JsString};
        let console = Reflect::get(&js_sys::global(), &JsString::from("console")).ok();
        let f = console.as_ref().and_then(|c| Reflect::get(c, &JsString::from(level)).ok()).filter(|f| f.is_function()).map(Function::from);
        if let (Some(c), Some(f)) = (console, f) { let _ = f.call1(&c, &JsString::from(text)); }
    }
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown", not(feature = "proof-bridge"))))]
    { let _ = level; eprintln!("{text}"); }
}
#[cfg_attr(all(target_arch = "wasm32", feature = "proof-bridge"), allow(dead_code))]
fn hostless(args: &[V]) -> R {
    let name = match arg(args, 0) { V::Str(x) => x.to_string(), _ => String::new() };
    let a = args.get(1..).unwrap_or(&[]);
    let g = match arg(a, 0) { V::Str(x) => x.to_string(), _ => String::new() };
    let found = hostless_global(&g);
    match name.as_str() {
        "Date.now" => Ok(n(clock_ms().floor())),
        "Math.random" => Ok(n(random())),
        // a setting: the process's environment (nothing to read in WebAssembly)
        #[cfg(not(all(target_arch = "wasm32", feature = "proof-bridge")))]
        "process.env" => Ok(std::env::var(to_str(&arg(a, 0)).unwrap_or_default()).map(|v| s(&v)).unwrap_or(V::Undef)),
        "__global.get" | "__global.named" => match found { Some(f) => Ok(f), None if name == "__global.get" => Ok(V::Undef), None => Err(error("ReferenceError", &format!("{g} is not defined"))) },
        "__global.typeof" => Ok(s(match found { Some(V::Func(_)) => "function", Some(_) => "object", None => "undefined" })),
        "console.warn" | "console.log" | "console.error" | "console.info" | "console.debug" => { console_line(&name[8..], &a.iter().map(|x| to_str(x).unwrap_or_default()).collect::<Vec<_>>().join(" ")); Ok(V::Undef) }
        // a JavaScript global called as a port (js.clearTimeout): the hostless global's own function, when there is one
        // v instanceof String (Number, Boolean, Symbol, BigInt) on a value no host made (a page node, a Rust object):
        // never a primitive's wrapper object, so false, as a browser answers for anything but new String(...)
        "port" if matches!(g.as_str(), "js.instanceof.String" | "js.instanceof.Number" | "js.instanceof.Boolean" | "js.instanceof.Symbol" | "js.instanceof.BigInt") => Ok(V::Bool(false)),
        "port" => match g.strip_prefix("js.").and_then(hostless_global) {
            Some(f @ V::Func(_)) => crate::rt::call(&f, a.get(1..).unwrap_or(&[])),
            _ => { unanswered(&format!("port {g}")); Err(type_error(&format!("{g} has no Rust adapter, and this app runs without a JavaScript host to answer it"))) }
        },
        _ => { unanswered(&name); Err(type_error(&format!("{name} needs a JavaScript host, and this app runs without one"))) }
    }
}
/// natively, the runner's host answers callbacks over the same pipe: {"callback": n, "args": [...]} out, an answer in
#[cfg(not(all(target_arch = "wasm32", feature = "proof-bridge")))]
pub fn host_call(h: u32, args: &[V]) -> R {
    use std::io::{BufRead, Write};
    if !PIPED.with(|p| p.get()) { return if h == u32::MAX { hostless(args) } else { Err(type_error("a JavaScript host's function was called, and this app runs without one")) }; }
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{{\"callback\":{},\"args\":{}}}", h, args_json(args)); let _ = out.flush(); drop(out);
    let mut line = String::new();
    if std::io::stdin().lock().read_line(&mut line).unwrap_or(0) == 0 { return Err(type_error("the host closed the pipe during a callback")); }
    match parse_json(line.trim()) { Ok(j) => answer_from(&j), Err(e) => Err(error("SyntaxError", &e)) }
}
/// the native runner: one call per line in ({"target": id, "args": [...]}), one answer per line out
#[cfg(not(all(target_arch = "wasm32", feature = "proof-bridge")))]
pub fn run_lines() {
    use std::io::{BufRead, Write};
    // AO_HOSTLESS=1: driven over the pipe but answering the host's globals itself, as an app on its own does (a test
    // of timers and the clock without a JavaScript host)
    PIPED.with(|p| p.set(std::env::var("AO_HOSTLESS").map_or(true, |v| v != "1")));
    loop {
        let mut line = String::new();
        if std::io::stdin().lock().read_line(&mut line).unwrap_or(0) == 0 { break; }
        if line.trim().is_empty() { continue; }
        let j = match parse_json(line.trim()) { Ok(j) => j, Err(e) => { println!("{}", answer_json(&Err(error("SyntaxError", &e)))); continue; } };
        let target = match j.field("target") { Some(J::Str(t)) => t.clone(), Some(J::Num(x)) => num_text(*x), _ => String::new() };
        let mut a = String::new(); write_json(j.field("args").unwrap_or(&J::Arr(vec![])), &mut a);
        let ans = std::panic::catch_unwind(|| call_json(&target, &a)).unwrap_or_else(|_| answer_json(&Err(error("Error", "the Rust code panicked"))));
        let mut out = std::io::stdout().lock(); let _ = writeln!(out, "{}", ans); let _ = out.flush();
    }
}

// ---- live objects: what the host's stand-ins ask -----------------------------------------------------------------
/// a member as the host sees it: [key, "f" (a function: the host calls it here by name), "g" (an accessor), "v" (a value)]
fn member_row(k: &str, kind: &str, x: Option<&V>) -> V { let mut r = vec![s(k), s(kind)]; if let Some(x) = x { r.push(x.clone()); } arr(r) }
/// a prototype object's or class value's members, its own prototype (null for Object.prototype and Function.prototype),
/// its class, and for a class its prototype object
fn info(o: &V) -> V {
    let mut rows = vec![]; let mut seen: Vec<String> = vec![];
    let mut cls: Option<Rc<Class>> = None; let mut proto = None;
    if let V::Obj(r) = o {
        let ob = r.borrow();
        for (k, x) in ob.keys.iter().zip(&ob.vals) {
            seen.push(k.to_string());
            rows.push(if matches!(x, V::Func(_)) { member_row(k, "f", None) } else { member_row(k, "v", Some(x)) });
        }
        for (k, _, _) in &ob.getters { if !seen.contains(k) { seen.push(k.clone()); rows.push(member_row(k, "g", None)); } }
        if let Some(c) = &ob.proto_of {
            cls = Some(c.clone());
            if !seen.iter().any(|x| x == "constructor") { seen.push("constructor".into()); rows.push(member_row("constructor", "v", Some(&class_value(c)))); }
            for (m, _) in c.methods.iter() { if !seen.iter().any(|x| x == m) { seen.push(m.to_string()); rows.push(member_row(m, "f", None)); } }
        }
        if let Some(c) = &ob.class_of {
            cls = Some(c.clone()); proto = Some(proto_object(c));
            for (m, _, _) in c.statics.iter() { if !seen.iter().any(|x| x == m) { seen.push(m.to_string()); rows.push(member_row(m, "f", None)); } }
        }
    }
    let up = proto_of_value(o);
    let up = if matches!(up, V::Null | V::Undef) || strict_eq(&up, &object_proto()) || strict_eq(&up, &function_proto()) { V::Null } else { up };
    let mut es = vec![("up", up), ("m", arr(rows))];
    if let Some(c) = &cls { es.push(("c", s(&c.id.to_string()))); es.push(("name", s(&c.name.to_string()))); }
    if let Some(p) = proto { es.push(("proto", p)); }
    obj(es)
}
/// the live-object targets: __info:pr:N / __info:cls:ID, and __get, __set, __has, __del, __keys, __own, __method on
/// [object, key, ...]
fn live_target(target: &str, args: &[V]) -> Option<R> {
    if let Some(rest) = target.strip_prefix("__info:") {
        let o = if let Some(n) = rest.strip_prefix("pr:") { KEEP.with(|k| k.borrow().0.get(n.parse::<usize>().unwrap_or(usize::MAX)).cloned()).unwrap_or(V::Undef) }
            else if let Some(c) = rest.strip_prefix("cls:") { crate::model::class(c).map(|c| class_value(&c)).unwrap_or(V::Undef) } else { V::Undef };
        return Some(Ok(info(&o)));
    }
    let (o, k) = (arg(args, 0), arg(args, 1));
    Some(match target {
        "__get" => member(&o, &k),
        "__set" => put(&o, &k, arg(args, 2)).map(|_| V::Undef),
        "__has" => has_property(&o, &k),
        "__own" => (|| { let has = matches!(has_own(&o, &k)?, V::Bool(true)); Ok(obj(vec![("has", V::Bool(has)), ("v", if has { member(&o, &k)? } else { V::Undef })])) })(),
        // a property found on the object or on its Rust prototypes (short of Object.prototype): {has, v}
        // a live host value: its members as the adapter answers them (a method is the stand-in's own, from pm)
        "__find" if crate::adapters::live_kind(&o).is_some() => (|| {
            let key = to_str(&k)?;
            // a method is its class's (the stand-in's prototype has it), unless something put its own in its place
            if crate::adapters::live_methods(&o).contains(&key.as_str()) && !crate::adapters::live_has_own(&o, &key) { return Ok(obj(vec![("has", V::Bool(false))])); }
            let x = match &o { V::Host(h) => crate::adapters::host_member(h, &key)?, _ => V::Undef };
            Ok(if matches!(x, V::Undef) { obj(vec![("has", V::Bool(false))]) } else { obj(vec![("has", V::Bool(true)), ("v", x)]) })
        })(),
        "__keys" if crate::adapters::live_kind(&o).is_some() => Ok(arr(vec![])),
        "__del" if crate::adapters::live_kind(&o).is_some() => (|| { crate::adapters::live_delete(&o, &to_str(&k)?); Ok(V::Bool(true)) })(),
        // an accessor the host defines on a live value (jest.spyOn(el, "offsetWidth", "get")): every caller reads through it
        "__define" => (|| { crate::adapters::live_define(&o, &to_str(&k)?, arg(args, 2), arg(args, 3)); Ok(V::Undef) })(),
        // Class.prototype[k] = x on a live class (o: its name; x undefined: taken away)
        "__page_patch" => (|| { let x = arg(args, 2); crate::adapters::live_patch(&to_str(&o)?, &to_str(&k)?, if matches!(x, V::Undef) { None } else { Some(x) }); Ok(V::Undef) })(),
        // the page's own method of a live value (the function its class's prototype has: a spy's original)
        "__page_builtin" => (|| { let key = to_str(&k)?; crate::adapters::live_builtin(&o, &key, args.get(2..).unwrap_or(&[])).unwrap_or_else(|| Err(type_error(&format!("{key} is not a function")))) })(),
        // whether a page class declares accessor k (the host puts it on that class's prototype for spies to find)
        "__page_declares" => (|| Ok(V::Bool(crate::adapters::live_declares(&to_str(&o)?, &to_str(&k)?))))(),
        // a live DOM list the host is about to read: its items now (the answer sends its state back)
        "__page_list" => { crate::adapters::refresh_list(&o); Ok(V::Undef) }
        "__page_new" => (|| { let name = to_str(&o)?; crate::adapters::live_new(&name, args.get(1..).unwrap_or(&[])).unwrap_or_else(|| Err(type_error(&format!("{name} is not a constructor")))) })(),
        "__del" => crate::adapters::js::port("deleteProperty", &[o, k]).unwrap_or(Ok(V::Undef)),
        "__keys" => crate::adapters::js::port("Object.keys", &[o]).unwrap_or(Ok(arr(vec![]))),
        "__find" => (|| {
            let key = key_of(&k)?; let mut cur = o.clone();
            for _ in 0..10_000 {
                if !matches!(cur, V::Obj(_)) || strict_eq(&cur, &object_proto()) || strict_eq(&cur, &function_proto()) { break; }
                let own = if let V::Obj(r) = &cur { r.borrow().get(&key) } else { None };
                let found = match own { Some(x) => Some(x), None => own_virtual(&cur, &key, &o)? };
                if let Some(x) = found { return Ok(obj(vec![("has", V::Bool(true)), ("v", x)])); }
                cur = proto_of_value(&cur);
            }
            Ok(obj(vec![("has", V::Bool(false))]))
        })(),
        "__method" => method_call(&o, &k, args.get(2..).unwrap_or(&[]), false, false, ""),
        _ => return None,
    })
}

// no JavaScript host: the clock is the system's, timers wait in Rust's queue and run in order when due, an interval runs
// again, a cleared timer never runs, and a port with no adapter is a TypeError (never a read of stdin that hangs)
#[cfg(all(test, not(target_arch = "wasm32")))]
mod hostless_tests {
    use super::*;
    /// the language's and the platform's globals a translated library reads as values (port js.global.X / js.value.X)
    const STANDARD_GLOBALS: &[&str] = &["Date", "Math", "Number", "Object", "Symbol", "Array", "JSON", "String", "Boolean", "BigInt", "RegExp",
        "isNaN", "parseFloat", "parseInt", "Intl", "Infinity", "NaN", "performance",
        "setTimeout", "clearTimeout", "setInterval", "clearInterval", "queueMicrotask", "requestAnimationFrame", "cancelAnimationFrame",
        "localStorage", "sessionStorage", "location", "navigator", "window", "globalThis", "self"];
    #[test]
    fn clock_and_timers_without_a_host() {
        let now = match host_global("Date.now", &[]) { Ok(V::Num(x)) => x, _ => panic!("Date.now gave no number") };
        assert!((now - clock_ms()).abs() < 5_000.0);
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let get = |g: &str| host_global("__global.get", &[s(g)]).unwrap_or(V::Undef);
        let (set, clear, every) = (get("setTimeout"), get("clearTimeout"), get("setInterval"));
        let note = |t: &'static str| { let l = log.clone(); native(move |_| { l.borrow_mut().push(t.into()); Ok(V::Undef) }) };
        let ok = |r: R| r.unwrap_or_else(|_| panic!("a timer call failed"));
        ok(call(&set, &[note("b"), n(20.0)]));
        ok(call(&set, &[note("a"), n(0.0)]));
        let gone = ok(call(&set, &[note("never"), n(0.0)]));
        ok(call(&clear, &[gone]));
        let tick = ok(call(&every, &[note("tick"), n(5.0)]));
        assert!(run_due_timers().unwrap_or((false, None)).0);
        assert_eq!(*log.borrow(), vec!["a".to_string()]);
        std::thread::sleep(std::time::Duration::from_millis(30));
        let (ran, next) = run_due_timers().unwrap_or((false, None));
        assert!(ran && next.is_some());
        assert_eq!(log.borrow().iter().filter(|x| *x == "b").count(), 1);
        assert!(log.borrow().iter().any(|x| x == "tick"));
        assert!(!log.borrow().iter().any(|x| x == "never"));
        ok(call(&get("clearInterval"), &[tick]));
        assert!(matches!(run_due_timers(), Ok((false, None))));
        assert!(matches!(host_global("__global.typeof", &[s("setTimeout")]), Ok(V::Str(t)) if &*t == "function"));
        assert!(matches!(host_global("Math.random", &[]), Ok(V::Num(x)) if (0.0..1.0).contains(&x)));
        assert!(host_global("port", &[s("some-lib.fn")]).is_err());
        // the language's globals read as values, never undefined: Dockview's dismissable layer reads options.now ?? Date.now
        let date_now = property(&get("Date"), &s("now")).unwrap_or(V::Undef);
        assert!(matches!(call(&date_now, &[]), Ok(V::Num(x)) if (x - clock_ms()).abs() < 5_000.0));
        assert!(matches!(call(&property(&get("performance"), &s("now")).unwrap_or(V::Undef), &[]), Ok(V::Num(_))));
        assert!(matches!(call(&property(&get("Math"), &s("floor")).unwrap_or(V::Undef), &[n(2.5)]), Ok(V::Num(x)) if x == 2.0));
        // every standard global a library may read as a value is there without a host (a silent undefined turns
        // `a ?? Date.now` into a throw and `x > Infinity` into false)
        for g in STANDARD_GLOBALS {
            assert!(!matches!(host_global("__global.get", &[s(g)]), Ok(V::Undef) | Err(_)), "{g} reads as undefined without a host");
        }
        assert!(matches!(get("Infinity"), V::Num(x) if x == f64::INFINITY));
        assert!(matches!(get("NaN"), V::Num(x) if x.is_nan()));
        // a window holding the timers, a location and a localStorage kept for the run
        let w = get("window");
        assert!(matches!(host_global("__global.typeof", &[s("window")]), Ok(V::Str(t)) if &*t == "object"));
        assert!(matches!(property(&w, &s("clearTimeout")), Ok(V::Func(_))));
        let ls = property(&w, &s("localStorage")).unwrap_or(V::Undef);
        ok(method_call(&ls, &s("setItem"), &[s("k"), s("v")], false, false, "setItem"));
        assert!(matches!(method_call(&ls, &s("getItem"), &[s("k")], false, false, "getItem"), Ok(V::Str(t)) if &*t == "v"));
        assert!(matches!(property(&property(&w, &s("location")).unwrap_or(V::Undef), &s("pathname")), Ok(V::Str(t)) if &*t == "/"));
    }
}
