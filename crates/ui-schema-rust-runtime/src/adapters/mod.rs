// The ports of a translated library, filled by our Rust adapters: "<library>.<name>" goes to that library's adapter.
// A port no adapter fills answers a TypeError naming it (a gap at run time, never a silent undefined).
// the generated façade (adapters/facade, rust-js/facade-files.mjs) Immutable's collections are kept in
pub mod facade;
pub mod immutable;
pub mod js;
pub mod standard;
// load-later parts: data fetched on first use and kept (AI models, languages, icon sets); fetch on the web is the "later" feature
pub mod later;
// which values a rendered subtree read (rt::read and Immutable get/getIn/has), so a subtree whose reads still hold is reused
pub mod reads;
// places in a component tree as ids, made once and shared (react.rs)
pub mod place;
// styling and popups: Emotion, stylis, dom-helpers, Popper (styling.rs) over pure cores held to the originals' answers
pub mod styling;
pub mod css;
pub mod style;
pub mod sheet;
pub mod popper;
pub mod transition;
// the page layer: a DOM library's page (elements, styles, layout, events) answered in Rust (page.rs, page_css.rs, page_dom.rs)
#[cfg(feature = "ui-page")]
pub mod page;
#[cfg(feature = "ui-page")]
pub mod page_css;
// style sheets read once per text, and the ones compiled at translation time (page_sheets_known.rs, written per crate)
// page changes the translator can see, as direct calls (generic path when the receiver is not a plain page node)
pub mod page_direct;
#[cfg(feature = "ui-page")]
pub mod page_sheets;
#[cfg(feature = "ui-page")]
pub mod page_sheets_known;
#[cfg(feature = "ui-page")]
pub mod page_dom;
#[cfg(feature = "ui-page")]
pub mod page_input;
// editing text in form controls (typing, selection, clipboard, input methods, a click's activation)
#[cfg(feature = "ui-page")]
pub mod page_edit;
// the page's accessibility tree (roles, names, states) for the platform's screen readers
#[cfg(feature = "ui-page")]
pub mod page_ax;
#[cfg(all(feature = "ui-page", feature = "ui-egui"))]
pub mod page_egui;
#[cfg(all(feature = "ui-page", feature = "ui-egui"))]
pub mod page_windows;
#[cfg(feature = "ui-native")]
pub mod react;
// CodeMirror 6, answered by the code editor crate (rust/egui-code-editor) and drawn with egui (adapters/codemirror.rs)
#[cfg(feature = "code-editor")]
pub mod codemirror;
#[cfg(feature = "ui-egui")]
pub mod egui;
// in a browser, real page elements over egui's canvas: text fields the keyboard, dictation and screen readers use,
// words that can be selected and copied, two-finger zoom (web_page.rs; does nothing outside wasm32)
#[cfg(feature = "ui-egui")]
pub mod web_page;
// React state cells kept in egui's Memory by the Id of their place (the react-egui pair's state slice)
#[cfg(feature = "ui-egui")]
pub mod state_egui;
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
    pub fn setup(_: &::egui::Context) -> bool { false }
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
// one drag-on-a-tree engine for every shell (tree-drag.bpmn, drop-zone.dmn): react-dnd's manager and the page layer's HTML drag drive it
#[cfg(any(feature = "ui-native", feature = "ui-page"))]
pub mod tree_drag;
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
// the language table (CLDR names, weeks, patterns) and the language's Date and Intl over it
pub mod date_locales;
pub mod intl;
#[cfg(feature = "ui-native")]
pub mod pickers;
#[cfg(feature = "ui-native")]
pub mod color;
#[cfg(feature = "ui-egui")]
pub mod widgets_egui;
use crate::rt::*;
use std::rc::Rc;

