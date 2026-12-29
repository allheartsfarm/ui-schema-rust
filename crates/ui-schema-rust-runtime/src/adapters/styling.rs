// The styling and popup libraries' ports, answered in Rust over the runtime's values: Emotion (@emotion/hash,
// unitless, serialize, cache, sheet, react's css/keyframes), stylis (compile, serialize, stringify), dom-helpers' class
// helpers and @popperjs/core's createPopper. A translated Material UI (or any package that calls them) runs with no
// JavaScript host; the rules Emotion's cache inserts land in one in-memory sheet that egui reads (`sheet()`), and
// createPopper reads boxes from the objects it is handed (getBoundingClientRect, as Popper's virtual elements do)
// inside the viewport egui sets (`set_viewport`). The pure cores are ./css.rs, ./style.rs, ./sheet.rs, ./popper.rs and
// ./transition.rs, each held to the original library's recorded answers (rust/ao-ui-adapters).
// react-transition-group's components need the framework's state and timers, so they stay with the framework adapter
// (react.rs) and egui; `transition.rs` is the machine both drive.
use crate::adapters::{css, popper, sheet};
use crate::rt::*;
use std::cell::RefCell;
use std::rc::Rc;

thread_local! {
    static SHEET: RefCell<sheet::Sheet> = RefCell::new(sheet::Sheet::default());
    static SHEET_TEXTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static VIEWPORT: RefCell<popper::Rect> = const { RefCell::new(popper::Rect { x: 0.0, y: 0.0, width: 1280.0, height: 800.0 }) };
}
/// every rule Emotion's caches inserted, in order
pub fn sheet() -> sheet::Sheet { SHEET.with(|s| s.borrow().clone()) }
pub fn clear_sheet() { SHEET.with(|s| s.borrow_mut().clear()); SHEET_TEXTS.with(|t| t.borrow_mut().clear()) }
/// add one rule text to the sheet, as Emotion's sheet.insert does
pub fn insert_rule(r: &str) { SHEET.with(|s| s.borrow_mut().insert(r)); SHEET_TEXTS.with(|t| t.borrow_mut().push(r.to_string())) }
/// a React style object ({padding: 8, backgroundColor: "red"}) as declaration text, the way Emotion serializes it
pub fn declarations_of(style: &V) -> String {
    match val(style, &V::Undef) { Ok(v) => match css::serialize_styles(&[v], &[]) { css::Val::Styles { styles, .. } => styles, _ => String::new() }, Err(_) => String::new() }
}
/// the rule texts as inserted, in order
pub fn sheet_texts() -> Vec<String> { SHEET_TEXTS.with(|t| t.borrow().clone()) }
/// the area popups are kept inside (Popper's viewport): the shell's screen or window
pub fn set_viewport(r: popper::Rect) { VIEWPORT.with(|v| *v.borrow_mut() = r) }

const LIBRARIES: &[&str] = &["@emotion/hash", "@emotion/unitless", "@emotion/serialize", "@emotion/cache", "@emotion/sheet", "@emotion/react", "@emotion/utils", "@emotion/memoize", "@emotion/weak-memoize", "stylis", "dom-helpers", "@popperjs/core"];
fn split(id: &str) -> Option<(&str, &str, bool)> {
    let lib = LIBRARIES.iter().find(|l| id.starts_with(*l) && matches!(id.as_bytes().get(l.len()), Some(b'.') | Some(b'/')))?;
    let rest = &id[lib.len()..];
    // "dom-helpers/addClass.default" -> ("dom-helpers", "addClass"), "@emotion/hash.default" -> ("@emotion/hash", "default")
    let rest = rest.trim_start_matches('/');
    let rest = rest.trim_start_matches('.');
    let (value, name) = match rest.strip_prefix("value.") { Some(n) => (true, n), None => (false, rest) };
    let name = name.strip_suffix(".default").unwrap_or(name);
    Some((lib, name, value))
}

