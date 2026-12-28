// The ports of a translated library, filled by our Rust adapters: "<library>.<name>" goes to that library's adapter.
// A port no adapter fills answers a TypeError naming it (a gap at run time, never a silent undefined).
// the generated façade (adapters/facade, rust-js/facade-files.mjs) Immutable's collections are kept in
pub mod facade;
pub mod immutable;
pub mod js;
// which values a rendered subtree read (rt::read and Immutable get/getIn/has), so a subtree whose reads still hold is reused
pub mod reads;
// styling and popups: Emotion, stylis, dom-helpers, Popper (styling.rs) over pure cores held to the originals' answers
pub mod styling;
pub mod css;
pub mod style;
pub mod sheet;
pub mod popper;
pub mod transition;
#[cfg(feature = "ui-native")]
pub mod react;
// CodeMirror 6, answered by the code editor crate (rust/egui-code-editor) and drawn with egui (adapters/codemirror.rs)
#[cfg(feature = "code-editor")]
pub mod codemirror;
#[cfg(feature = "ui-egui")]
pub mod egui;
// when to render the mounted tree again and when a drag delivers a move, compiled from rust-js/interaction.bpmn
pub mod interaction;
// computed styles, popup places and transition amounts as egui values (for egui.rs to draw with)
#[cfg(feature = "ui-egui")]
pub mod egui_style;
// the Material generation egui draws with (--material): 3 = egui-material3 (adapters/material.rs); plain = egui's own
// widgets. A Material 2 module built on Material UI's own Rust translation can sit beside it as another feature.
#[cfg(feature = "material3")]
pub mod material;
// the Material UI icons' own shapes (written from @mui/icons-material by rust-js/mui-icons.mjs)
#[cfg(feature = "material3")]
pub mod mui_icons;
// Material UI's behaviour facts from the generated mapping (rust-js/mui-facts.mjs)
#[cfg(feature = "material3")]
pub mod mui_facts;
#[cfg(feature = "ui-egui")]
pub mod design {
    #[cfg(feature = "material3")]
    pub use super::material::{draw, setup, role_color, theme_roles, weight_font, paint_mui_icon};
    #[cfg(not(feature = "material3"))]
    pub fn setup(_: &::egui::Context) {}
    /// plain egui has no colour roles: a palette name keeps the token set's own colour
    #[cfg(not(feature = "material3"))]
    pub fn role_color(_: &str) -> Option<::egui::Color32> { None }
    /// plain egui has one weight: the proportional font at `size`
    #[cfg(not(feature = "material3"))]
    pub fn weight_font(_: &::egui::Context, size: f32, _: u16) -> ::egui::FontId { ::egui::FontId::proportional(size) }
    /// plain egui paints with no Material colour roles
    #[cfg(not(feature = "material3"))]
    pub fn theme_roles(_: &::egui::Context) -> Vec<(&'static str, String)> { vec![] }
    /// plain egui has no icon set: a 24-point icon is painted as its symbol's name would be, as nothing
    #[cfg(not(feature = "material3"))]
    pub fn paint_mui_icon(_: &::egui::Painter, _: ::egui::Rect, _: &str, _: &str, _: ::egui::Color32) {}
    /// no design system's widgets: every part draws as plain egui
    #[cfg(not(feature = "material3"))]
    pub fn draw(_: &mut ::egui::Ui, _: &str, _: &[(String, crate::rt::V)], _: &[crate::adapters::react::Node], _: &str) -> Option<Result<Option<::egui::Response>, crate::rt::V>> { None }
}
// Bootstrap's look: ds-bootstrap renders plain HTML with Bootstrap class names, drawn here with Bootstrap's own
// values (bootstrap_table.rs, read from its CSS)
#[cfg(feature = "ui-egui")]
pub mod bootstrap;
#[cfg(feature = "ui-egui")]
pub mod bootstrap_table;
#[cfg(feature = "ui-native")]
pub mod mui;
#[cfg(feature = "ui-native")]
pub mod mui_table;
pub mod imm_for_in;
#[cfg(feature = "ui-native")]
pub mod dnd;
#[cfg(feature = "ui-egui")]
pub mod dnd_egui;
// React's events raised in the egui shell (capture, target, bubble; stopPropagation, preventDefault) from events.json
#[cfg(feature = "ui-egui")]
pub mod events;
#[cfg(feature = "ui-egui")]
pub mod events_table;
// overlays' shared rules (placement, Escape and outside press, focus back, modal hides the page)
#[cfg(feature = "ui-egui")]
pub mod overlay;
#[cfg(feature = "ui-native")]
pub mod dates;
#[cfg(feature = "ui-native")]
pub mod date_locales;
#[cfg(feature = "ui-native")]
pub mod pickers;
#[cfg(feature = "ui-native")]
pub mod color;
#[cfg(feature = "ui-egui")]
pub mod widgets_egui;
use crate::rt::*;
use std::rc::Rc;

/// a loop's own ports (for...of and spread: js.items, js.iterator, js.next), called straight by the written code
/// instead of looked up by name among every port: the same answers and errors as port("js.<name>", ...)
/// the items of [...x] spread straight into a call's arguments (the writer's spread-once rule): a list's own items, read
/// where they are; anything else as for...of would visit it
pub fn items_vec(args: &[V], text: &str) -> Result<Vec<V>, V> {
    if let Some(V::Arr(xs)) = args.first() { return Ok(xs.borrow().clone()); }
    Ok(crate::rt::spread(&loop_port("items", args, text)?))
}
/// <lib>.<method> for a method the library's adapter declares (the writer calls these straight): on the library's own
/// value, its method; on anything else (a record's field of that name, a plain value), the port as before
pub fn lib_method(id: &str, args: &[V], text: &str) -> R {
    if let (Some(name), Some(recv)) = (id.strip_prefix("immutable."), args.first()) {
        if !crate::rt::reads_tracked() && immutable::as_coll(recv).map_or(false, |c| c.kind != immutable::Kind::Record) { return immutable::method(recv, name, &args[1..], text); }
    }
    port(id, args, text)
}
/// for (x of v): a list walked where it is, by place, so items added during the loop are visited (as JavaScript's
/// array iterator does); anything else asked for its next value each time round, through its own iterator
pub struct ForOf { list: Option<(std::rc::Rc<std::cell::RefCell<Vec<V>>>, usize)>, it: V }
impl ForOf {
    pub fn next_value(&mut self) -> Result<Option<V>, V> {
        if let Some((xs, i)) = &mut self.list { let x = xs.borrow().get(*i).cloned(); *i += 1; return Ok(x); }
        let step = loop_port("next", &[self.it.clone()], "")?;
        if crate::rt::truthy(&crate::rt::member_lit(&step, "done")?) { Ok(None) } else { Ok(Some(crate::rt::member_lit(&step, "value")?)) }
    }
}
pub fn for_of(args: &[V], text: &str) -> Result<ForOf, V> {
    if let Some(V::Arr(xs)) = args.first() { return Ok(ForOf { list: Some((xs.clone(), 0)), it: V::Undef }); }
    Ok(ForOf { list: None, it: loop_port("iterator", args, text)? })
}
pub fn loop_port(name: &str, args: &[V], text: &str) -> R {
    match js::port_globals(name, args) { Some(r) => not_iterable_named(name, r, text), None => port(&format!("js.{}", name), args, text) }
}
fn not_iterable_named(rest: &str, r: R, text: &str) -> R {
    // iterating a value that can't be iterated (for...of, spread): the original names the source
    // ("itemsToValidate is not iterable"), as run.mjs's hostCall does
    if (rest == "items" || rest == "iterator") && !text.is_empty() {
        if let Err(e) = &r { let m = crate::rt::to_str(&crate::rt::property(e, &s("message")).unwrap_or(V::Undef)).unwrap_or_default();
            if m.ends_with(" is not iterable") || m.ends_with(" is not iterable (cannot read property Symbol(Symbol.iterator))") { return Err(type_error(&format!("{} is not iterable", text))); } }
    }
    r
}
pub fn port(id: &str, args: &[V], text: &str) -> R {
    if let Some(rest) = id.strip_prefix("js.") {
        if let Some(r) = js::port(rest, args) {
            // iterating a value that can't be iterated (for...of, spread): the original names the source
            // ("itemsToValidate is not iterable"), as run.mjs's hostCall does
            if (rest == "items" || rest == "iterator") && !text.is_empty() {
                if let Err(e) = &r { let m = crate::rt::to_str(&crate::rt::property(e, &s("message")).unwrap_or(V::Undef)).unwrap_or_default();
                    if m.ends_with(" is not iterable") || m.ends_with(" is not iterable (cannot read property Symbol(Symbol.iterator))") { return Err(type_error(&format!("{} is not iterable", text))); } }
            }
            return r;
        }
        // a member or method port of JavaScript's globals (url.origin, re.exec(t), map.get(k) ...): receiver first
        let recv = arg(args, 0);
        if let Some(kind) = JS_MEMBERS.iter().find(|m| **m == rest) { return crate::rt::member(&recv, &V::Str(crate::rt::key_text(kind))); }
        if JS_METHODS.contains(&rest) { return method_call(&recv, &V::Str(crate::rt::key_text(rest)), &args[1.min(args.len())..], false, false, text); }
    }
    if let Some(name) = id.strip_prefix("immutable.") {
        // the library's function used as a value (xs.every(is), const { Map } = Immutable): calls its port
        if let Some(f) = name.strip_prefix("value.") { let pid = format!("immutable.{}", f); return Ok(native(move |args| port(&pid, args, ""))); }
        use immutable as im;
        use immutable::Kind;
        let a = |i| arg(args, i);
        match name {
            "List" => return im::make(Kind::List, args),
            "Map" => return im::make(Kind::Map, args),
            "OrderedMap" => return im::make(Kind::OrderedMap, args),
            "Set" => return im::make(Kind::Set, args),
            "OrderedSet" => return im::make(Kind::OrderedSet, args),
            "Seq" => return im::make_seq(args),
            "fromJS" => return Ok(im::from_js(&a(0))),
            "List.isList" => return Ok(V::Bool(im::is_list(&a(0)))),
            "Map.isMap" => return Ok(V::Bool(im::is_map(&a(0)))),
            "OrderedMap.isOrderedMap" => return Ok(V::Bool(im::is_ordered_map(&a(0)))),
            "Set.isSet" => return Ok(V::Bool(im::is_set(&a(0)))),
            "OrderedSet.isOrderedSet" => return Ok(V::Bool(im::kind_of(&a(0)) == Some(Kind::OrderedSet))),
            "Record.isRecord" => return Ok(V::Bool(im::is_record(&a(0)))),
            "Record" => return im::make_record_type(&a(0), &a(1)),
            // the name a record type was given (its records'), "Record" when none
            "Record.getDescriptiveName" => return Ok(s(match (im::as_coll(&a(0)), im::record_type_of(&a(0))) { (Some(c), _) if c.kind == Kind::Record => c.name.clone(), (_, Some(rt)) => rt.name.clone(), _ => "Record".to_string() }.as_str())),
            "Seq.isSeq" => return Ok(V::Bool(im::is_seq(&a(0)))),
            "isImmutable" | "isCollection" => return Ok(V::Bool(im::is_imm(&a(0)))),
            "isKeyed" => return Ok(V::Bool(im::kind_of(&a(0)).map(|k| k.keyed()).unwrap_or(false))),
            "isIndexed" => return Ok(V::Bool(im::kind_of(&a(0)).map(|k| k.indexed()).unwrap_or(false))),
            "is" => return Ok(V::Bool(im::is(&a(0), &a(1)))),
            // x instanceof Map ...: a kind made by that factory (an OrderedMap is a Map, an OrderedSet a Set, every Seq a Seq)
            "instanceof.List" => return Ok(V::Bool(im::is_list(&a(0)))),
            "instanceof.Map" => return Ok(V::Bool(im::is_map(&a(0)))),
            "instanceof.OrderedMap" => return Ok(V::Bool(im::is_ordered_map(&a(0)))),
            "instanceof.Set" => return Ok(V::Bool(im::is_set(&a(0)))),
            "instanceof.OrderedSet" => return Ok(V::Bool(im::kind_of(&a(0)) == Some(Kind::OrderedSet))),
            "instanceof.Seq" => return Ok(V::Bool(im::is_seq(&a(0)))),
            "instanceof.Record" => return Ok(V::Bool(im::is_record(&a(0)))),
            "instanceof.Stack" => return Ok(V::Bool(false)),
            _ => {}
        }
        let recv = a(0);
        let rest = &args[1.min(args.len())..];
        if im::is_imm(&recv) {
            // the items for...of visits (the reader's "<lib>.items" port), never a member of that name
            if name == "items" { return Ok(arr(im::items(&recv).unwrap_or_default())); }
            // size, a record's field, or a name no method has: a member; a method is called straight (reading it as a
            // member first would make a bound function only to drop it)
            if name == "size" || !im::METHODS.contains(&name) || im::as_coll(&recv).map_or(false, |c| c.kind == im::Kind::Record) {
                if let Some(m) = im::member(&recv, name) { if !matches!(m, Ok(V::Func(_))) { return m; } }
            }
            return im::method(&recv, name, rest, text);
        }
        // a member or method port reached on a plain value (a library port the reader saw on an array, ...)
        return match name {
            "size" => crate::rt::member(&recv, &s("size")),
            "items" => match js::iterate(&recv)? { Some(xs) => Ok(arr(xs)), None => Err(type_error(&format!("{} is not iterable", if text.is_empty() { "value" } else { text }))) },
            _ => method_call(&recv, &V::Str(crate::rt::key_text(name)), rest, false, false, text),
        };
    }
    // CodeMirror and @lezer/highlight (adapters/codemirror.rs)
    #[cfg(feature = "code-editor")]
    if let Some(r) = codemirror::port(id, args) { return r; }
    // Emotion, stylis, dom-helpers and Popper, answered in Rust (adapters/styling.rs)
    if let Some(r) = styling::port(id, args) { return r; }
    // drawing without a JavaScript host: the framework and react ports answered here (adapters/react.rs)
    #[cfg(feature = "ui-native")]
    if let Some(r) = react::port(id, args) { return r; }
    // Material UI's components as host elements egui draws (adapters/mui.rs, its table adapters/mui.json)
    #[cfg(feature = "ui-native")]
    if let Some(r) = mui::port(id, args) { return r; }
    // react-dnd's hooks and monitors over a drag and drop manager in Rust (adapters/dnd.rs; egui: dnd_egui.rs)
    #[cfg(feature = "ui-native")]
    if let Some(r) = dnd::port(id, args) { return r; }
    // Luxon and Material UI's date pickers over the Rust date engine (adapters/dates.rs, pickers.rs)
    #[cfg(feature = "ui-native")]
    if let Some(r) = dates::port(id, args) { return r; }
    #[cfg(feature = "ui-native")]
    if let Some(r) = pickers::port(id, args) { return r; }
    #[cfg(feature = "ui-native")]
    if let Some(r) = color::port(id, args) { return r; }
    // a library no Rust adapter fills (framework, react ...): the host's own adapter answers the port (in a JavaScript host,
    // the JavaScript rebuild's adapters; a host without it answers the TypeError naming the port)
    let mut a = vec![s(id)]; a.extend(args.iter().cloned());
    crate::bridge::host_global("port", &a)
}
/// JavaScript members and methods the reader writes as js.<name> ports on a receiver (convert/src/adapters/js-globals.mjs)
const JS_MEMBERS: &[&str] = &["origin", "pathname", "href", "search", "hash", "host", "hostname", "protocol", "size", "message", "name"];
const JS_METHODS: &[&str] = &["get", "set", "has", "delete", "add", "toString", "test", "exec", "keys", "values", "entries", "forEach", "clear"];

pub fn host_member(h: &Rc<dyn Host>, name: &str) -> R {
    #[cfg(feature = "code-editor")]
    if let Some(r) = codemirror::host_member(h, name) { return r; }
    let v = V::Host(h.clone());
    if let Some(r) = js::member_of(&v, name) { return r; }
    immutable::member(&v, name).unwrap_or(Ok(V::Undef))
}
pub fn host_method(v: &V, name: &str, args: &[V], text: &str) -> R {
    if immutable::is_imm(v) { return immutable::method(v, name, args, text); }
    #[cfg(feature = "code-editor")]
    if let Some(r) = codemirror::host_method(v, name) { return r; }
    if let Some(r) = js::method_of(v, name, args, text) { return r; }
    Err(type_error(&format!("{} is not a function", if text.is_empty() { name } else { text })))
}
pub fn host_put(v: &V, k: &str, x: V) -> Result<(), V> {
    if let Some(r) = js::js_ref_of(v) { let mut a = vec![n(r as f64), s(k), x]; let _ = &mut a; return crate::bridge::host_global("__ref.set", &a).map(|_| ()); }
    if immutable::is_record(v) { return Err(error("Error", "Cannot set on an immutable record.")); }
    Err(type_error(&format!("Cannot assign to read only property '{}' of object", k)))
}
pub fn host_text(h: &Rc<dyn Host>) -> Result<String, V> {
    if let Some(b) = h.as_any().downcast_ref::<js::BigIntV>() { return Ok(js::bigint_text(&b.0)); }
    if h.as_any().downcast_ref::<js::SymbolV>().is_some() { return Err(type_error("Cannot convert a Symbol value to a string")); }
    #[cfg(feature = "code-editor")]
    if let Some(t) = codemirror::host_text(h) { return Ok(t); }
    let v = V::Host(h.clone());
    if let Some(t) = js::text_of(&v) { return Ok(t); }
    immutable::text(&v).unwrap_or(Ok("[object Object]".into()))
}

/// React's createElement with literal prop keys, written by the writer when the props are an object literal:
/// in Rust's own React (ui-native) the element is made straight from the pairs; otherwise the props object is built
/// and the element goes through the port as before
pub fn element(ty: V, lit: &[(&'static str, V)], kids: &[V], text: &str) -> R {
    #[cfg(feature = "ui-native")]
    { let _ = text; return react::element_lit(ty, lit, kids); }
    #[cfg(not(feature = "ui-native"))]
    {
        let props = obj(lit.iter().map(|(k, v)| (*k, v.clone())).collect());
        let mut args = Vec::with_capacity(2 + kids.len());
        args.push(ty); args.push(props); args.extend_from_slice(kids);
        port("react.createElement", &args, text)
    }
}