/// abstract concepts as egui answers them (the library-map concept hub's egui@0.37.0 calls: state.cell, state.read ...):
/// answered by adapters/react.rs when the build draws without a JavaScript host; with a host, handed to it under the
/// source framework's port, as before
macro_rules! lowered {
    ($($f:ident => $port:literal, $text:literal;)*) => {$(
        pub fn $f(args: &[V]) -> R {
            #[cfg(feature = "ui-native")]
            { return react::$f(args); }
            #[allow(unreachable_code)]
            port($port, args, $text)
        }
    )*};
}
lowered! {
    state_cell => "react.useState", "React.useState";
    context_read => "react.useContext", "React.useContext";
    derived => "react.useMemo", "React.useMemo";
    derived_fn => "react.useCallback", "React.useCallback";
    ref_cell => "react.useRef", "React.useRef";
    effect => "react.useEffect", "React.useEffect";
    layout_effect => "react.useLayoutEffect", "React.useLayoutEffect";
    reducer_cell => "react.useReducer", "React.useReducer";
    state_id => "react.useId", "React.useId";
    context_new => "react.createContext", "React.createContext";
    reuse => "react.memo", "React.memo";
    group => "react.value.Fragment", "React.Fragment";
    imperative_handle => "react.useImperativeHandle", "React.useImperativeHandle";
    forward_ref => "react.forwardRef", "React.forwardRef";
    portal => "react-dom.createPortal", "ReactDOM.createPortal";
    strict => "react.value.StrictMode", "React.StrictMode";
    activity => "react.value.Activity", "React.Activity";
    framework_version => "react.value.version", "React.version";
    debug_label => "react.useDebugValue", "React.useDebugValue";
}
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
/// Immutable's kind tests with the value lent (the writer's direct calls; the same answers as the ports)
pub fn is_map_of(v: &V) -> R { Ok(V::Bool(immutable::is_map(v))) }
pub fn is_list_of(v: &V) -> R { Ok(V::Bool(immutable::is_list(v))) }
pub fn is_record_of(v: &V) -> R { Ok(V::Bool(immutable::is_record(v))) }
/// c.get(k) and c.has(k) with the collection and key lent: read in place when lib_method would read the collection
/// itself (not a Record, reads not tracked), else lib_method as written
pub fn im_get(c: &V, k: &V, text: &str) -> R {
    if !crate::rt::reads_tracked() && !crate::adapters::reads::active() && immutable::coll_ready(c).map_or(false, |x| x.kind != immutable::Kind::Record) { return Ok(immutable::get(c, k, &V::Undef).unwrap_or(V::Undef)); }
    // a JavaScript Map at a library get/has site answers by its own key index, without the name lookup
    if !crate::rt::reads_tracked() { if let Some(m) = js::as_map(c) { return Ok(js::map_get(m, k)); } }
    lib_method("immutable.get", &[c.clone(), k.clone()], text)
}
pub fn im_has(c: &V, k: &V, text: &str) -> R {
    if !crate::rt::reads_tracked() && !crate::adapters::reads::active() && immutable::coll_ready(c).map_or(false, |x| x.kind != immutable::Kind::Record) { return Ok(V::Bool(immutable::has(c, k))); }
    // a JavaScript Map at a library get/has site answers by its own key index, without the name lookup
    if !crate::rt::reads_tracked() { if let Some(m) = js::as_map(c) { return Ok(js::map_has(m, k)); } }
    lib_method("immutable.has", &[c.clone(), k.clone()], text)
}
/// map.get / map.has by a key written in the code, with the key's slot (rt::key_slot): answered from the map's
/// prepared form when it has one, the general way otherwise
#[inline]
pub fn im_get_slot(c: &V, slot: u8, k: &V, text: &str) -> R {
    if let Some(x) = immutable::slot_prepared(c, slot) { if !crate::rt::reads_tracked() && !crate::adapters::reads::active() { return Ok(x.cloned().unwrap_or(V::Undef)); } }
    if !crate::rt::reads_tracked() && !crate::adapters::reads::active() { if let Some(x) = immutable::coll_ready(c).and_then(|c| immutable::slot_get(c, slot)) { return Ok(x.cloned().unwrap_or(V::Undef)); } }
    im_get(c, k, text)
}
#[inline]
pub fn im_has_slot(c: &V, slot: u8, k: &V, text: &str) -> R {
    if let Some(x) = immutable::slot_prepared(c, slot) { if !crate::rt::reads_tracked() && !crate::adapters::reads::active() { return Ok(V::Bool(x.is_some())); } }
    if !crate::rt::reads_tracked() && !crate::adapters::reads::active() { if let Some(x) = immutable::coll_ready(c).and_then(|c| immutable::slot_get(c, slot)) { return Ok(V::Bool(x.is_some())); } }
    im_has(c, k, text)
}
/// x.get("k") / x.has("k") with the key written in the code, on a value whose kind the code doesn't know (keySlots): a
/// data-library collection (not a record) that keeps its prepared form answers from the key's slot; any other value
/// takes the method call as written
#[inline]
pub fn written_key(has: bool, c: &V, slot: u8, k: &V, text: &str) -> R {
    if let Some(x) = immutable::slot_prepared(c, slot) { if !crate::rt::reads_tracked() && !crate::adapters::reads::active() { return Ok(if has { V::Bool(x.is_some()) } else { x.cloned().unwrap_or(V::Undef) }); } }
    if !crate::rt::reads_tracked() && !crate::adapters::reads::active() {
        if let Some(x) = immutable::coll_ready(c).filter(|x| x.kind != immutable::Kind::Record).and_then(|c| immutable::slot_get(c, slot)) {
            return Ok(if has { V::Bool(x.is_some()) } else { x.cloned().unwrap_or(V::Undef) });
        }
    }
    crate::rt::method_call(c, &(if has { crate::lit!("has") } else { crate::lit!("get") }), std::slice::from_ref(k), false, false, text)
}
pub fn lib_method(id: &str, args: &[V], text: &str) -> R {
    if let (Some(name), Some(recv)) = (id.strip_prefix("immutable."), args.first()) {
        if !crate::rt::reads_tracked() && immutable::kind_of(recv).map_or(false, |k| k != immutable::Kind::Record) { return immutable::method(recv, name, &args[1..], text); }
        // the library's method name on a value that is not the library's: a module that imports the library writes
        // arr.push(x) and new Map().get(k) as its ports, so an array or a JavaScript host value (Map, Set ...) calls
        // its own method straight, not through the port's name lookup
        if !crate::rt::reads_tracked() {
            if let V::Arr(_) = recv { return crate::rt::array_method(recv, name, &args[1..], text); }
            // m.set(k, v) on a JavaScript Map: in place, without the name lookup
            if name == "set" && args.len() == 3 { if let Some(m) = js::as_map(recv) { js::map_set(m, &args[1], &args[2]); return Ok(recv.clone()); } }
            if let V::Host(_) = recv { if immutable::kind_of(recv).is_none() { if let Some(r) = js::method_of(recv, name, &args[1..], text) { return r; } } }
        }
    }
    port(id, args, text)
}
/// for (x of v): a list walked where it is, by place, so items added during the loop are visited (as JavaScript's
/// array iterator does); anything else asked for its next value each time round, through its own iterator
pub struct ForOf { list: Option<(std::rc::Rc<crate::rt::Marked<Vec<V>>>, usize)>, it: V }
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
/// a list spread into a list literal ([...a, x], read by concat_then): a list is handed back as itself (the join copies
/// its items as it reads them, so no copy of its own is made first); anything else iterable is copied as loop_port does
pub fn spread_src(args: &[V], text: &str) -> R { if let [V::Arr(_)] = args { return Ok(args[0].clone()); } loop_port("items", args, text) }
pub fn loop_port(name: &str, args: &[V], text: &str) -> R {
    // [...list]: an array's items copied as they stand, before the name is looked up among the globals' ports
    if let [V::Arr(xs)] = args { if name == "items" { return Ok(crate::rt::arr(xs.borrow().clone())); } }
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
/// a styling library's port (Emotion, stylis, dom-helpers, Popper) as the writer names it in translated code: answered by
/// adapters/styling.rs, so only a build whose code names one keeps those adapters
pub fn styling_port(id: &str, args: &[V], text: &str) -> R {
    if let Some(r) = styling::port(id, args) { return r; }
    port(id, args, text)
}
/// a react-dnd port as the writer names it (dnd.rs LIBRARIES): only a build whose code names one keeps the dnd adapters
pub fn dnd_port(id: &str, args: &[V], text: &str) -> R {
    #[cfg(feature = "ui-native")]
    if let Some(r) = dnd::port(id, args) { return r; }
    port(id, args, text)
}
/// a colour picker library's port as the writer names it (color.rs LIBRARIES): only a build whose code names one keeps
/// the colour adapters
pub fn color_port(id: &str, args: &[V], text: &str) -> R {
    #[cfg(feature = "ui-native")]
    if let Some(r) = color::port(id, args) { return r; }
    port(id, args, text)
}
pub fn port(id: &str, args: &[V], text: &str) -> R {
    // the page's globals (document, window, getComputedStyle, ResizeObserver ...) when the page layer is built in
    #[cfg(feature = "ui-page")]
    if let Some(r) = page_dom::port(id, args) { return r; }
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
            "Record.getDescriptiveName" => return Ok(s(match (im::coll_raw(&a(0)), im::record_type_of(&a(0))) { (Some(c), _) if c.kind == Kind::Record => c.name.clone(), (_, Some(rt)) => rt.name.clone(), _ => "Record".to_string() }.as_str())),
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
            if name == "size" || !im::METHODS.contains(&name) || im::is_record(&recv) {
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
    // a library the pipeline translated with the package (a dependency decided "convert", package/library-ports.mjs): the
    // model lists its exports by port id; it answers before any hand-written adapter of the same library
    // (a function that reads this takes it as its first argument: called as a plain function, this is undefined)
    if let Some((f, ps)) = crate::model::process(id) { return if ps.first() == Some(&"this") { f(&[], &[&[V::Undef][..], args].concat()) } else { f(&[], args) }; }
    // a translated library's class (luxon's DateTime): the class itself, or a static read or called on it (DateTime.fromMillis)
    if let Some((cid, m)) = crate::model::library_class(id) {
        let c = crate::rt::class_value_of(&s(cid));
        if m.is_empty() { return Ok(c); }
        return match crate::rt::member(&c, &s(m))? { V::Func(_) => method_call(&c, &s(m), args, false, false, text), v => Ok(v) };
    }
    // CodeMirror and @lezer/highlight (adapters/codemirror.rs)
    #[cfg(feature = "code-editor")]
    if let Some(r) = codemirror::port(id, args) { return r; }
    // Emotion, stylis, dom-helpers and Popper, answered in Rust (adapters/styling.rs). Translated code names these
    // through styling_port; a host or test asking by name reaches them here (the "by-name" feature), so a build
    // without it leaves the styling adapters out unless some crate names one.
    #[cfg(feature = "by-name")]
    if let Some(r) = styling::port(id, args) { return r; }
    // drawing without a JavaScript host: the framework and react ports answered here (adapters/react.rs)
    #[cfg(feature = "ui-native")]
    if let Some(r) = react::port(id, args) { return r; }
    // Material UI's components as host elements egui draws (adapters/mui.rs, its table adapters/mui.json)
    #[cfg(feature = "ui-native")]
    if let Some(r) = mui::port(id, args) { return r; }
    // react-dnd's hooks and monitors over a drag and drop manager in Rust (adapters/dnd.rs; egui: dnd_egui.rs)
    // (dnd and colour by name only with "by-name": translated code names them through dnd_port and color_port, so an
    // app whose code names none leaves them out)
    #[cfg(all(feature = "ui-native", feature = "by-name"))]
    if let Some(r) = dnd::port(id, args) { return r; }
    // Material UI's date pickers drawn (pickers.rs; their adapter and its date library come translated: --libraries)
    #[cfg(feature = "ui-native")]
    if let Some(r) = pickers::port(id, args) { return r; }
    #[cfg(all(feature = "ui-native", feature = "by-name"))]
    if let Some(r) = color::port(id, args) { return r; }
    // a library no Rust adapter fills (framework, react ...): the host's own adapter answers the port (in a JavaScript host,
    // the JavaScript rebuild's adapters; a host without it answers the TypeError naming the port)
    let mut a = vec![s(id)]; a.extend(args.iter().cloned());
    crate::bridge::host_global("port", &a)
}
/// JavaScript members and methods the reader writes as js.<name> ports on a receiver (convert/src/adapters/js-globals.mjs)
const JS_MEMBERS: &[&str] = &["origin", "pathname", "href", "search", "hash", "host", "hostname", "protocol", "size", "message", "name"];
const JS_METHODS: &[&str] = &["get", "set", "has", "delete", "add", "toString", "test", "exec", "keys", "values", "entries", "forEach", "clear", "getTime", "valueOf"];

/// a host value an adapter hands to another engine live (by number, read and called through a stand-in): its class name
pub fn live_kind(v: &V) -> Option<String> {
    #[cfg(feature = "ui-page")]
    if let Some(k) = page_dom::live_kind(v) { return Some(k); }
    let _ = v;
    None
}
/// a live class and the classes it extends, most specific first (a host makes them real classes, so instanceof holds)
pub fn live_chain(name: &str) -> Vec<String> {
    #[cfg(feature = "ui-page")]
    { return page_dom::class_chain(name); }
    #[allow(unreachable_code)]
    { vec![name.to_string()] }
}
/// the class name of an adapter's constructor (the page window's MouseEvent ...), handed to a host as a real class
pub fn live_ctor(v: &V) -> Option<String> {
    #[cfg(feature = "ui-page")]
    if let Some(k) = page_dom::ctor_name(v) { return Some(k); }
    let _ = v;
    None
}
/// Object.defineProperty(value, k, {get, set}) / delete value[k] / Class.prototype[k] = x on an adapter's live values,
/// honoured by every caller (None: not an adapter's value)
pub fn live_define(v: &V, k: &str, get: V, set: V) -> Option<()> {
    #[cfg(feature = "ui-page")]
    if page_dom::define_accessor(v, k, get.clone(), set.clone()) { return Some(()); }
    let _ = (v, k, get, set);
    None
}
/// Object.defineProperty(value, k, {value}) on an adapter's live value: an own value that shadows the built-in member
pub fn live_define_value(v: &V, k: &str, x: V) -> Option<()> {
    #[cfg(feature = "ui-page")]
    if page_dom::define_value(v, k, x.clone()) { return Some(()); }
    let _ = (v, k, x);
    None
}
/// whether something put its own value or accessor for k on an adapter's live value
/// read a live DOM list afresh
pub fn refresh_list(v: &V) {
    #[cfg(feature = "ui-page")]
    page_dom::refresh_list(v);
    #[cfg(not(feature = "ui-page"))]
    let _ = v;
}
/// whether a list is one an adapter made as a DOM list (it has item(i))
pub fn is_node_list(v: &V) -> bool {
    #[cfg(feature = "ui-page")]
    { return page_dom::is_collection(v); }
    #[allow(unreachable_code)]
    { let _ = v; false }
}
pub fn live_has_own(v: &V, k: &str) -> bool {
    #[cfg(feature = "ui-page")]
    { return page_dom::has_own_override(v, k); }
    #[allow(unreachable_code)]
    { let _ = (v, k); false }
}
/// an adapter's live value's own method, whatever a host put in its place
pub fn live_builtin(v: &V, k: &str, args: &[V]) -> Option<R> {
    // "\0get:k" / "\0set:k": the page's own accessor k (a spied accessor's original)
    #[cfg(feature = "ui-page")]
    if let Some(m) = k.strip_prefix("\0get:") { return page_dom::builtin_member(v, m); }
    #[cfg(feature = "ui-page")]
    if let Some(m) = k.strip_prefix("\0set:") { return page_dom::builtin_put(v, m, args.first().cloned().unwrap_or(V::Undef)).map(|r| r.map(|_| V::Undef)); }
    #[cfg(feature = "ui-page")]
    { return page_dom::builtin_method(v, k, args); }
    #[allow(unreachable_code)]
    { let _ = (v, k, args); None }
}
pub fn live_delete(v: &V, k: &str) -> Option<()> {
    #[cfg(feature = "ui-page")]
    if page_dom::delete_own(v, k) { return Some(()); }
    let _ = (v, k);
    None
}
pub fn live_patch(class: &str, k: &str, x: Option<V>) {
    #[cfg(feature = "ui-page")]
    page_dom::patch_class(class, k, x.clone());
    let _ = (class, k, x);
}
/// the class in such a value's chain whose prototype holds method k (None: its base class)
pub fn live_method_home(v: &V, k: &str) -> Option<&'static str> {
    #[cfg(feature = "ui-page")]
    { return page_dom::method_home(v, k); }
    #[allow(unreachable_code)]
    { let _ = (v, k); None }
}
/// whether such a class itself declares accessor k (where a host's spy finds it)
pub fn live_declares(class: &str, k: &str) -> bool {
    #[cfg(feature = "ui-page")]
    { return page_dom::class_declares(class, k); }
    #[allow(unreachable_code)]
    { let _ = (class, k); false }
}
/// new on such a class, by name
pub fn live_new(name: &str, args: &[V]) -> Option<R> {
    #[cfg(feature = "ui-page")]
    if let Some(r) = page_dom::construct(name, args) { return Some(r); }
    let _ = (name, args);
    None
}
/// the methods such a live value answers
pub fn live_methods(v: &V) -> &'static [&'static str] {
    #[cfg(feature = "ui-page")]
    { return page_dom::method_names(v); }
    #[allow(unreachable_code)]
    { let _ = v; &[] }
}