/// the ports this adapter fills (None: not one of its libraries)
pub fn port(id: &str, args: &[V]) -> Option<R> {
    let (lib, name, value) = split(id)?;
    let f: Option<fn(&[V]) -> R> = match (lib, name) {
        ("@emotion/hash", "default" | "") => Some(|a| Ok(s(&css::hash(&to_str(&arg(a, 0))?)))),
        ("@emotion/serialize", "serializeStyles") => Some(|a| serialize_styles(&arg(a, 0), &arg(a, 1), &arg(a, 2))),
        ("@emotion/react", "css") => Some(|a| serialize_styles(&arr(a.to_vec()), &V::Undef, &V::Undef)),
        ("@emotion/react", "keyframes") => Some(|a| keyframes(a)),
        ("@emotion/cache", "default" | "") => Some(|a| Ok(create_cache(&arg(a, 0)))),
        ("@emotion/sheet", "StyleSheet") => Some(|a| Ok(style_sheet(&arg(a, 0)))),
        ("@emotion/utils", "getRegisteredStyles") => Some(|a| registered_styles(&arg(a, 0), &arg(a, 1), &arg(a, 2))),
        ("@emotion/utils", "registerStyles") => Some(|a| { register(&arg(a, 0), &arg(a, 1), &arg(a, 2))?; Ok(V::Undef) }),
        ("@emotion/utils", "insertStyles") => Some(|a| { register(&arg(a, 0), &arg(a, 1), &arg(a, 2))?; insert(&arg(a, 0), &arg(a, 1))?; Ok(V::Undef) }),
        ("@emotion/memoize", "default" | "") | ("@emotion/weak-memoize", "default" | "") => Some(|a| Ok(memoize(arg(a, 0)))),
        ("stylis", "compile") => Some(|a| Ok(arr(css::compile(&to_str(&arg(a, 0))?).borrow().iter().map(element).collect()))),
        ("stylis", "serialize") => Some(|a| Ok(s(&serialize_elements(&arg(a, 0))))),
        ("stylis", "stringify") => Some(|_| Ok(s(""))),
        ("dom-helpers", "addClass") => Some(|a| class_op(&arg(a, 0), &arg(a, 1), |h, c| css::add_class(h, c))),
        ("dom-helpers", "removeClass") => Some(|a| class_op(&arg(a, 0), &arg(a, 1), |h, c| css::remove_class(h, c))),
        ("dom-helpers", "hasClass") => Some(|a| Ok(V::Bool(css::has_class(&class_of(&arg(a, 0)), &to_str(&arg(a, 1))?)))),
        ("@popperjs/core", "createPopper") => Some(|a| create_popper(&arg(a, 0), &arg(a, 1), &arg(a, 2))),
        _ => None,
    };
    if (lib, name) == ("@emotion/unitless", "default") || (lib, name) == ("@emotion/unitless", "") {
        return Some(Ok(obj(css::UNITLESS.iter().map(|k| (*k, n(1.0))).collect())));
    }
    let Some(f) = f else { return Some(Err(type_error(&format!("{} is not filled by adapters/styling.rs", id)))) };
    if value { return Some(Ok(native(f))); }
    Some(f(args))
}

// ---- values in and out -------------------------------------------------------------------------------------------------
fn get(v: &V, k: &str) -> V { property(v, &s(k)).unwrap_or(V::Undef) }
/// a runtime value as a style value; functions are called with the merged props (Emotion's function interpolations)
fn val(v: &V, props: &V) -> Result<css::Val, V> {
    Ok(match v {
        V::Undef => css::Val::Undef, V::Null => css::Val::Null, V::Bool(b) => css::Val::Bool(*b), V::Num(x) => css::Val::Num(*x), V::Str(t) => css::Val::Str(t.to_string()),
        V::Arr(xs) => css::Val::Arr(xs.borrow().iter().map(|x| val(x, props)).collect::<Result<_, _>>()?),
        V::Func(_) => if matches!(props, V::Undef) { css::Val::Str(String::new()) } else { val(&call(v, &[props.clone()])?, props)? },
        V::Obj(o) => {
            let styles = get(v, "styles");
            if let V::Str(st) = &styles {
                let next = linked(&get(v, "next"));
                return Ok(css::Val::Styles { name: to_str(&get(v, "name"))?, styles: st.to_string(), next, anim: matches!(get(v, "anim"), V::Num(x) if x == 1.0) });
            }
            let o = o.borrow();
            css::Val::Obj(o.keys.iter().zip(&o.vals).map(|(k, x)| Ok((k.to_string(), val(x, props)?))).collect::<Result<_, V>>()?)
        }
        V::Host(_) => css::Val::Str(to_str(v)?),
    })
}
fn linked(v: &V) -> Vec<(String, String)> {
    let mut out = vec![];
    let mut cur = v.clone();
    while let V::Obj(_) = cur { out.push((to_str(&get(&cur, "name")).unwrap_or_default(), to_str(&get(&cur, "styles")).unwrap_or_default())); cur = get(&cur, "next"); }
    out.reverse();
    out
}
fn styles_value(name: &str, styles: &str, next: &[(String, String)], anim: bool) -> V {
    let mut nx = V::Undef;
    for (n_, st) in next { nx = obj(vec![("name", s(n_)), ("styles", s(st)), ("next", nx)]); }
    let mut kv = vec![("name", s(name)), ("styles", s(styles)), ("next", nx)];
    if anim { kv.push(("anim", n(1.0))); }
    let text = if anim { format!("_EMO_{}_{}_EMO_", name, styles) } else { format!("{}{{{}}}", name, styles) };
    kv.push(("toString", native(move |_| Ok(s(&text)))));
    obj(kv)
}
fn registered_of(v: &V) -> Vec<(String, String)> {
    if let V::Obj(o) = v { let o = o.borrow(); o.keys.iter().zip(&o.vals).filter_map(|(k, x)| to_str(x).ok().map(|t| (k.to_string(), t))).collect() } else { vec![] }
}
fn serialize_styles(args: &V, registered: &V, props: &V) -> R {
    let list: Vec<css::Val> = spread(args).iter().map(|a| val(a, props)).collect::<Result<_, _>>()?;
    match css::serialize_styles(&list, &registered_of(registered)) { css::Val::Styles { name, styles, next, anim } => Ok(styles_value(&name, &styles, &next, anim)), _ => Ok(V::Undef) }
}
fn keyframes(args: &[V]) -> R {
    let list: Vec<css::Val> = args.iter().map(|a| val(a, &V::Undef)).collect::<Result<_, _>>()?;
    match css::keyframes(&list) { css::Val::Styles { name, styles, next, anim } => Ok(styles_value(&name, &styles, &next, anim)), _ => Ok(V::Undef) }
}