/// a method of a list one of the adapters made (None: a plain list's unknown method)
pub fn list_method(v: &V, key: &str, args: &[V]) -> Option<R> {
    #[cfg(feature = "ui-page")]
    if let Some(r) = page_dom::list_method(v, key, args) { return Some(r); }
    let _ = (v, key, args);
    None
}
pub fn host_member(h: &Rc<dyn Host>, name: &str) -> R {
    #[cfg(feature = "code-editor")]
    if let Some(r) = codemirror::host_member(h, name) { return r; }
    let v = V::Host(h.clone());
    #[cfg(feature = "ui-page")]
    if let Some(r) = page_dom::member(&v, name) { return r; }
    if let Some(r) = js::member_of(&v, name) { return r; }
    immutable::member(&v, name).unwrap_or(Ok(V::Undef))
}
pub fn host_method(v: &V, name: &str, args: &[V], text: &str) -> R {
    if immutable::is_imm(v) { return immutable::method(v, name, args, text); }
    #[cfg(feature = "code-editor")]
    if let Some(r) = codemirror::host_method(v, name) { return r; }
    #[cfg(feature = "ui-page")]
    if let Some(r) = page_dom::method(v, name, args) { return r; }
    if let Some(r) = js::method_of(v, name, args, text) { return r; }
    Err(type_error(&format!("{} is not a function", if text.is_empty() { name } else { text })))
}
pub fn host_put(v: &V, k: &str, x: V) -> Result<(), V> {
    #[cfg(feature = "ui-page")]
    if let Some(r) = page_dom::put_member(v, k, x.clone()) { return r; }
    if let Some(r) = js::js_ref_of(v) { let mut a = vec![n(r as f64), s(k), x]; let _ = &mut a; return crate::bridge::host_global("__ref.set", &a).map(|_| ()); }
    if immutable::is_record(v) { return Err(error("Error", "Cannot set on an immutable record.")); }
    // a regular expression's lastIndex (ToLength of the value; UTF-16 units)
    if k == "lastIndex" { if let V::Host(h) = v { if let Some(r) = h.as_any().downcast_ref::<js::RegExpV>() { let x = to_num(&x)?; r.last.set(if x.is_nan() || x <= 0.0 { 0 } else { x.min(9007199254740991.0) as usize }); return Ok(()); } } }
    Err(type_error(&format!("Cannot assign to read only property '{}' of object", k)))
}
pub fn host_text(h: &Rc<dyn Host>) -> Result<String, V> {
    if let Some(b) = h.as_any().downcast_ref::<js::BigIntV>() { return Ok(js::bigint_text(&b.0)); }
    if h.as_any().downcast_ref::<js::SymbolV>().is_some() { return Err(type_error("Cannot convert a Symbol value to a string")); }
    #[cfg(feature = "code-editor")]
    if let Some(t) = codemirror::host_text(h) { return Ok(t); }
    let v = V::Host(h.clone());
    #[cfg(feature = "ui-page")]
    if let Some(t) = page_dom::text_of(&v) { return Ok(t); }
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
/// [...list] where the copy is only read and copied again (a list proven never written after it is made): the list
/// itself, shared; anything else is copied as loop_port does
/// A walk (reduce, some, every, find, forEach) given a function made at the call, `xs.reduce((a, t) => ..., init)`: over
/// a plain array, a loop that calls the function's code straight with its captured values, as Array.prototype does (the
/// length taken at the start, an item gone since ends the walk, the array handed as the last argument), so no function
/// value is made and no method looked up by name; any other receiver gets the function value and the general call
pub fn walk_direct(id: &str, recv: &V, f: crate::rt::ProcFn, bound: &[V], rest: &[V], text: &str) -> R {
    if let (V::Arr(l), false) = (recv, crate::rt::reads_tracked()) {
        let len = l.borrow().len();
        let item = |i: usize| l.borrow().get(i).cloned();
        let idx = |i: usize| V::Num(i as f64);
        match (id, rest.len()) {
            ("immutable.reduce", 1) => { let mut acc = rest[0].clone(); for i in 0..len { let Some(x) = item(i) else { break }; acc = f(bound, &[acc, x, idx(i), recv.clone()])?; } return Ok(acc); }
            ("immutable.some", 0) => { for i in 0..len { let Some(x) = item(i) else { break }; if crate::rt::truthy(&f(bound, &[x, idx(i), recv.clone()])?) { return Ok(V::Bool(true)); } } return Ok(V::Bool(false)); }
            ("immutable.every", 0) => { for i in 0..len { let Some(x) = item(i) else { break }; if !crate::rt::truthy(&f(bound, &[x, idx(i), recv.clone()])?) { return Ok(V::Bool(false)); } } return Ok(V::Bool(true)); }
            ("immutable.find", 0) => { for i in 0..len { let x = item(i).unwrap_or(V::Undef); if crate::rt::truthy(&f(bound, &[x.clone(), idx(i), recv.clone()])?) { return Ok(x); } } return Ok(V::Undef); }
            ("immutable.forEach", 0) => { for i in 0..len { let Some(x) = item(i) else { break }; f(bound, &[x, idx(i), recv.clone()])?; } return Ok(V::Undef); }
            _ => {}
        }
    }
    // a data-library collection (not a record) walked by forEach: its entries in order, each (value, key, collection),
    // stopping at an answer of false, answering the count, as the library's forEach does; no function value made
    if id == "immutable.forEach" && rest.is_empty() && !crate::rt::reads_tracked() && !reads::active() {
        if let Some(c) = immutable::coll_ready(recv).filter(|c| c.kind != immutable::Kind::Record) {
            let mut k = 0usize;
            for (key, x) in immutable::pairs(c) { k += 1; if matches!(f(bound, &[x, key, recv.clone()])?, V::Bool(false)) { break; } }
            return Ok(n(k as f64));
        }
    }
    let mut args = Vec::with_capacity(2 + rest.len());
    args.push(recv.clone()); args.push(crate::rt::proc_value(f, bound.to_vec(), "")); args.extend(rest.iter().cloned());
    lib_method(id, &args, text)
}
pub fn items_shared(args: &[V], text: &str) -> R { if let [x @ V::Arr(_)] = args { return Ok(x.clone()); } loop_port("items", args, text) }
/// if (!m.has(k)) m.set(k, []); m.get(k).push(x): one look-up in a JavaScript Map (the key's list made with x in it,
/// or x pushed onto the list there); anything else the three steps as written. Answers push's answer, the new length
pub fn group_push(m: &V, k: &V, x: V, text: &str) -> R {
    if !crate::rt::reads_tracked() { if let Some(mv) = js::as_map(m) {
        let at = { let es = mv.entries.borrow(); mv.idx.find(es.len(), |i| &es[i].0, k) };
        match at {
            None => { let k = match k { V::Num(z) if *z == 0.0 => n(0.0), k => k.clone() }; mv.entries.borrow_mut().push((k, arr(vec![x]))); return Ok(n(1.0)); }
            Some(i) => { let list = mv.entries.borrow()[i].1.clone(); if let V::Arr(xs) = &list { let mut b = xs.borrow_mut(); b.push(x); return Ok(n(b.len() as f64)); } }
        }
    } }
    if !truthy(&im_has(m, k, &format!("{}.has", text))?) { lib_method("immutable.set", &[m.clone(), k.clone(), arr(vec![])], &format!("{}.set", text))?; }
    lib_method("immutable.push", &[im_get(m, k, &format!("{}.get", text))?, x], "")
}