// ---- Emotion's cache, sheet and utils ----------------------------------------------------------------------------------
fn style_sheet(_opts: &V) -> V {
    obj(vec![
        ("tags", arr(vec![])),
        ("isSpeedy", V::Bool(false)),
        ("insert", native(|a| { let r = to_str(&arg(a, 0))?; SHEET.with(|s| s.borrow_mut().insert(&r)); SHEET_TEXTS.with(|t| t.borrow_mut().push(r)); Ok(V::Undef) })),
        ("flush", native(|_| { clear_sheet(); Ok(V::Undef) })),
        ("hydrate", native(|_| Ok(V::Undef))),
    ])
}
fn create_cache(opts: &V) -> V {
    let key = match get(opts, "key") { V::Str(k) => k.to_string(), _ => "css".to_string() };
    let sheet = style_sheet(opts);
    let cache = obj(vec![("key", s(&key)), ("sheet", sheet), ("inserted", obj(vec![])), ("registered", obj(vec![])), ("nonce", get(opts, "nonce"))]);
    let me = cache.clone();
    let insert_fn = native(move |a| {
        let (selector, serialized, sheet_v, should) = (to_str(&arg(a, 0)).unwrap_or_default(), arg(a, 1), arg(a, 2), truthy(&arg(a, 3)));
        let rules = css::insert_rules(&selector, &to_str(&get(&serialized, "styles"))?);
        let target = if matches!(sheet_v, V::Obj(_)) { sheet_v } else { get(&me, "sheet") };
        for r in rules { method_call(&target, &s("insert"), &[s(&r)], false, false, "sheet.insert")?; }
        if should { if let V::Obj(o) = get(&me, "inserted") { o.borrow_mut().set(&to_str(&get(&serialized, "name"))?, V::Bool(true)); } }
        Ok(V::Undef)
    });
    if let V::Obj(o) = &cache { o.borrow_mut().set("insert", insert_fn); }
    cache
}
/// registerStyles(cache, serialized, isStringTag): the class's styles kept under "<key>-<name>"
fn register(cache: &V, serialized: &V, _is_string_tag: &V) -> Result<(), V> {
    let class = format!("{}-{}", to_str(&get(cache, "key"))?, to_str(&get(serialized, "name"))?);
    if let V::Obj(o) = get(cache, "registered") { if o.borrow().get(&class).is_none() { o.borrow_mut().set(&class, get(serialized, "styles")); } }
    Ok(())
}
/// insertStyles: the style and its keyframes, once per name
fn insert(cache: &V, serialized: &V) -> Result<(), V> {
    let key = to_str(&get(cache, "key"))?;
    let inserted = get(cache, "inserted");
    let mut cur = serialized.clone();
    let mut first = true;
    while let V::Obj(_) = cur {
        let name = to_str(&get(&cur, "name"))?;
        let done = matches!(&inserted, V::Obj(o) if o.borrow().get(&name).is_some());
        if !done {
            let sel = if first { format!(".{}-{}", key, name) } else { String::new() };
            method_call(cache, &s("insert"), &[s(&sel), cur.clone(), get(cache, "sheet"), V::Bool(true)], false, false, "cache.insert")?;
        }
        first = false;
        cur = get(&cur, "next");
    }
    Ok(())
}
/// getRegisteredStyles(registered, rawClassName list, classNames): registered classes' styles joined with ";", others kept
fn registered_styles(registered: &V, list: &V, class_names: &V) -> R {
    let mut raw = String::new();
    for c in to_str(class_names)?.split(' ') {
        match registered_of(registered).into_iter().find(|(k, _)| k == c) {
            Some((_, st)) => { if let V::Arr(xs) = list { xs.borrow_mut().push(s(&format!("{};", st))); } }
            None if !c.is_empty() => { raw.push_str(c); raw.push(' '); }
            None => {}
        }
    }
    Ok(s(&raw))
}
fn memoize(f: V) -> V {
    let cache: Rc<RefCell<Vec<(String, V)>>> = Rc::new(RefCell::new(vec![]));
    native(move |a| {
        let k = to_str(&arg(a, 0))?;
        if let Some((_, v)) = cache.borrow().iter().find(|(x, _)| *x == k) { return Ok(v.clone()); }
        let v = call(&f, a)?;
        cache.borrow_mut().push((k, v.clone()));
        Ok(v)
    })
}

// ---- stylis -------------------------------------------------------------------------------------------------------------
fn element(el: &css::ElRef) -> V {
    let e = el.borrow();
    let props = match &e.props { css::Props::List(l) => arr(l.borrow().iter().map(|p| s(&css::st(p))).collect()), css::Props::Text(t) => s(&css::st(t)) };
    let kids = match &e.children { css::Kids::List(l) => arr(l.borrow().iter().map(element).collect()), css::Kids::Text(t) => s(&css::st(t)) };
    obj(vec![("value", s(&css::st(&e.value))), ("type", s(&e.kind)), ("props", props), ("children", kids), ("length", n(e.length as f64)), ("return", s(""))])
}
/// serialize(elements, stringify) over elements compile() answered
fn serialize_elements(list: &V) -> String {
    let mut out = String::new();
    for el in spread(list) {
        let kind = to_str(&get(&el, "type")).unwrap_or_default();
        let value = to_str(&get(&el, "value")).unwrap_or_default();
        match kind.as_str() {
            css::DECLARATION | css::IMPORT => out.push_str(&value),
            css::COMMENT => {}
            _ => {
                let head = if kind == css::RULESET { spread(&get(&el, "props")).iter().filter_map(|p| to_str(p).ok()).collect::<Vec<_>>().join(",") } else { value };
                let inner = serialize_elements(&get(&el, "children"));
                if !inner.is_empty() || kind == css::KEYFRAMES { out.push_str(&format!("{head}{{{inner}}}")); }
            }
        }
    }
    out
}

// ---- dom-helpers ----------------------------------------------------------------------------------------------------------
fn class_of(el: &V) -> String { to_str(&get(el, "className")).unwrap_or_default() }
fn class_op(el: &V, c: &V, f: impl Fn(&str, &str) -> String) -> R {
    let next = f(&class_of(el), &to_str(c)?);
    match el { V::Obj(o) => { o.borrow_mut().set("className", s(&next)); Ok(V::Undef) } _ => Err(type_error("dom-helpers: the element is not an object this runtime can change")) }
}

// ---- Popper ---------------------------------------------------------------------------------------------------------------
fn rect_of(el: &V) -> Result<popper::Rect, V> {
    let r = if matches!(get(el, "getBoundingClientRect"), V::Func(_)) { method_call(el, &s("getBoundingClientRect"), &[], false, false, "getBoundingClientRect")? } else { el.clone() };
    let f = |k: &str, alt: &str| -> f64 { match get(&r, k) { V::Num(x) => x, _ => match get(&r, alt) { V::Num(x) => x, _ => 0.0 } } };
    Ok(popper::Rect { x: f("x", "left"), y: f("y", "top"), width: f("width", "width"), height: f("height", "height") })
}
fn sides_of(v: &V) -> popper::Sides {
    match v { V::Num(x) => popper::Sides::all(*x), V::Obj(_) => { let g = |k: &str| match get(v, k) { V::Num(x) => x, _ => 0.0 }; popper::Sides { top: g("top"), right: g("right"), bottom: g("bottom"), left: g("left") } } _ => popper::Sides::default() }
}
/// Popper's options as the place() core takes them: the built-in modifiers' options, and the custom modifiers to call
fn options_of(o: &V) -> (popper::Options, Vec<V>) {
    let mut opts = popper::Options { placement: match get(o, "placement") { V::Str(p) => p.to_string(), _ => "bottom".into() }, ..popper::Options::default() };
    let mut custom = vec![];
    for m in spread(&get(o, "modifiers")) {
        let name = to_str(&get(&m, "name")).unwrap_or_default();
        let on = !matches!(get(&m, "enabled"), V::Bool(false));
        let mo = get(&m, "options");
        match name.as_str() {
            "offset" => if let V::Arr(xs) = get(&mo, "offset") { let xs = xs.borrow(); opts.offset = [to_num(xs.first().unwrap_or(&n(0.0))).unwrap_or(0.0), to_num(xs.get(1).unwrap_or(&n(0.0))).unwrap_or(0.0)]; },
            "flip" => opts.flip = if on { Some(popper::Flip { fallback: match get(&mo, "fallbackPlacements") { V::Arr(xs) => Some(xs.borrow().iter().filter_map(|x| to_str(x).ok()).collect()), _ => None }, flip_variations: !matches!(get(&mo, "flipVariations"), V::Bool(false)), padding: sides_of(&get(&mo, "padding")), ..popper::Flip::default() }) } else { None },
            "preventOverflow" => opts.prevent_overflow = if on { Some(popper::Prevent { padding: sides_of(&get(&mo, "padding")), alt_axis: truthy(&get(&mo, "altAxis")), tether: !matches!(get(&mo, "tether"), V::Bool(false)), ..popper::Prevent::default() }) } else { None },
            "arrow" => if on { if let V::Obj(_) = get(&mo, "element") { if let Ok(r) = rect_of(&get(&mo, "element")) { opts.arrow = Some((r.width, r.height, sides_of(&get(&mo, "padding")))); } } },
            "popperOffsets" | "computeStyles" | "applyStyles" | "eventListeners" | "hide" => {}
            _ => if on && matches!(get(&m, "fn"), V::Func(_)) { custom.push(m.clone()); },
        }
    }
    (opts, custom)
}
fn create_popper(reference: &V, popup: &V, options: &V) -> R {
    let state = obj(vec![]);
    let current = Rc::new(RefCell::new(options.clone()));
    let (r, p, st) = (reference.clone(), popup.clone(), state.clone());
    let cur = current.clone();
    let update = native(move |_| {
        let (opts, custom) = options_of(&cur.borrow());
        let (rr, pr) = (rect_of(&r)?, rect_of(&p)?);
        let placed = popper::place(rr, pr.width, pr.height, VIEWPORT.with(|v| *v.borrow()), &opts);
        let strategy = match get(&cur.borrow(), "strategy") { V::Str(x) => x.to_string(), _ => "absolute".into() };
        let (x, y) = (placed.x.round(), placed.y.round());
        let mut data = vec![("popperOffsets", obj(vec![("x", n(placed.x)), ("y", n(placed.y))])), ("hide", obj(vec![("isReferenceHidden", V::Bool(placed.reference_hidden)), ("hasPopperEscaped", V::Bool(placed.escaped))]))];
        if let Some((o, c)) = placed.arrow { let axis = if popper::base(&placed.placement) == "left" || popper::base(&placed.placement) == "right" { "y" } else { "x" }; data.push(("arrow", obj(vec![(axis, n(o)), ("centerOffset", n(c))]))); }
        if let V::Obj(o) = &st {
            let mut o = o.borrow_mut();
            o.set("placement", s(&placed.placement));
            o.set("strategy", s(&strategy));
            o.set("rects", obj(vec![("reference", obj(vec![("x", n(rr.x)), ("y", n(rr.y)), ("width", n(rr.width)), ("height", n(rr.height))])), ("popper", obj(vec![("x", n(0.0)), ("y", n(0.0)), ("width", n(pr.width)), ("height", n(pr.height))]))]));
            o.set("modifiersData", obj(data));
            o.set("styles", obj(vec![("popper", obj(vec![("position", s(&strategy)), ("left", s("0")), ("top", s("0")), ("transform", s(&format!("translate({}px, {}px)", num_text(x), num_text(y))))]))]));
            o.set("attributes", obj(vec![("popper", obj(vec![("data-popper-placement", s(&placed.placement)), ("data-popper-reference-hidden", V::Bool(placed.reference_hidden)), ("data-popper-escaped", V::Bool(placed.escaped))]))]));
            o.set("elements", obj(vec![("reference", r.clone()), ("popper", p.clone())]));
        }
        for m in custom { call(&get(&m, "fn"), &[obj(vec![("state", st.clone()), ("options", get(&m, "options")), ("name", get(&m, "name"))])])?; }
        Ok(st.clone())
    });
    let instance = obj(vec![("state", state.clone()), ("forceUpdate", update.clone()), ("update", update.clone()), ("destroy", native(|_| Ok(V::Undef)))]);
    let (cur2, up2) = (current.clone(), update.clone());
    if let V::Obj(o) = &instance { o.borrow_mut().set("setOptions", native(move |a| { *cur2.borrow_mut() = arg(a, 0); call(&up2, &[]) })); }
    let first = call(&update, &[])?;
    if let V::Func(_) = get(options, "onFirstUpdate") { call(&get(options, "onFirstUpdate"), &[first])?; }
    Ok(instance)
}

// The ports above answer as the originals did: the styling cases recorded from Emotion, stylis and dom-helpers
// (adapters/test/fixtures/ports/styling.ndjson) replayed through `port` over the runtime's values, inside a written crate:
//   AO_STYLING_CASES=<repo>/adapters/test/fixtures/ports/styling.ndjson cargo test styling_ports
// and the Popper cases (popper.ndjson, AO_POPPER_CASES) through createPopper, with Popper's modifier options as Material
// UI hands them (adapters/test/ui-cores.test.mjs writes a crate and runs both; the cores alone: rust/ao-ui-adapters).
#[cfg(test)]
mod tests {
    use super::*;
    use crate::bridge::{parse_json, J};

    fn v_of(j: &J) -> V {
        match j {
            J::Null => V::Null, J::Bool(b) => V::Bool(*b), J::Num(x) => n(*x), J::Str(t) => s(t),
            J::Arr(xs) => arr(xs.iter().map(v_of).collect()),
            J::Obj(es) => obj(es.iter().map(|(k, x)| (k.as_str(), v_of(x))).collect()),
        }
    }
    fn st(v: &V) -> String { to_str(v).unwrap_or_else(|_| panic!("not text")) }
    fn text(j: &J) -> String { let mut o = String::new(); crate::bridge::write_json(j, &mut o); o }
    fn field(v: &V, k: &str) -> J { match get(v, k) { V::Str(t) => J::Str(t.to_string()), V::Num(x) => J::Num(x), _ => J::Null } }
    fn call(id: &str, args: &[V]) -> V { port(id, args).unwrap_or_else(|| panic!("{id} is not filled")).unwrap_or_else(|e| panic!("{id} threw {}", to_str(&e).unwrap_or_default())) }
    /// stylis elements as the recorder kept them: value, type, props, children
    fn elements(v: &V) -> J {
        J::Arr(spread(v).iter().map(|e| {
            let props = match get(e, "props") { V::Arr(_) => J::Arr(spread(&get(e, "props")).iter().map(|p| J::Str(st(p))).collect()), p => J::Str(st(&p)) };
            let kids = match get(e, "children") { V::Arr(_) => elements(&get(e, "children")), k => J::Str(st(&k)) };
            J::Obj(vec![("value".into(), field(e, "value")), ("type".into(), field(e, "type")), ("props".into(), props), ("children".into(), kids)])
        }).collect())
    }
    fn styles(v: &V, answer: &J) -> J {
        J::Obj(["name", "styles"].iter().filter(|k| answer.field(k).is_some()).map(|k| (k.to_string(), field(v, k))).collect())
    }

    #[test]
    fn styling_ports_answer_as_the_originals() {
        let Ok(path) = std::env::var("AO_STYLING_CASES") else { eprintln!("AO_STYLING_CASES not set: skipped"); return };
        let (mut run, mut wrong) = (0, vec![]);
        for line in std::fs::read_to_string(path).unwrap().lines() {
            let case = parse_json(line).unwrap();
            let (Some(J::Str(port_id)), Some(answer)) = (case.field("port"), case.field("answer")) else { continue };
            let args: Vec<V> = match case.field("args") { Some(J::Arr(xs)) => xs.iter().map(v_of).collect(), _ => vec![] };
            let got = match port_id.as_str() {
                "@emotion/hash.default" | "@emotion/serialize.serializeStyles" => {
                    let r = call(port_id, &args);
                    if answer.field("name").is_some() { styles(&r, answer) } else { J::Str(st(&r)) }
                }
                "@emotion/react.keyframes" => styles(&call(port_id, &spread(&args[0])), answer),
                "stylis.compile" => elements(&call(port_id, &args)),
                "stylis.serialize" => { let els = call("stylis.compile", &args[..1]); J::Str(st(&call(port_id, &[els, s("stringify")]))) }
                "@emotion/cache.default#insert" | "@emotion/cache.default#insert-text" => {
                    clear_sheet();
                    let cache = call("@emotion/cache.default", &[obj(vec![("key", s("css"))])]);
                    if port_id.ends_with("#insert") {
                        let serialized = call("@emotion/serialize.serializeStyles", &args[..1]);
                        call("@emotion/utils.insertStyles", &[cache, serialized, V::Bool(false)]);
                    } else {
                        let serialized = obj(vec![("name", s("x")), ("styles", args[1].clone())]);
                        method_call(&cache, &s("insert"), &[args[0].clone(), serialized, get(&cache, "sheet"), V::Bool(false)], false, false, "insert").unwrap_or_else(|_| panic!("insert threw"));
                    }
                    J::Arr(sheet_texts().into_iter().map(J::Str).collect())
                }
                p if p.starts_with("dom-helpers/") => {
                    let el = obj(vec![("className", args[0].clone())]);
                    let r = call(p, &[el.clone(), args[1].clone()]);
                    if p.contains("hasClass") { J::Bool(truthy(&r)) } else { J::Str(class_of(&el)) }
                }
                _ => continue,
            };
            run += 1;
            if text(&got) != text(answer) { wrong.push(format!("{}: got {} want {}", text(case.field("id").unwrap()), text(&got), text(answer))); }
        }
        assert!(run >= 180, "only {run} cases ran");
        assert!(wrong.is_empty(), "{} of {run} wrong:\n{}", wrong.len(), wrong.join("\n"));
    }

    fn num(j: Option<&J>) -> f64 { match j { Some(J::Num(x)) => *x, _ => 0.0 } }
    fn boxed(x: f64, y: f64, w: f64, h: f64) -> V {
        let r = obj(vec![("x", n(x)), ("y", n(y)), ("left", n(x)), ("top", n(y)), ("width", n(w)), ("height", n(h)), ("right", n(x + w)), ("bottom", n(y + h))]);
        obj(vec![("getBoundingClientRect", native(move |_| Ok(r.clone())))])
    }
    fn options(j: Option<&J>) -> V { match j { Some(J::Obj(_)) => v_of(j.unwrap()), Some(J::Bool(b)) => V::Bool(*b), _ => obj(vec![]) } }

    #[test]
    fn create_popper_places_popups_as_popper_did() {
        let Ok(path) = std::env::var("AO_POPPER_CASES") else { eprintln!("AO_POPPER_CASES not set: skipped"); return };
        let (mut run, mut wrong) = (0, vec![]);
        for line in std::fs::read_to_string(path).unwrap().lines() {
            let case = parse_json(line).unwrap();
            let (Some(J::Arr(args)), Some(answer)) = (case.field("args"), case.field("answer")) else { continue };
            let a = &args[0];
            let (Some(J::Arr(rf)), Some(J::Arr(pp)), Some(J::Arr(bd)), Some(o)) = (a.field("reference"), a.field("popper"), a.field("boundary"), a.field("options")) else { continue };
            let f = |xs: &Vec<J>, i: usize| num(xs.get(i));
            set_viewport(popper::Rect { x: f(bd, 0), y: f(bd, 1), width: f(bd, 2), height: f(bd, 3) });
            // the modifiers as Material UI's Popper hands them (record-popper.mjs builds the same list for the original)
            let flip = o.field("flip"); let prevent = o.field("preventOverflow"); let arrow = o.field("arrow");
            let mut mods = vec![
                obj(vec![("name", s("offset")), ("options", obj(vec![("offset", match o.field("offset") { Some(x) => v_of(x), None => arr(vec![n(0.0), n(0.0)]) })]))]),
                obj(vec![("name", s("flip")), ("enabled", V::Bool(!matches!(flip, Some(J::Bool(false))))), ("options", options(flip))]),
                obj(vec![("name", s("preventOverflow")), ("enabled", V::Bool(!matches!(prevent, Some(J::Bool(false))))), ("options", options(prevent))]),
            ];
            if let Some(ar) = arrow { mods.push(obj(vec![("name", s("arrow")), ("options", obj(vec![("element", boxed(0.0, 0.0, num(ar.field("width")), num(ar.field("height")))), ("padding", n(num(ar.field("padding"))))]))])); }
            let placement = match a.field("placement") { Some(J::Str(p)) => p.clone(), _ => "bottom".into() };
            let inst = call("@popperjs/core.createPopper", &[boxed(f(rf, 0), f(rf, 1), f(rf, 2), f(rf, 3)), boxed(0.0, 0.0, f(pp, 0), f(pp, 1)), obj(vec![("placement", s(&placement)), ("strategy", s("absolute")), ("modifiers", arr(mods))])]);
            let st = get(&inst, "state");
            let (data, hide) = (get(&st, "modifiersData"), get(&get(&st, "modifiersData"), "hide"));
            let offs = get(&data, "popperOffsets");
            let mut got = vec![("placement".to_string(), field(&st, "placement")), ("x".into(), field(&offs, "x")), ("y".into(), field(&offs, "y")),
                ("referenceHidden".into(), J::Bool(truthy(&get(&hide, "isReferenceHidden")))), ("escaped".into(), J::Bool(truthy(&get(&hide, "hasPopperEscaped"))))];
            if answer.field("arrow").is_some() {
                let ad = get(&data, "arrow");
                let off = match get(&ad, "x") { V::Num(x) => x, _ => match get(&ad, "y") { V::Num(y) => y, _ => f64::NAN } };
                got.push(("arrow".into(), J::Arr(vec![J::Num(off), field(&ad, "centerOffset")])));
            }
            run += 1;
            let close = |g: &J, w: &J| match (g, w) { (J::Num(a), J::Num(b)) => (a - b).abs() < 1e-6, (J::Arr(a), J::Arr(b)) => a.len() == b.len() && a.iter().zip(b).all(|(x, y)| matches!((x, y), (J::Num(p), J::Num(q)) if (p - q).abs() < 1e-6)), _ => text(g) == text(w) };
            let bad: Vec<String> = got.iter().filter(|(k, g)| answer.field(k).map_or(true, |w| !close(g, w))).map(|(k, g)| format!("{k} got {} want {}", text(g), answer.field(k).map(text).unwrap_or_default())).collect();
            if !bad.is_empty() { wrong.push(format!("{}: {}", text(case.field("id").unwrap()), bad.join(", "))); }
        }
        assert!(run >= 1200, "only {run} cases ran");
        assert!(wrong.is_empty(), "{} of {run} wrong:\n{}", wrong.len(), wrong.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
    }
}
