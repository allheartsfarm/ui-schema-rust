// The DOM a library calls, answered in Rust over the page layer (./page.rs), so a library that builds its screen with
// document.createElement, element.style, classList, addEventListener, getBoundingClientRect, ResizeObserver ... runs
// with no browser and no JavaScript host (crate feature "ui-page"). Nothing here names a library: these are the
// platform's members (lib.dom), the "dom@living" side of the concept hub's element, box, pointer, drag, focus, key and
// window concepts.
// Values: a node is a host value (DomNode) made once per node, so identity holds (a === b); its style, classList and
// dataset are host values over the same node; events are host values with the DOM's fields and flags. Listeners are
// kept here and run in the DOM's order (capture from the window down, the target, bubbling back up; once, passive,
// stopPropagation, stopImmediatePropagation, preventDefault).
// The shell (page_egui.rs, or a test) sets the viewport and the text measure, raises input as events (`fire`), and
// after each layout calls `deliver_observations` so ResizeObservers hear about size changes, as a browser does
// between layout and paint.
use crate::adapters::page::{self, Fonts, Kind, Page, PlainFonts};
use crate::adapters::page_css::Tree;
use crate::adapters::style;
use crate::rt::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// a page's window
const WINDOW: usize = usize::MAX;

/// a node's value: its page and place change only when a node moves to another page (a pop-out adopts it)
pub struct DomNode { pub page: Cell<usize>, pub node: Cell<usize>, expando: RefCell<Vec<(String, V)>>, hold: RefCell<V> }
pub struct StyleDecl { page: usize, node: usize, own: RefCell<Vec<(String, V)>> }
pub struct ClassList { page: usize, node: usize }
pub struct Dataset { page: usize, node: usize }
pub struct ComputedDecl { page: usize, node: usize }
pub struct WindowV { pub page: usize, expando: RefCell<Vec<(String, V)>> }
/// `for_drag`: made by a drag the user started; one made by script (new DataTransfer()) keeps its effects at "none" as
/// Chromium does (setters only work on a drag's own data transfer)
pub struct DataTransferV { data: RefCell<Vec<(String, String)>>, effect_allowed: RefCell<String>, drop_effect: RefCell<String>, for_drag: bool }
/// an event: its fields (type, bubbles, clientX ...), the node it is at, and its flags
pub struct DomEvent { fields: RefCell<Vec<(String, V)>>, stop: Cell<bool>, stop_now: Cell<bool>, prevented: Cell<bool>, passive: Cell<bool>, class: String }
/// a ResizeObserver: its slot in OBSERVERS, and its callback (held by the observer value itself, so a disconnected
/// observer nobody keeps frees its callback and everything that reaches; the slot holds it only while observing)
pub struct Observer { id: usize, callback: RefCell<V> }
impl Drop for Observer { fn drop(&mut self) { let id = self.id; let old = OBSERVERS.try_with(|o| o.try_borrow_mut().ok().and_then(|mut o| o.get_mut(id).map(|ob| std::mem::replace(ob, ResizeObs::free())))); drop(old); } }
macro_rules! host { ($t:ty, $k:literal) => { impl Host for $t { fn kind(&self) -> &'static str { $k } fn as_any(&self) -> &dyn std::any::Any { self } } } }
impl Host for DomNode {
    fn kind(&self) -> &'static str { "dom-node" }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn trace(&self, f: &mut dyn FnMut(&V)) { node_trace(self, f) }
    fn clear(&self) { node_clear(self) }
}
host!(StyleDecl, "dom-style"); host!(ClassList, "dom-classlist"); host!(Dataset, "dom-dataset"); host!(ComputedDecl, "dom-computed");
host!(WindowV, "dom-window"); host!(DataTransferV, "dom-datatransfer"); host!(DomEvent, "dom-event");
impl Host for Observer {
    fn kind(&self) -> &'static str { "dom-observer" } fn as_any(&self) -> &dyn std::any::Any { self }
    fn trace(&self, f: &mut dyn FnMut(&V)) { if let Ok(c) = self.callback.try_borrow() { f(&c); } }
    fn clear(&self) { let old = std::mem::replace(&mut *self.callback.borrow_mut(), V::Undef); drop(old); }
}

struct Listener { page: usize, node: usize, kind: String, f: V, capture: bool, once: bool, passive: bool, removed: Rc<Cell<bool>> }
struct ResizeObs { callback: V, this: V, targets: Vec<(usize, usize, Option<[f64; 2]>)>, live: bool }
impl ResizeObs {
    // a slot no observer owns (its observer value was freed): the next new observer takes it
    fn free() -> ResizeObs { ResizeObs { callback: V::Undef, this: V::Undef, targets: vec![], live: false } }
}

thread_local! {
    static PAGES: RefCell<Vec<Page>> = RefCell::new(vec![Page::new(1024.0, 768.0)]);
    static HANDLES: RefCell<HashMap<(usize, usize), V>> = RefCell::new(HashMap::new());
    static WINDOWS: RefCell<HashMap<usize, V>> = RefCell::new(HashMap::new());
    /// each target's listeners in the order added, by (page, node): adding, removing and dispatching look at one
    /// target's list, as browsers keep them (one list for the whole page made every remove and dispatch walk all)
    static LISTENERS: RefCell<HashMap<(usize, usize), Vec<Listener>>> = RefCell::new(HashMap::new());
    // text is measured by the font engine that will draw it, from the first script on (egui's, before any frame)
    static FONTS: RefCell<Rc<dyn Fonts>> = RefCell::new(default_fonts());
    static OBSERVERS: RefCell<Vec<ResizeObs>> = const { RefCell::new(Vec::new()) };
    /// pointer capture: (page, pointerId) -> node
    static CAPTURE: RefCell<Vec<(usize, i64, usize)>> = const { RefCell::new(Vec::new()) };
    static ADOPTED: RefCell<Vec<(usize, V)>> = const { RefCell::new(Vec::new()) };
}

// ---- the pages -------------------------------------------------------------------------------------------------------
/// run f on page p (the page stays borrowed only while f runs: never call JavaScript inside)
pub fn with_page<T>(p: usize, f: impl FnOnce(&mut Page) -> T) -> T {
    let (r, gen, muts) = PAGES.with(|ps| { let mut ps = ps.borrow_mut(); while ps.len() <= p { ps.push(Page::new(1024.0, 768.0)); } let r = f(&mut ps[p]); let m = if ps[p].mutations.is_empty() { vec![] } else { std::mem::take(&mut ps[p].mutations) }; (r, ps[p].tree_gen, m) });
    if !muts.is_empty() { queue_mutations(p, muts); }
    // the DOM's live lists (childNodes, children, getElementsBy*) follow the tree: read again after it changed
    if LIVE.with(|l| l.borrow().iter().any(|x| x.page == p && x.gen != gen)) { refresh_live(p, gen); }
    r
}
/// a live list: its page, node, what it lists ("childNodes", "children", "class:a b", "tag:div"), the list, the tree
/// generation it was read at
struct LiveList { page: usize, node: usize, what: String, list: std::rc::Weak<RefCell<Vec<V>>>, gen: u64 }
thread_local! { static LIVE: RefCell<Vec<LiveList>> = const { RefCell::new(Vec::new()) }; }
fn live_items(p: usize, nn: usize, what: &str) -> Vec<V> {
    let ids: Vec<usize> = PAGES.with(|ps| { let ps = ps.borrow(); let pg = &ps[p]; match what {
        "childNodes" => pg.nodes[nn].children.clone(),
        "children" => pg.nodes[nn].children.iter().copied().filter(|c| pg.nodes[*c].kind == Kind::Element).collect(),
        w => { let sel = if let Some(c) = w.strip_prefix("class:") { c.split_whitespace().map(|c| format!(".{c}")).collect::<String>() } else { w.strip_prefix("tag:").unwrap_or("*").to_string() }; if sel.is_empty() { vec![] } else { pg.query(nn, &sel, false).unwrap_or_default() } }
    } });
    ids.into_iter().map(|x| node_value(p, x)).collect()
}
/// the live list of a node (one per node and kind, as a browser keeps it)
fn live_list(p: usize, nn: usize, what: &str) -> V {
    let gen = PAGES.with(|ps| ps.borrow().get(p).map(|x| x.tree_gen).unwrap_or(0));
    let had = LIVE.with(|l| { let mut l = l.borrow_mut(); l.retain(|x| x.list.strong_count() > 0); l.iter().find(|x| x.page == p && x.node == nn && x.what == what).and_then(|x| x.list.upgrade()) });
    if let Some(a) = had { return V::Arr(a); }
    let v = collection(live_items(p, nn, what));
    if let V::Arr(a) = &v { LIVE.with(|l| l.borrow_mut().push(LiveList { page: p, node: nn, what: what.into(), list: Rc::downgrade(a), gen })); }
    v
}
fn refresh_live(p: usize, gen: u64) {
    let due: Vec<(usize, String, Rc<RefCell<Vec<V>>>)> = LIVE.with(|l| { let mut l = l.borrow_mut(); l.retain(|x| x.list.strong_count() > 0); l.iter_mut().filter(|x| x.page == p && x.gen != gen).filter_map(|x| { x.gen = gen; Some((x.node, x.what.clone(), x.list.upgrade()?)) }).collect() });
    for (nn, what, a) in due { let items = live_items(p, nn, &what); *a.borrow_mut() = items; }
}
/// read a live list afresh (the host asks before it reads one)
pub fn refresh_list(v: &V) { let V::Arr(a) = v else { return }; let hit = LIVE.with(|l| l.borrow().iter().find(|x| x.list.upgrade().is_some_and(|y| Rc::ptr_eq(&y, a))).map(|x| (x.page, x.node, x.what.clone()))); if let Some((p, nn, what)) = hit { let items = live_items(p, nn, &what); *a.borrow_mut() = items; } }
/// a new page (a pop-out window's document); its number
pub fn new_page(w: f64, h: f64) -> usize { PAGES.with(|ps| { let mut ps = ps.borrow_mut(); ps.push(Page::new(w, h)); ps.len() - 1 }) }
pub fn page_count() -> usize { PAGES.with(|ps| ps.borrow().len()) }
#[cfg(feature = "ui-egui")]
fn default_fonts() -> Rc<dyn Fonts> { crate::adapters::page_egui::headless_fonts() }
#[cfg(not(feature = "ui-egui"))]
fn default_fonts() -> Rc<dyn Fonts> { Rc::new(PlainFonts) }
pub fn set_fonts(f: Rc<dyn Fonts>) { FONTS.with(|x| *x.borrow_mut() = f); with_all(|p| p.fonts_changed()); }
fn with_all(f: impl Fn(&mut Page)) { PAGES.with(|ps| for p in ps.borrow_mut().iter_mut() { f(p) }) }
fn with_all_any(f: impl Fn(&Page) -> bool) -> bool { PAGES.with(|ps| ps.borrow().iter().any(|p| f(p))) }
pub fn fonts() -> Rc<dyn Fonts> { FONTS.with(|f| f.borrow().clone()) }
/// lay page p out now (when anything changed)
pub fn layout(p: usize) { let f = fonts(); with_page(p, |pg| pg.layout(&*f)); }
/// move page p's animation clock to the timeline, once per frame before its animation callbacks (HTML's "update
/// animations" step): reads inside a frame see one animation time, so they never restyle or lay out again for it
pub fn advance_clock(p: usize) { let now = timeline_ms(); with_page(p, |pg| pg.clock = now); }
thread_local! { static TIMELINE: Cell<(f64, f64)> = const { Cell::new((0.0, f64::NEG_INFINITY)) }; }
/// the page's document timeline (ms), which transitions run on: the clock, moved on by a frame step that came sooner
/// than one display frame (16 ms) after the last, so a driven run's frames each take a frame's time as a screen's do
pub fn timeline_ms() -> f64 { crate::bridge::clock_ms() + TIMELINE.with(|t| t.get().0) }
/// a driven frame step (page:steps): at least one display frame after the last
pub fn frame_step() {
    TIMELINE.with(|t| { let (mut off, last) = t.get(); let now = crate::bridge::clock_ms() + off; if now - last < 16.0 { off += 16.0 - (now - last); } t.set((off, crate::bridge::clock_ms() + off)); });
}

/// the standard globals a window also answers as its own members (ECMAScript's global object properties, plus the
/// HTML globals the runtime answers without a host)
const STANDARD_GLOBALS: &[&str] = &["Object", "Function", "Array", "Number", "Boolean", "String", "Symbol", "BigInt", "Math", "JSON", "Reflect", "Date",
    "RegExp", "Error", "TypeError", "RangeError", "SyntaxError", "ReferenceError", "EvalError", "URIError", "AggregateError", "Promise", "Map", "Set", "WeakMap",
    "WeakSet", "WeakRef", "Proxy", "ArrayBuffer", "DataView", "Int8Array", "Uint8Array", "Uint8ClampedArray", "Int16Array", "Uint16Array", "Int32Array", "Uint32Array",
    "Float32Array", "Float64Array", "BigInt64Array", "BigUint64Array", "parseInt", "parseFloat", "isNaN", "isFinite", "encodeURI", "encodeURIComponent", "decodeURI",
    "decodeURIComponent", "structuredClone", "Intl"];
/// the value for node n of page p (one value per node, so identity holds)
pub fn node_value(p: usize, n: usize) -> V {
    if let Some(v) = HANDLES.with(|h| h.borrow().get(&(p, n)).cloned()) { return v; }
    let v = noted(Rc::new(DomNode { page: Cell::new(p), node: Cell::new(n), expando: RefCell::new(vec![]), hold: RefCell::new(V::Undef) }));
    HANDLES.with(|h| h.borrow_mut().insert((p, n), v.clone()));
    v
}
pub fn window_value(p: usize) -> V {
    if let Some(v) = WINDOWS.with(|w| w.borrow().get(&p).cloned()) { return v; }
    let v = V::Host(Rc::new(WindowV { page: p, expando: RefCell::new(vec![]) }));
    WINDOWS.with(|w| w.borrow_mut().insert(p, v.clone()));
    v
}
fn opt_node(p: usize, n: Option<usize>) -> V { n.map(|n| node_value(p, n)).unwrap_or(V::Null) }
/// (page, node) of a node value
pub fn node_of(v: &V) -> Option<(usize, usize)> { if let V::Host(h) = v { h.as_any().downcast_ref::<DomNode>().map(|d| (d.page.get(), d.node.get())) } else { None } }
fn need_node(v: &V, what: &str) -> Result<(usize, usize), V> { node_of(v).ok_or_else(|| type_error(&format!("Failed to execute '{what}': parameter is not of type 'Node'."))) }
fn dom_error(name: &str, msg: &str) -> V { let e = error("Error", msg); let _ = put(&e, &s("name"), s(name)); e }

// ---- globals ---------------------------------------------------------------------------------------------------------
/// the ports this layer answers: js.global.<name> and js.value.<name> for the page's globals (document, window,
/// getComputedStyle, matchMedia, ResizeObserver, the event classes, Node's constants ...)
pub fn port(id: &str, args: &[V]) -> Option<R> {
    // a global read by a name the reader keeps as text (getComputedStyle, PointerEvent ...), and new on one of ours
    // read at each use: a global the window was given since (a test's own ResizeObserver class) is that one
    if id == "js.globalNamed" { let name = to_str(&arg(args, 0)).ok()?; if let Some(x) = host_own_global(&name) { return Some(Ok(x)); } return window_global(&name, &[]); }
    if id == "js.construct" { let c = arg(args, 0); if CTORS.with(|cs| cs.borrow().iter().any(|(_, f)| strict_eq(f, &c))) { return Some(call(&c, args.get(1..).unwrap_or(&[]))); } return None; }
    // animation frames are the page's: callbacks run at the shell's next frame, before layout (run_animation_frames)
    // a global the window has its own of now (a test's spy on window.requestAnimationFrame ...) is that one
    // a global the host's own global object was given (a test's jest.spyOn(globalThis, 'requestAnimationFrame')), while
    // it has it: the host's global object and the window are one object, as jsdom's are
    if let Some(name) = id.strip_prefix("js.") { if !name.contains('.') { if let Some(f) = host_own_global(name) { return Some(call(&f, args)); } } }
    if let Some(name) = id.strip_prefix("js.global.").or_else(|| id.strip_prefix("js.value.")) { if let Some(x) = host_own_global(name) { return Some(Ok(x)); } }
    if let Some(name) = id.strip_prefix("js.") { if !name.contains('.') { if let Some(f) = override_of(&window_value(0), name) { return Some(call(&f, args)); } } }
    // new on a window class (new Event(...), new PointerEvent(...)): the window's own (a test's replacement) or the page's
    if let Some(name) = id.strip_prefix("js.new.") { if !name.contains('.') {
        if let Some(f) = host_own_global(name).or_else(|| override_of(&window_value(0), name)) { return Some(call(&f, args)); }
        if let Some(Ok(c)) = window_global(name, &[]) { if CTORS.with(|cs| cs.borrow().iter().any(|(_, f)| strict_eq(f, &c))) { return Some(call(&c, args)); } }
    } }
    if id == "js.requestAnimationFrame" { return Some(request_frame(&arg(args, 0))); }
    if id == "js.cancelAnimationFrame" { cancel_frame(&arg(args, 0)); return Some(Ok(V::Undef)); }
    let name = id.strip_prefix("js.global.").or_else(|| id.strip_prefix("js.value."))?;
    window_global(name, args)
}
/// a global by name as the window has it now: what was put on the window (an accessor, a value, a class patch)
/// before the page's own
thread_local! { static HOST_OWN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) }; }
/// page:hostGlobal(name): the host's global object was given its own value of a window name; asked at each use until
/// the host no longer has it (a spy restored deletes it), so only names a test set cost a host call
pub fn host_global_set(name: &str) { HOST_OWN.with(|h| { let mut h = h.borrow_mut(); if !h.iter().any(|x| x == name) { h.push(name.to_string()); } }); }
fn host_own_global(name: &str) -> Option<V> {
    if !HOST_OWN.with(|h| h.borrow().iter().any(|x| x == name)) { return None; }
    match crate::bridge::host_global("__ownGlobal", &[s(name)]) {
        // the host let it go (a restored spy deletes it): so does the window, whose own one was the same value
        Ok(V::Undef) | Err(_) => { HOST_OWN.with(|h| h.borrow_mut().retain(|x| x != name)); crate::adapters::live_delete(&window_value(0), name); None }
        Ok(x) => Some(x),
    }
}
fn window_global(name: &str, args: &[V]) -> Option<R> {
    if let Some(r) = overridden_member(&window_value(0), name) { return Some(r); }
    if let Some(x) = own_slot(&window_value(0)).and_then(|sl| sl.borrow().iter().find(|(kk, _)| kk == name).map(|x| x.1.clone())) { return Some(Ok(x)); }
    global(name, args)
}

// ---- the page's address --------------------------------------------------------------------------------------------
/// where a page is, for code that reads location (same-origin checks, URLs resolved against the page): an app's page
/// has no web address, so the main page is app://local/ unless the shell sets one; a window it opens gets the URL it was
/// opened with, resolved against its opener's
pub const APP_URL: &str = "app://local/";
thread_local! { static URLS: RefCell<Vec<(usize, String)>> = const { RefCell::new(Vec::new()) }; }
pub fn set_url(p: usize, url: &str) { URLS.with(|u| { let mut u = u.borrow_mut(); u.retain(|x| x.0 != p); u.push((p, url.to_string())); }); }
pub fn url_of(p: usize) -> String { URLS.with(|u| u.borrow().iter().find(|x| x.0 == p).map(|x| x.1.clone())).unwrap_or_else(|| PAGE_URL.with(|d| d.borrow().clone())) }
// the address a page starts at (APP_URL unless the host names one: a test environment's own url); kept across resets
thread_local! { static PAGE_URL: RefCell<String> = RefCell::new(APP_URL.to_string()); }
pub fn set_page_url(url: &str) { PAGE_URL.with(|d| *d.borrow_mut() = url.to_string()); }
/// (scheme with its colon, host, path with query and fragment) of an absolute URL
fn url_parts(u: &str) -> (String, String, String) {
    match u.find("://") {
        Some(i) => { let rest = &u[i + 3..]; let j = rest.find(['/', '?', '#']).unwrap_or(rest.len()); (u[..=i].to_string(), rest[..j].to_string(), if j < rest.len() { rest[j..].to_string() } else { "/".into() }) }
        None => match u.find(':') { Some(i) => (u[..=i].to_string(), String::new(), u[i + 1..].to_string()), None => (String::new(), String::new(), u.to_string()) },
    }
}
/// a URL as written in a page at `base`: absolute as it is, "" is about:blank, /x from the origin, x from the folder
pub fn resolve_url(base: &str, url: &str) -> String {
    let u = url.trim();
    if u.is_empty() { return "about:blank".into(); }
    if u.contains("://") || u.starts_with("about:") || u.starts_with("data:") || u.starts_with("blob:") || u.starts_with("javascript:") { return u.into(); }
    let (scheme, host, path) = url_parts(base);
    if let Some(rest) = u.strip_prefix("//") { return format!("{scheme}//{rest}"); }
    if u.starts_with('/') { return format!("{scheme}//{host}{u}"); }
    let folder = path.split(['?', '#']).next().unwrap_or("/");
    let folder = &folder[..folder.rfind('/').map_or(0, |i| i + 1)];
    let mut parts: Vec<&str> = vec![];
    let joined = format!("{folder}{u}");
    for seg in joined.split('/') { match seg { "." => {} ".." => { parts.pop(); } x => parts.push(x) } }
    format!("{scheme}//{host}{}", parts.join("/"))
}
fn location_value(p: usize) -> V {
    let href = url_of(p);
    let (protocol, host, rest) = url_parts(&href);
    let (path_q, hash) = match rest.find('#') { Some(i) => (rest[..i].to_string(), rest[i..].to_string()), None => (rest.clone(), String::new()) };
    let (pathname, search) = match path_q.find('?') { Some(i) => (path_q[..i].to_string(), path_q[i..].to_string()), None => (path_q, String::new()) };
    let (hostname, port) = match host.rsplit_once(':') { Some((h, pt)) if pt.chars().all(|c| c.is_ascii_digit()) => (h.to_string(), pt.to_string()), _ => (host.clone(), String::new()) };
    let origin = if host.is_empty() { "null".to_string() } else { format!("{protocol}//{host}") };
    let h2 = href.clone();
    obj(vec![("href", s(&href)), ("protocol", s(&protocol)), ("host", s(&host)), ("hostname", s(&hostname)), ("port", s(&port)), ("origin", s(&origin)), ("pathname", s(&pathname)), ("search", s(&search)), ("hash", s(&hash)),
        ("toString", native(move |_| Ok(s(&h2))))])
}

thread_local! { static FRAMES: RefCell<(Vec<(u32, V)>, u32)> = const { RefCell::new((Vec::new(), 0)) }; }
fn request_frame(f: &V) -> R {
    if !matches!(f, V::Func(_)) { return Err(type_error("Failed to execute 'requestAnimationFrame': The callback provided as parameter 1 is not a function.")); }
    Ok(n(FRAMES.with(|q| { let mut q = q.borrow_mut(); q.1 += 1; let id = q.1; q.0.push((id, f.clone())); id }) as f64))
}
fn cancel_frame(id: &V) { if let V::Num(x) = id { FRAMES.with(|q| q.borrow_mut().0.retain(|(i, _)| *i != *x as u32)); } }
/// the animation frame callbacks waiting now, each called once with the frame's time (ones they ask for wait for the
/// next frame, as in a browser); an error in one is reported and the rest still run
pub fn run_animation_frames() {
    let due = FRAMES.with(|q| std::mem::take(&mut q.borrow_mut().0));
    let now = crate::bridge::clock_ms();
    #[cfg(not(target_arch = "wasm32"))]
    if !due.is_empty() && std::env::var_os("AO_PAGE_STATS").is_some() { eprintln!("[page frame] animation frame callbacks {}", due.len()); }
    for (_, f) in due { if let Err(e) = call(&f, &[n(now)]) { report_error(&e); } }
}
pub fn global(name: &str, _args: &[V]) -> Option<R> {
    let w = window_value(0);
    Some(match name {
        "document" => Ok(node_value(0, 0)),
        "window" | "self" | "globalThis" => Ok(w),
        "getComputedStyle" | "matchMedia" | "innerWidth" | "innerHeight" | "devicePixelRatio" | "screenX" | "screenY" | "scrollX" | "scrollY" | "ResizeObserver" | "MutationObserver" | "requestAnimationFrame" | "cancelAnimationFrame" | "location"
        | "Event" | "CustomEvent" | "ErrorEvent" | "MouseEvent" | "PointerEvent" | "KeyboardEvent" | "FocusEvent" | "DragEvent" | "WheelEvent" | "UIEvent" | "DOMRect" | "DataTransfer"
        | "InputEvent" | "ClipboardEvent" | "CompositionEvent" | "SubmitEvent" | "TouchEvent" | "TransitionEvent" | "AnimationEvent" | "ToggleEvent" | "PopStateEvent" | "MessageEvent"
        | "CSS" | "IntersectionObserver" | "Range" | "performance" => window_member(0, name),
        _ if node_class(name) => window_member(0, name),
        _ => return None,
    })
}

/// the DOM's node classes a script may name (instanceof, constructors)
fn node_class(name: &str) -> bool {
    matches!(name, "Node" | "EventTarget" | "Element" | "HTMLElement" | "SVGElement" | "SVGSVGElement" | "Text" | "Comment" | "CharacterData" | "DocumentFragment" | "Document" | "ShadowRoot")
        || (name.starts_with("HTML") && name.ends_with("Element") && name.len() > 11)
}
/// the tags of an HTML element class (HTMLDivElement: Div -> div)
fn html_class_tags(c: &str) -> Vec<String> {
    let v: Vec<&str> = match c {
        "Anchor" => vec!["a"], "Image" => vec!["img"], "Paragraph" => vec!["p"], "OList" => vec!["ol"], "UList" => vec!["ul"], "LI" => vec!["li"], "DList" => vec!["dl"],
        "Heading" => vec!["h1", "h2", "h3", "h4", "h5", "h6"], "TableCell" => vec!["td", "th"], "TableRow" => vec!["tr"], "TableSection" => vec!["thead", "tbody", "tfoot"], "Quote" => vec!["q", "blockquote"], "Mod" => vec!["ins", "del"],
        other => return vec![other.to_ascii_lowercase()],
    };
    v.into_iter().map(String::from).collect()
}
/// what page `p` paints, for looking at a page from a test: [tag, class, [x, y, w, h], display, visibility, opacity]
/// per element in paint order, then the generated boxes and text runs
pub fn dump(p: usize) -> V {
    layout(p);
    with_page(p, |pg| {
        let els = pg.paint_order().into_iter().filter_map(|n| { let (c, b) = (pg.computed_now(n)?, pg.boxes_now(n)?); Some(arr(vec![s(&pg.nodes[n].tag), s(pg.attr(n, "class").unwrap_or("")), arr(b.border.iter().map(|x| n_(*x)).collect()), s(&c.display), s(&c.visibility), n_(c.opacity)])) }).collect();
        let gen = pg.generated.iter().map(|(k, w, b, _, t)| arr(vec![s(pg.attr(*k, "class").unwrap_or("")), s(w), arr(b.border.iter().map(|x| n_(*x)).collect()), s(t)])).collect();
        let texts = pg.text_boxes.iter().map(|(k, r)| arr(vec![s(&pg.nodes[*k].text), arr(r.iter().map(|x| n_(*x)).collect())])).collect();
        // every element in document order with its path of element-child indexes (0/1/3), to match with a browser's
        let mut tree = vec![];
        if let Some(h) = pg.document_element() {
            let mut stack = vec![(h, String::from("0"))];
            while let Some((n, path)) = stack.pop() {
                if let Some(b) = pg.boxes_now(n) { tree.push(arr(vec![s(&path), s(&pg.nodes[n].tag), s(pg.attr(n, "class").unwrap_or("")), arr(b.border.iter().map(|x| n_(*x)).collect())])); }
                let kids: Vec<usize> = pg.nodes[n].children.iter().copied().filter(|c| pg.nodes[*c].kind == Kind::Element).collect();
                for (i, c) in kids.into_iter().enumerate().rev() { stack.push((c, format!("{path}/{i}"))); }
            }
        }
        obj(vec![("elements", arr(els)), ("generated", arr(gen)), ("texts", arr(texts)), ("tree", arr(tree)), ("viewport", arr(vec![n(pg.media.width), n(pg.media.height)])), ("dpr", n(dpr_of(p)))])
    })
}

// ---- node lists ------------------------------------------------------------------------------------------------------
// NodeList and HTMLCollection are lists with an item(i) method of their own: the lists made here are remembered (weakly),
// so item() answers on them and nowhere else
thread_local! { static COLLECTIONS: RefCell<Vec<std::rc::Weak<crate::rt::Marked<Vec<V>>>>> = const { RefCell::new(Vec::new()) }; }
fn collection(xs: Vec<V>) -> V {
    let v = arr(xs);
    if let V::Arr(a) = &v { COLLECTIONS.with(|c| { let mut c = c.borrow_mut(); if c.len() > 256 { c.retain(|w| w.strong_count() > 0); } c.push(Rc::downgrade(a)); }); }
    v
}
pub fn is_collection(v: &V) -> bool { let V::Arr(a) = v else { return false }; COLLECTIONS.with(|c| c.borrow().iter().any(|w| w.upgrade().is_some_and(|x| Rc::ptr_eq(&x, a)))) }
/// a method a DOM list has that a plain list hasn't (None: not one of ours)
pub fn list_method(v: &V, key: &str, args: &[V]) -> Option<R> {
    let V::Arr(a) = v else { return None };
    if key != "item" || !COLLECTIONS.with(|c| c.borrow().iter().any(|w| w.upgrade().is_some_and(|x| Rc::ptr_eq(&x, a)))) { return None; }
    let i = to_num(&arg(args, 0)).unwrap_or(0.0);
    Some(Ok(if i >= 0.0 { a.borrow().get(i as usize).cloned().unwrap_or(V::Null) } else { V::Null }))
}

// ---- the window's size and zoom ------------------------------------------------------------------------------------
thread_local! { static DPR: RefCell<Vec<(usize, f64)>> = const { RefCell::new(Vec::new()) }; }
/// device pixels per CSS px (egui's pixels per point: its zoom times the screen's scale)
pub fn dpr_of(p: usize) -> f64 { DPR.with(|d| d.borrow().iter().find(|x| x.0 == p).map(|x| x.1)).unwrap_or(1.0) }
/// the shell's size for a page's viewport in CSS px and its device pixel ratio; a change fires the window's resize
/// event at the next frame, as a browser does when its window is resized or zoomed
pub fn set_viewport(p: usize, w: f64, h: f64, dpr: f64) {
    let old_dpr = dpr_of(p);
    DPR.with(|d| { let mut d = d.borrow_mut(); d.retain(|x| x.0 != p); d.push((p, dpr)); });
    let changed = with_page(p, |pg| { let c = pg.media.width != w || pg.media.height != h; pg.set_viewport(w, h); c });
    if changed || old_dpr != dpr { fire_later(p, WINDOW, "resize"); }
}
fn n_(x: f64) -> V { n((x * 10.0).round() / 10.0) }
/// an error as text for console.error (its stack, else its message, else the value as text)
pub fn error_text(e: &V) -> V {
    for k in ["stack", "message"] { if let Ok(V::Str(t)) = property(e, &s(k)) { return V::Str(t); } }
    s(&to_str(e).unwrap_or_else(|_| "error".into()))
}

// documents made by createHTMLDocument: pages no window shows
thread_local! { static DETACHED_DOCS: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) }; }
// nested browsing contexts: an <iframe> in a document has a window and document of its own while it is connected
// (page, iframe node, its own page)
thread_local! { static IFRAMES: RefCell<Vec<(usize, usize, usize)>> = const { RefCell::new(Vec::new()) }; }
/// the iframe's own page: made when a connected iframe is first asked for it, gone when it is taken out of the document
fn iframe_page(p: usize, nn: usize) -> Option<usize> {
    let connected = with_page(p, |pg| pg.is_connected(nn));
    if !connected { IFRAMES.with(|f| f.borrow_mut().retain(|x| !(x.0 == p && x.1 == nn))); return None; }
    if let Some(c) = IFRAMES.with(|f| f.borrow().iter().find(|x| x.0 == p && x.1 == nn).map(|x| x.2)) { return Some(c); }
    let (w, h) = match boxes_of(p, nn).map(|b| b.border) { Some(r) if r[2] > 0.0 && r[3] > 0.0 => (r[2], r[3]), _ => (300.0, 150.0) };
    let c = new_page(w, h);
    set_url(c, "about:blank");
    IFRAMES.with(|f| f.borrow_mut().push((p, nn, c)));
    Some(c)
}
/// the page whose iframe holds page c, and that iframe (None: c is a top-level page)
fn frame_parent(c: usize) -> Option<(usize, usize)> { IFRAMES.with(|f| f.borrow().iter().find(|x| x.2 == c).map(|x| (x.0, x.1))) }

// constructors made once, so instanceof can tell them apart
thread_local! { static CTORS: RefCell<Vec<(String, V)>> = const { RefCell::new(Vec::new()) }; }
fn ctor(name: &str) -> V {
    if let Some(v) = CTORS.with(|c| c.borrow().iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())) { return v; }
    let nm = name.to_string();
    let f = match name {
        "ResizeObserver" => native(|a| { let id = OBSERVERS.with(|o| { let mut o = o.borrow_mut(); match o.iter().position(|x| !x.live) { Some(i) => { o[i].live = true; i } None => { o.push(ResizeObs { callback: V::Undef, this: V::Undef, targets: vec![], live: true }); o.len() - 1 } } }); Ok(noted(Rc::new(Observer { id, callback: RefCell::new(arg(a, 0)) }))) }),
        "MutationObserver" => native(mutation_observer),
        "DOMRect" => native(|a| Ok(rect_value([to_num(&arg(a, 0)).unwrap_or(0.0), to_num(&arg(a, 1)).unwrap_or(0.0), to_num(&arg(a, 2)).unwrap_or(0.0), to_num(&arg(a, 3)).unwrap_or(0.0)]))),
        "DocumentFragment" => native(|_| Ok(node_value(0, with_page(0, |pg| pg.create_fragment())))),
        "Text" => native(|a| { let t = match arg(a, 0) { V::Undef => String::new(), x => to_str(&x)? }; Ok(node_value(0, with_page(0, |pg| pg.create_text(&t)))) }),
        "Comment" => native(|a| { let t = match arg(a, 0) { V::Undef => String::new(), x => to_str(&x)? }; Ok(node_value(0, with_page(0, |pg| pg.create_comment(&t)))) }),
        _ if node_class(name) => native(move |_| Err(type_error("Illegal constructor"))),
        "DataTransfer" => native(|_| Ok(new_data_transfer(false))),
        _ => native(move |a| { let t = to_str(&arg(a, 0))?; Ok(make_event(&nm, &t, &arg(a, 1))) }),
    };
    if name == "Node" { for (k, x) in [("ELEMENT_NODE", 1.0), ("TEXT_NODE", 3.0), ("COMMENT_NODE", 8.0), ("DOCUMENT_NODE", 9.0), ("DOCUMENT_FRAGMENT_NODE", 11.0), ("DOCUMENT_POSITION_CONTAINED_BY", 16.0), ("DOCUMENT_POSITION_CONTAINS", 8.0), ("DOCUMENT_POSITION_FOLLOWING", 4.0), ("DOCUMENT_POSITION_PRECEDING", 2.0)] { let _ = put(&f, &s(k), n(x)); } }
    CTORS.with(|c| c.borrow_mut().push((name.to_string(), f.clone())));
    f
}
/// v instanceof C for this layer's values and constructors (None: not ours)
pub fn instance_of(v: &V, c: &V) -> Option<bool> {
    let name = CTORS.with(|cs| cs.borrow().iter().find(|(_, f)| strict_eq(f, c)).map(|(k, _)| k.clone()))?;
    let V::Host(h) = v else { return Some(false) };
    if let Some(e) = h.as_any().downcast_ref::<DomEvent>() {
        let chain: &[&str] = match e.class.as_str() { "PointerEvent" => &["PointerEvent", "MouseEvent", "UIEvent", "Event"], "DragEvent" | "WheelEvent" => &[e.class.as_str(), "MouseEvent", "UIEvent", "Event"], "MouseEvent" | "KeyboardEvent" | "FocusEvent" => &[e.class.as_str(), "UIEvent", "Event"], "CustomEvent" => &["CustomEvent", "Event"], "ErrorEvent" => &["ErrorEvent", "Event"], _ => &["Event"] };
        return Some(chain.contains(&name.as_str()));
    }
    if let Some(d) = h.as_any().downcast_ref::<DomNode>() {
        let (dp, dn) = (d.page.get(), d.node.get()); let k = with_page(dp, |p| p.nodes[dn].kind);
        let (svg, tag) = with_page(dp, |p| (p.nodes[dn].svg, p.nodes[dn].tag.clone()));
        return Some(match name.as_str() {
            "Node" | "EventTarget" => true,
            "Element" => k == Kind::Element,
            "HTMLElement" => k == Kind::Element && !svg,
            "SVGElement" => k == Kind::Element && svg,
            "SVGSVGElement" => k == Kind::Element && svg && tag == "svg",
            "Text" => k == Kind::Text, "Comment" => k == Kind::Comment, "CharacterData" => matches!(k, Kind::Text | Kind::Comment),
            "DocumentFragment" => k == Kind::Fragment, "Document" => k == Kind::Document,
            "ShadowRoot" => k == Kind::Fragment && with_page(dp, |p| p.is_shadow_root(dn)),
            // HTMLDivElement, HTMLInputElement ...: the element's tag
            n if n.starts_with("HTML") && n.ends_with("Element") => k == Kind::Element && !svg && html_class_tags(&n[4..n.len() - 7]).contains(&tag),
            _ => false,
        });
    }
    if h.as_any().downcast_ref::<Observer>().is_some() { return Some(name == "ResizeObserver"); }
    Some(false)
}

fn window_member(p: usize, k: &str) -> R {
    let (w, h) = with_page(p, |pg| (pg.media.width, pg.media.height));
    Ok(match k {
        "document" => node_value(p, 0),
        "window" | "self" | "globalThis" => window_value(p),
        // a frame's parent is the window of the document holding its iframe; top is the outermost
        "parent" => window_value(frame_parent(p).map_or(p, |x| x.0)),
        "top" => { let mut t = p; while let Some((q, _)) = frame_parent(t) { t = q; } window_value(t) }
        "frameElement" => frame_parent(p).map_or(V::Null, |(q, f)| node_value(q, f)),
        "getSelection" => native(move |_| Ok(selection(p))),
        "innerWidth" | "outerWidth" => n(w), "innerHeight" | "outerHeight" => n(h),
        "devicePixelRatio" => n(dpr_of(p)), "scrollX" | "scrollY" | "pageXOffset" | "pageYOffset" => n(0.0),
        // a pop-out's place on the screen, as its shell last reported it
        "screenX" | "screenLeft" => n(window_rect(p).map_or(0.0, |r| r[0])), "screenY" | "screenTop" => n(window_rect(p).map_or(0.0, |r| r[1])),
        "closed" => V::Bool(is_closed(p)),
        "opener" => POPOUTS.with(|ps| ps.borrow().iter().find(|x| x.page == p).map(|x| x.opener)).map(window_value).unwrap_or(V::Null),
        "name" => s(&POPOUTS.with(|ps| ps.borrow().iter().find(|x| x.page == p).map(|x| x.name.clone())).unwrap_or_default()),
        "getComputedStyle" => native(move |a| { let (pp, nn) = need_node(&arg(a, 0), "getComputedStyle")?; layout(pp); Ok(V::Host(Rc::new(ComputedDecl { page: pp, node: nn }))) }),
        "matchMedia" => native(move |a| { let q = to_str(&arg(a, 0))?; let m = with_page(p, |pg| pg.media.clone()); let on = crate::adapters::page_css::media_holds(&q, &m); Ok(obj(vec![("matches", V::Bool(on)), ("media", s(&q)), ("onchange", V::Null), ("addEventListener", native(|_| Ok(V::Undef))), ("removeEventListener", native(|_| Ok(V::Undef))), ("addListener", native(|_| Ok(V::Undef))), ("removeListener", native(|_| Ok(V::Undef)))])) }),
        "addEventListener" => native(move |a| add_listener(p, WINDOW, a)),
        "removeEventListener" => native(move |a| remove_listener(p, WINDOW, a)),
        "dispatchEvent" => native(move |a| dispatch(p, WINDOW, &arg(a, 0)).map(V::Bool)),
        "focus" | "blur" | "scrollTo" | "scrollBy" => native(|_| Ok(V::Undef)),
        "close" => native(move |_| { crate::adapters::page_dom::close_window(p); Ok(V::Undef) }),
        "open" => native(move |a| open_window(p, a)),
        "ResizeObserver" | "MutationObserver" | "Event" | "CustomEvent" | "ErrorEvent" | "MouseEvent" | "PointerEvent" | "KeyboardEvent" | "FocusEvent" | "DragEvent" | "WheelEvent" | "UIEvent" | "DOMRect" | "DataTransfer"
        | "InputEvent" | "ClipboardEvent" | "CompositionEvent" | "SubmitEvent" | "TouchEvent" | "TransitionEvent" | "AnimationEvent" | "ToggleEvent" | "PopStateEvent" | "MessageEvent" => ctor(k),
        _ if node_class(k) => ctor(k),
        "location" => location_value(p),
        "requestAnimationFrame" => native(|a| request_frame(&arg(a, 0))),
        "cancelAnimationFrame" => native(|a| { cancel_frame(&arg(a, 0)); Ok(V::Undef) }),
        // the host's performance when it gives one, else the page's own
        "performance" => match crate::adapters::js::port("global.performance", &[]) { Some(Ok(v)) if !matches!(v, V::Undef | V::Null) => v, _ => { thread_local! { static PERF: RefCell<Option<V>> = const { RefCell::new(None) }; } PERF.with(|x| x.borrow_mut().get_or_insert_with(performance_value).clone()) } },
        "CSS" => { thread_local! { static CSSV: RefCell<Option<V>> = const { RefCell::new(None) }; } CSSV.with(|x| x.borrow_mut().get_or_insert_with(css_value).clone()) }
        "IntersectionObserver" => native(intersection_observer),
        "Range" => native(move |_| Ok(range_value(p))),
        "setTimeout" | "clearTimeout" | "setInterval" | "clearInterval" | "queueMicrotask" | "navigator" | "localStorage" | "sessionStorage" | "console" =>
            crate::adapters::js::port(&format!("global.{k}"), &[]).unwrap_or(Ok(V::Undef))?,
        // the language's own globals are the window's members too (window.structuredClone, window.JSON, self.Math)
        k if STANDARD_GLOBALS.contains(&k) => crate::adapters::js::global_value(k),
        _ => return Ok(V::Undef),
    })
}

// ---- windows (pop-outs) ----------------------------------------------------------------------------------------------
/// a pop-out the page asked for (window.open): its page, its name, the size and place it asked for; the shell shows it
/// as a real window where it can, else as a floating one inside the page (concept window.popout)
#[derive(Clone, Debug)]
pub struct Popout { pub page: usize, pub opener: usize, pub name: String, pub rect: [f64; 4], pub open: bool }
thread_local! { static POPOUTS: RefCell<Vec<Popout>> = const { RefCell::new(Vec::new()) }; }
pub fn popouts() -> Vec<Popout> { POPOUTS.with(|p| p.borrow().clone()) }
fn feature(features: &str, k: &str) -> Option<f64> { features.split(',').filter_map(|kv| kv.split_once('=')).find(|(a, _)| a.trim() == k).and_then(|(_, v)| v.trim().parse().ok()) }
fn open_window(opener: usize, a: &[V]) -> R {
    let name = match arg(a, 1) { V::Undef => String::new(), x => to_str(&x)? };
    let features = match arg(a, 2) { V::Undef => String::new(), x => to_str(&x)? };
    let (w, h) = (feature(&features, "width").unwrap_or(600.0), feature(&features, "height").unwrap_or(400.0));
    let (x, y) = (feature(&features, "left").unwrap_or(40.0), feature(&features, "top").unwrap_or(40.0));
    let p = new_page(w, h);
    let url = match arg(a, 0) { V::Undef | V::Null => String::new(), x => to_str(&x)? };
    set_url(p, &resolve_url(&url_of(opener), &url));
    POPOUTS.with(|ps| ps.borrow_mut().push(Popout { page: p, opener, name, rect: [x, y, w, h], open: true }));
    let win = window_value(p);
    // the new window's load: a library waits for it before moving its elements in
    fire_later(p, WINDOW, "load");
    Ok(win)
}
pub fn close_window(p: usize) {
    let was = POPOUTS.with(|ps| { let mut ps = ps.borrow_mut(); match ps.iter_mut().find(|x| x.page == p && x.open) { Some(x) => { x.open = false; true } None => false } });
    // a closing window's events, in a browser's order
    if was { for t in ["beforeunload", "pagehide", "unload"] { let _ = fire_simple(p, WINDOW, t, false); } }
}
/// document.title: the first <title>'s text, white space collapsed
fn doc_title(pg: &Page) -> String { title_el(pg).map(|t| pg.text_content(t).split_ascii_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default() }
fn title_el(pg: &Page) -> Option<usize> { (0..pg.nodes.len()).find(|n| pg.nodes[*n].kind == Kind::Element && pg.nodes[*n].tag == "title" && !pg.nodes[*n].svg && pg.is_connected(*n)) }
/// setting document.title: the <title>'s text, a new <title> in <head> when there is none
fn set_doc_title(pg: &mut Page, t: &str) {
    let el = match title_el(pg) { Some(e) => e, None => { let e = pg.create_element("title", false); if let Some(h) = pg.head() { pg.append(h, e); } e } };
    pg.set_text_content(el, t);
}
/// a pop-out's window rect (x, y, w, h on the screen)
pub fn window_rect(p: usize) -> Option<[f64; 4]> { POPOUTS.with(|ps| ps.borrow().iter().find(|x| x.page == p).map(|x| x.rect)) }
/// the shell moved or resized a pop-out's window (the user did, or the OS placed it): its page's viewport follows, and
/// a resize fires the window's resize event
pub fn set_window_rect(p: usize, r: [f64; 4]) {
    let old = window_rect(p);
    POPOUTS.with(|ps| if let Some(x) = ps.borrow_mut().iter_mut().find(|x| x.page == p) { x.rect = r; });
    let _ = old;
    set_viewport(p, r[2], r[3], dpr_of(p));
}
pub fn is_closed(p: usize) -> bool { POPOUTS.with(|ps| ps.borrow().iter().any(|x| x.page == p && !x.open)) }
thread_local! { static LATER: RefCell<Vec<(usize, usize, String)>> = const { RefCell::new(Vec::new()) }; }
/// queue an event for the next frame. A scroll (and scrollend) joins the frame's pending scroll targets only once
/// per element (HTML "pending scroll event targets"): several moves of one scroller in a frame fire one event
fn fire_later(p: usize, n: usize, t: &str) {
    LATER.with(|l| { let mut l = l.borrow_mut(); if matches!(t, "scroll" | "scrollend") && l.iter().any(|x| x.0 == p && x.1 == n && x.2 == t) { return; } l.push((p, n, t.into())); });
}
/// an error a shell caught from page code, reported as a browser reports an uncaught one (console.error)
/// an exception a listener or callback threw: reported to the window as an "error" ErrorEvent, as a browser does; logged
/// unless a listener cancels it (one thrown while reporting is only logged)
pub fn report_error(e: &V) {
    thread_local! { static REPORTING: Cell<bool> = const { Cell::new(false) }; }
    if !REPORTING.with(|r| r.replace(true)) {
        let message = to_str(&error_text(e)).unwrap_or_default();
        let ev = make_event("ErrorEvent", "error", &obj(vec![("cancelable", V::Bool(true)), ("error", e.clone()), ("message", s(&message)), ("filename", s("")), ("lineno", n(0.0)), ("colno", n(0.0))]));
        let shown = dispatch(0, WINDOW, &ev);
        REPORTING.with(|r| r.set(false));
        if matches!(shown, Ok(false)) { return; }
    }
    crate::bridge::host_global("console.error", &[error_text(e)]).ok();
}
/// work queued for the next frame (events to fire, transitions to end)
pub fn has_pending() -> bool { FRAMES.with(|q| !q.borrow().0.is_empty()) || LATER.with(|l| !l.borrow().is_empty()) || with_all_any(|p| !p.touched.is_empty() || !p.transitions.is_empty() || !p.transitions_ended.is_empty()) || mutations_pending() }
/// events queued for the next turn (a pop-out's load): the shell runs them each frame
pub fn run_later() -> Result<(), V> {
    let due = LATER.with(|l| std::mem::take(&mut *l.borrow_mut()));
    // AO_PAGE_STATS: which queued events this frame fires (type and count), to see where a frame's event time goes
    #[cfg(not(target_arch = "wasm32"))]
    if !due.is_empty() && std::env::var_os("AO_PAGE_STATS").is_some() {
        let mut c: Vec<(String, usize)> = vec![];
        for (_, _, t) in &due { match c.iter_mut().find(|x| &x.0 == t) { Some(x) => x.1 += 1, None => c.push((t.clone(), 1)) } }
        eprintln!("[page frame] queued events {}", c.iter().map(|(t, k)| format!("{t} x{k}")).collect::<Vec<_>>().join(", "));
    }
    for (p, n, t) in due { fire_simple(p, n, &t, false)?; }
    Ok(())
}

// ---- members -----------------------------------------------------------------------------------------------------------
/// a property of one of this layer's values (None: not ours)
pub fn member(v: &V, k: &str) -> Option<R> {
    let V::Host(h) = v else { return None };
    let a = h.as_any();
    if let Some(r) = overridden_member(v, k) { return Some(r); }
    if let Some(d) = a.downcast_ref::<DomNode>() { return Some(node_member(d, v, k)); }
    if let Some(st) = a.downcast_ref::<StyleDecl>() { return Some(style_member(st, k)); }
    if let Some(c) = a.downcast_ref::<ClassList>() { return Some(class_member(c, k)); }
    if let Some(d) = a.downcast_ref::<Dataset>() { let attr = format!("data-{}", kebab(k)); return Some(Ok(with_page(d.page, |p| p.attr(d.node, &attr).map(s).unwrap_or(V::Undef)))); }
    if let Some(c) = a.downcast_ref::<ComputedDecl>() { return Some(computed_member(c, k)); }
    if let Some(w) = a.downcast_ref::<WindowV>() { if let Some(x) = w.expando.borrow().iter().find(|(kk, _)| kk == k) { return Some(Ok(x.1.clone())); } return Some(window_member(w.page, k)); }
    if let Some(e) = a.downcast_ref::<DomEvent>() { return Some(event_member(e, v, k)); }
    if let Some(t) = a.downcast_ref::<DataTransferV>() { return Some(Ok(match k { "effectAllowed" => s(&t.effect_allowed.borrow()), "dropEffect" => s(&t.drop_effect.borrow()), "types" => arr(t.data.borrow().iter().map(|(k, _)| s(k)).collect()), "items" => obj(vec![("length", n(t.data.borrow().len() as f64))]), "files" => arr(vec![]), _ => V::Undef })); }
    if a.downcast_ref::<Observer>().is_some() { return Some(Ok(V::Undef)); }
    None
}
/// o[k] = x on one of this layer's values (None: not ours)
pub fn put_member(v: &V, k: &str, x: V) -> Option<Result<(), V>> {
    let V::Host(h) = v else { return None };
    let a = h.as_any();
    if let Some(slot) = own_slot(v).filter(|s| !s.borrow().is_empty()) {
        let set = slot.borrow().iter().find(|(kk, _)| *kk == format!("\0set:{k}")).map(|x| x.1.clone());
        if let Some(f) = set { return Some(call_this(&f, v, &[x]).map(|_| ())); }
    }
    if let Some(f) = class_setter(v, k) { return Some(call_this(&f, v, &[x]).map(|_| ())); }
    put_own(v, k, x)
}
/// the page's own setter for k, whatever a host put in its place (a spy's original, calling through)
fn put_own(v: &V, k: &str, x: V) -> Option<Result<(), V>> {
    let V::Host(h) = v else { return None };
    let a = h.as_any();
    if let Some(d) = a.downcast_ref::<DomNode>() { return Some(node_put(d, k, x)); }
    if let Some(st) = a.downcast_ref::<StyleDecl>() {
        let r = (|| { let val = if matches!(x, V::Null | V::Undef) { String::new() } else { to_str(&x)? };
            if k == "cssText" { with_page(st.page, |p| p.set_style_text(st.node, &val)); } else { with_page(st.page, |p| p.style_set(st.node, &css_name(k), &val, false)); } Ok(()) })();
        return Some(r);
    }
    if let Some(d) = a.downcast_ref::<Dataset>() { return Some((|| { let val = to_str(&x)?; with_page(d.page, |p| p.set_attr(d.node, &format!("data-{}", kebab(k)), &val)); Ok(()) })()); }
    if let Some(w) = a.downcast_ref::<WindowV>() { let mut e = w.expando.borrow_mut(); e.retain(|(kk, _)| kk != k); e.push((k.into(), x)); return Some(Ok(())); }
    if let Some(e) = a.downcast_ref::<DomEvent>() { if k == "returnValue" && !truthy(&x) { e.prevented.set(true); } let mut f = e.fields.borrow_mut(); f.retain(|(kk, _)| kk != k); f.push((k.into(), x)); return Some(Ok(())); }
    if let Some(t) = a.downcast_ref::<DataTransferV>() { let val = to_str(&x).unwrap_or_default(); if !t.for_drag { return Some(Ok(())); } match k { "effectAllowed" => *t.effect_allowed.borrow_mut() = val, "dropEffect" => *t.drop_effect.borrow_mut() = val, _ => {} } return Some(Ok(())); }
    None
}
// ---- what code outside the page put on its values ---------------------------------------------------------------------
// A browser's objects take own properties, accessors and methods that shadow the built-in ones, and a class prototype's
// patch reaches every instance (a test's jest.spyOn(el, "offsetWidth", "get"), el.focus = fn, Element.prototype.x = fn).
// The page honours them for every caller, the translated library included: an own value or accessor of the value comes
// first, then a patch on its class or one it extends, then the built-in member.
thread_local! { static PROTO: RefCell<Vec<(String, String, V)>> = const { RefCell::new(Vec::new()) }; }
fn own_slot(v: &V) -> Option<&RefCell<Vec<(String, V)>>> {
    let V::Host(h) = v else { return None };
    let a = h.as_any();
    if let Some(d) = a.downcast_ref::<DomNode>() { return Some(&d.expando); }
    if let Some(w) = a.downcast_ref::<WindowV>() { return Some(&w.expando); }
    if let Some(e) = a.downcast_ref::<DomEvent>() { return Some(&e.fields); }
    if let Some(st) = a.downcast_ref::<StyleDecl>() { return Some(&st.own); }
    None
}
/// no class patch anywhere: nothing can stand in for a built-in member but a value's own slot
fn no_class_patches() -> bool { PROTO.with(|ps| ps.borrow().is_empty()) }
/// a page node with nothing standing in for its built-in members (no own values, no class patches): page_direct.rs
/// calls its built-in member straight away
pub fn plain_node(v: &V) -> bool {
    let V::Host(h) = v else { return false };
    h.as_any().downcast_ref::<DomNode>().is_some_and(|d| d.expando.borrow().is_empty()) && no_class_patches()
}
/// a plain node's built-in property set (what put_member does when nothing stands in)
pub fn put_builtin(v: &V, k: &str, x: V) -> Option<Result<(), V>> {
    let V::Host(h) = v else { return None };
    h.as_any().downcast_ref::<DomNode>().map(|d| node_put(d, k, x))
}
/// a method an own value or a class patch puts in place of the built-in one
fn override_of(v: &V, k: &str) -> Option<V> {
    if let Some(slot) = own_slot(v) {
        let get = if slot.borrow().is_empty() { None } else { slot.borrow().iter().find(|(kk, _)| *kk == format!("\0get:{k}")).map(|x| x.1.clone()) };
        if let Some(g) = get { if let Ok(x @ V::Func(_)) = call_this(&g, v, &[]) { return Some(x); } }
        if let Some(x) = slot.borrow().iter().find(|(kk, _)| kk == k).map(|x| x.1.clone()) { if matches!(x, V::Func(_)) { return Some(x); } }
    }
    if no_class_patches() { return None; }
    let class = live_kind(v)?;
    let chain = class_chain(&class);
    PROTO.with(|ps| { let ps = ps.borrow(); chain.iter().find_map(|c| ps.iter().find(|(pc, pk, _)| pc == c && pk == k).map(|x| x.2.clone())) })
}
/// a member read an own accessor or a class patch answers
fn overridden_member(v: &V, k: &str) -> Option<R> {
    let slot = own_slot(v)?;
    if no_class_patches() && slot.borrow().is_empty() { return None; }
    let get = slot.borrow().iter().find(|(kk, _)| *kk == format!("\0get:{k}")).map(|x| x.1.clone());
    if let Some(f) = get { return Some(call_this(&f, v, &[])); }
    let class = live_kind(v)?;
    let chain = class_chain(&class);
    // an own value beats its class's patch (a jest.spyOn(document, 'elementsFromPoint') over a setup's shim on
    // Document.prototype), as an own property beats the prototype's
    if PROTO.with(|ps| ps.borrow().iter().any(|(pc, pk, _)| chain.contains(pc) && (pk == k || *pk == format!("\0get:{k}")))) {
        if let Some(x) = slot.borrow().iter().find(|(kk, _)| kk == k).map(|x| x.1.clone()) { return Some(Ok(x)); }
    }
    // an accessor put on its class or one it extends (jest.spyOn(HTMLElement.prototype, "offsetHeight", "get"))
    let gk = format!("\0get:{k}");
    if let Some(f) = PROTO.with(|ps| { let ps = ps.borrow(); chain.iter().find_map(|c| ps.iter().find(|(pc, pk, _)| pc == c && *pk == gk).map(|x| x.2.clone())) }) { return Some(call_this(&f, v, &[])); }
    PROTO.with(|ps| { let ps = ps.borrow(); chain.iter().find_map(|c| ps.iter().find(|(pc, pk, _)| pc == c && pk == k).map(|x| Ok(x.2.clone()))) })
}
/// a class's setter patch for k, on its class or one it extends
fn class_setter(v: &V, k: &str) -> Option<V> {
    if no_class_patches() { return None; }
    let chain = class_chain(&live_kind(v)?);
    let sk = format!("\0set:{k}");
    PROTO.with(|ps| { let ps = ps.borrow(); chain.iter().find_map(|c| ps.iter().find(|(pc, pk, _)| pc == c && *pk == sk).map(|x| x.2.clone())) })
}
/// whether a page class itself declares accessor k (its WebIDL attribute, on that interface's prototype), so a host can
/// find it there and spy on it as on a browser's
pub fn class_declares(class: &str, k: &str) -> bool {
    const NODE: &[&str] = &["nodeType", "nodeName", "nodeValue", "parentNode", "parentElement", "childNodes", "firstChild", "lastChild", "nextSibling", "previousSibling", "textContent", "ownerDocument", "isConnected", "baseURI"];
    const ELEMENT: &[&str] = &["id", "className", "classList", "tagName", "localName", "namespaceURI", "attributes", "innerHTML", "outerHTML", "children", "firstElementChild", "lastElementChild", "childElementCount", "nextElementSibling", "previousElementSibling", "scrollTop", "scrollLeft", "scrollWidth", "scrollHeight", "clientWidth", "clientHeight", "clientLeft", "clientTop", "shadowRoot", "slot", "assignedSlot"];
    const HTML_ELEMENT: &[&str] = &["offsetWidth", "offsetHeight", "offsetLeft", "offsetTop", "offsetParent", "style", "dataset", "hidden", "tabIndex", "title", "dir", "lang", "innerText", "draggable", "inert", "isContentEditable", "contentEditable", "popover"];
    const DOCUMENT: &[&str] = &["body", "head", "documentElement", "activeElement", "defaultView", "title", "readyState", "visibilityState", "hidden", "location", "implementation", "fullscreenElement", "pointerLockElement", "fonts", "children", "firstElementChild", "lastElementChild", "childElementCount"];
    const SHADOW: &[&str] = &["host", "mode", "activeElement", "adoptedStyleSheets", "innerHTML", "delegatesFocus"];
    const CHAR: &[&str] = &["data", "length"];
    match class {
        "Node" => NODE.contains(&k), "Element" => ELEMENT.contains(&k), "HTMLElement" => HTML_ELEMENT.contains(&k),
        "SVGElement" => matches!(k, "style" | "dataset" | "tabIndex" | "ownerSVGElement"),
        "Document" => DOCUMENT.contains(&k), "ShadowRoot" => SHADOW.contains(&k), "CharacterData" => CHAR.contains(&k),
        "HTMLInputElement" | "HTMLTextAreaElement" | "HTMLSelectElement" => matches!(k, "value" | "disabled" | "name" | "type" | "checked" | "selectionStart" | "selectionEnd" | "selectionDirection" | "placeholder" | "readOnly" | "required" | "defaultValue" | "defaultChecked" | "textLength" | "selectedIndex" | "form"),
        "HTMLIFrameElement" => matches!(k, "contentDocument" | "contentWindow" | "src"),
        "HTMLSlotElement" => k == "name",
        _ => false,
    }
}
/// the page's own member, whatever a value or its class put in its place (what a spied accessor's original reads)
pub fn builtin_member(v: &V, k: &str) -> Option<R> {
    let V::Host(h) = v else { return None };
    let a = h.as_any();
    if let Some(d) = a.downcast_ref::<DomNode>() { return Some(node_member(d, v, k)); }
    if let Some(st) = a.downcast_ref::<StyleDecl>() { return Some(style_member(st, k)); }
    if let Some(w) = a.downcast_ref::<WindowV>() { return Some(window_member(w.page, k)); }
    if let Some(e) = a.downcast_ref::<DomEvent>() { return Some(event_member(e, v, k)); }
    member(v, k)
}
/// the page's own setter, whatever was put in its place
pub fn builtin_put(v: &V, k: &str, x: V) -> Option<Result<(), V>> {
    let V::Host(h) = v else { return None };
    if let Some(d) = h.as_any().downcast_ref::<DomNode>() { return Some(node_put(d, k, x)); }
    put_own(v, k, x)
}
/// Object.defineProperty(value, k, {get, set}) on a page value: an own accessor (either may be undefined)
pub fn define_accessor(v: &V, k: &str, get: V, set: V) -> bool {
    let Some(slot) = own_slot(v) else { return false };
    let mut e = slot.borrow_mut();
    e.retain(|(kk, _)| kk != k && *kk != format!("\0get:{k}") && *kk != format!("\0set:{k}"));
    if matches!(get, V::Func(_)) { e.push((format!("\0get:{k}"), get)); }
    if matches!(set, V::Func(_)) { e.push((format!("\0set:{k}"), set)); }
    true
}
/// Object.defineProperty(value, k, {value}) on a page value: an own value, read before the built-in member
pub fn define_value(v: &V, k: &str, x: V) -> bool {
    let Some(slot) = own_slot(v) else { return false };
    let mut e = slot.borrow_mut();
    e.retain(|(kk, _)| kk != k && *kk != format!("\0get:{k}") && *kk != format!("\0set:{k}"));
    e.push((k.into(), x));
    true
}
/// whether a page value has its own value or accessor for k (put there from outside)
pub fn has_own_override(v: &V, k: &str) -> bool {
    own_slot(v).is_some_and(|slot| slot.borrow().iter().any(|(kk, _)| kk == k || *kk == format!("\0get:{k}") || *kk == format!("\0set:{k}")))
}
/// delete value[k] on a page value: its own value or accessor goes, the built-in member shows again
pub fn delete_own(v: &V, k: &str) -> bool {
    let Some(slot) = own_slot(v) else { return false };
    slot.borrow_mut().retain(|(kk, _)| kk != k && *kk != format!("\0get:{k}") && *kk != format!("\0set:{k}"));
    true
}
/// Class.prototype[k] = x for a page class (None for x: the patch is taken away)
pub fn patch_class(class: &str, k: &str, x: Option<V>) {
    PROTO.with(|ps| { let mut ps = ps.borrow_mut(); ps.retain(|(c, kk, _)| !(c == class && kk == k)); if let Some(x) = x { ps.push((class.into(), k.into(), x)); } });
}

/// a page value another engine holds (a test host's window, document, an element): handed over live, by number for good,
/// so the host reads, writes and calls it through a stand-in and identity holds both ways. Its class, the most specific
/// one a browser gives it (HTMLDivElement, Document, PointerEvent ...); None: not one of this layer's
pub fn live_kind(v: &V) -> Option<String> {
    let V::Host(h) = v else { return None };
    let a = h.as_any();
    Some(if let Some(d) = a.downcast_ref::<DomNode>() {
        with_page(d.page.get(), |p| { let x = &p.nodes[d.node.get()]; match x.kind { Kind::Document => "Document".into(), Kind::Text => "Text".into(), Kind::Comment => "Comment".into(), Kind::Fragment => if x.host.is_some() { "ShadowRoot".into() } else { "DocumentFragment".into() },
            Kind::Element => if x.svg { if x.tag == "svg" { "SVGSVGElement".into() } else { "SVGElement".into() } } else { html_class_of(&x.tag) } } })
    }
        else if a.is::<WindowV>() { "Window".into() } else if a.is::<StyleDecl>() || a.is::<ComputedDecl>() { "CSSStyleDeclaration".into() } else if a.is::<ClassList>() { "DOMTokenList".into() }
        else if a.is::<Dataset>() { "DOMStringMap".into() } else if let Some(e) = a.downcast_ref::<DomEvent>() { e.class.clone() } else if a.is::<DataTransferV>() { "DataTransfer".into() } else if a.is::<Observer>() { "ResizeObserver".into() } else { return None })
}
/// an HTML element's class by its tag (div -> HTMLDivElement), the reverse of html_class_tags; an unknown or custom tag
/// is a plain HTMLElement
fn html_class_of(tag: &str) -> String {
    let named = match tag { "a" => "Anchor", "img" => "Image", "p" => "Paragraph", "ol" => "OList", "ul" => "UList", "li" => "LI", "dl" => "DList",
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => "Heading", "td" | "th" => "TableCell", "tr" => "TableRow", "thead" | "tbody" | "tfoot" => "TableSection", "q" | "blockquote" => "Quote", _ => "" };
    if !named.is_empty() { return format!("HTML{named}Element"); }
    const KNOWN: &[&str] = &["div", "span", "button", "input", "textarea", "select", "option", "label", "form", "table", "canvas", "iframe", "body", "head", "html", "style", "link", "script", "template", "slot", "video", "audio", "br", "hr", "pre", "title", "meta", "dialog", "details", "progress", "meter", "output", "fieldset", "legend", "menu", "data", "time", "picture", "source", "embed", "object", "map", "area", "base"];
    if !KNOWN.contains(&tag) { return "HTMLElement".into(); }
    let mut c = tag.chars(); let first = c.next().map(|f| f.to_ascii_uppercase()).unwrap_or_default();
    format!("HTML{first}{}Element", c.as_str())
}
/// the class a browser class extends (HTMLDivElement -> HTMLElement -> Element -> Node -> EventTarget)
pub fn class_parent(name: &str) -> Option<&'static str> {
    Some(match name {
        "PointerEvent" | "DragEvent" | "WheelEvent" => "MouseEvent", "MouseEvent" | "KeyboardEvent" | "FocusEvent" | "InputEvent" => "UIEvent", "UIEvent" | "CustomEvent" | "ErrorEvent" => "Event",
        "HTMLElement" | "SVGElement" => "Element", "SVGSVGElement" => "SVGElement", "Text" | "Comment" => "CharacterData",
        "ShadowRoot" => "DocumentFragment",
        "Element" | "CharacterData" | "Document" | "DocumentFragment" => "Node", "Node" | "Window" => "EventTarget",
        n if n.starts_with("HTML") && n.ends_with("Element") => "HTMLElement",
        _ => return None,
    })
}
/// a class and the classes it extends, most specific first
pub fn class_chain(name: &str) -> Vec<String> { let mut out = vec![name.to_string()]; while let Some(p) = class_parent(out.last().unwrap()) { out.push(p.into()); } out }
/// the class name of one of this layer's constructors (window.MouseEvent ...); None: not one
pub fn ctor_name(v: &V) -> Option<String> { CTORS.with(|cs| cs.borrow().iter().find(|(_, f)| strict_eq(f, v)).map(|(k, _)| k.clone())) }
/// new on a page class by name, as a host's stand-in class asks it (None: no such class here)
pub fn construct(name: &str, args: &[V]) -> Option<R> { global(name, &[])?.ok().map(|c| call(&c, args)) }
/// the methods a live page value answers (method), for a host stand-in to offer as functions; window's are its members
pub fn method_names(v: &V) -> &'static [&'static str] {
    let V::Host(h) = v else { return &[] };
    let a = h.as_any();
    if let Some(d) = a.downcast_ref::<DomNode>() { return iface_methods(node_iface(d.page.get(), d.node.get())); }
    if a.is::<StyleDecl>() { return &["setProperty", "removeProperty", "getPropertyValue", "getPropertyPriority", "item"]; }
    if a.is::<ComputedDecl>() { return &["getPropertyValue", "getPropertyPriority"]; }
    if a.is::<ClassList>() { return &["add", "remove", "toggle", "contains", "replace", "item", "forEach", "toString"]; }
    if a.is::<DomEvent>() { return &["preventDefault", "stopPropagation", "stopImmediatePropagation", "composedPath", "getModifierState"]; }
    if a.is::<DataTransferV>() { return &["setData", "getData", "clearData", "setDragImage"]; }
    if a.is::<Observer>() { return &["observe", "unobserve", "disconnect"]; }
    &[]
}
/// a method call on one of this layer's values (None: not ours)
pub fn method(v: &V, k: &str, args: &[V]) -> Option<R> {
    if let Some(f) = override_of(v, k) { return Some(call_this(&f, v, args)); }
    builtin_method(v, k, args)
}
/// the page's own method, whatever was put in its place (what a spy's original calls)
pub fn builtin_method(v: &V, k: &str, args: &[V]) -> Option<R> {
    let V::Host(h) = v else { return None };
    let a = h.as_any();
    if let Some(d) = a.downcast_ref::<DomNode>() { return Some(node_method(d, v, k, args)); }
    if let Some(st) = a.downcast_ref::<StyleDecl>() {
        return Some((|| Ok(match k {
            "setProperty" => { let val = match arg(args, 1) { V::Null | V::Undef => String::new(), x => to_str(&x)? }; let imp = matches!(arg(args, 2), V::Str(ref t) if t.eq_ignore_ascii_case("important")); let prop = to_str(&arg(args, 0))?; with_page(st.page, |p| p.style_set(st.node, &prop, &val, imp)); V::Undef }
            "removeProperty" => { let prop = to_str(&arg(args, 0))?; s(&with_page(st.page, |p| p.style_remove(st.node, &prop))) }
            "getPropertyValue" => { let prop = to_str(&arg(args, 0))?; s(&with_page(st.page, |p| p.style_get(st.node, &prop))) }
            "getPropertyPriority" => s(with_page(st.page, |p| p.style_priority(st.node, &to_str(&arg(args, 0)).unwrap_or_default()))),
            "item" => { let i = to_num(&arg(args, 0))? as usize; with_page(st.page, |p| p.nodes[st.node].style.get(i).map(|d| s(&d.0)).unwrap_or(s(""))) }
            _ => return Err(type_error(&format!("style.{k} is not a function"))),
        }))());
    }
    if let Some(c) = a.downcast_ref::<ClassList>() {
        return Some((|| Ok(match k {
            "add" | "remove" => { for x in args { let t = to_str(x)?; if t.is_empty() || t.contains(char::is_whitespace) { return Err(dom_error("InvalidCharacterError", "The token provided contains HTML space characters, which are not valid in tokens.")); } with_page(c.page, |p| p.class_op(c.node, k, &t, None)); } V::Undef }
            "toggle" => { let t = to_str(&arg(args, 0))?; let force = match arg(args, 1) { V::Undef => None, x => Some(truthy(&x)) }; V::Bool(with_page(c.page, |p| p.class_op(c.node, "toggle", &t, force))) }
            "contains" => { let t = to_str(&arg(args, 0))?; V::Bool(with_page(c.page, |p| p.classes(c.node).iter().any(|x| *x == t))) }
            "replace" => { let (a0, b0) = (to_str(&arg(args, 0))?, to_str(&arg(args, 1))?); V::Bool(with_page(c.page, |p| { let mut l = p.classes(c.node); match l.iter().position(|x| *x == a0) { Some(i) => { l[i] = b0.clone(); l.dedup(); p.set_classes(c.node, &l); true } None => false } })) }
            "item" => { let i = to_num(&arg(args, 0))? as usize; with_page(c.page, |p| p.classes(c.node).get(i).map(|x| s(x)).unwrap_or(V::Null)) }
            "forEach" => { let l = with_page(c.page, |p| p.classes(c.node)); for (i, x) in l.iter().enumerate() { call(&arg(args, 0), &[s(x), n(i as f64), v.clone()])?; } V::Undef }
            "toString" => s(&with_page(c.page, |p| p.classes(c.node).join(" "))),
            _ => return Err(type_error(&format!("classList.{k} is not a function"))),
        }))());
    }
    if let Some(c) = a.downcast_ref::<ComputedDecl>() {
        return Some(match k { "getPropertyValue" => { let p = to_str(&arg(args, 0)).unwrap_or_default(); computed_prop(c, &p) } "getPropertyPriority" => Ok(s("")), _ => Err(type_error(&format!("{k} is not a function"))) });
    }
    if let Some(w) = a.downcast_ref::<WindowV>() { let f = match window_member(w.page, k) { Ok(f) => f, Err(e) => return Some(Err(e)) }; return Some(if matches!(f, V::Func(_)) { call(&f, args) } else { Err(type_error(&format!("window.{k} is not a function"))) }); }
    if let Some(e) = a.downcast_ref::<DomEvent>() {
        return Some(Ok(match k {
            "preventDefault" => { if !e.passive.get() && truthy(&field(e, "cancelable")) { e.prevented.set(true); } V::Undef }
            "stopPropagation" => { e.stop.set(true); V::Undef }
            "stopImmediatePropagation" => { e.stop.set(true); e.stop_now.set(true); V::Undef }
            "composedPath" => field(e, "__path"),
            "getModifierState" => { let key = to_str(&arg(args, 0)).unwrap_or_default(); V::Bool(truthy(&field(e, match key.as_str() { "Shift" => "shiftKey", "Control" => "ctrlKey", "Alt" => "altKey", "Meta" => "metaKey", _ => "" }))) }
            _ => return Some(Err(type_error(&format!("event.{k} is not a function")))),
        }));
    }
    if let Some(t) = a.downcast_ref::<DataTransferV>() {
        return Some((|| Ok(match k {
            "setData" => { let (ty, val) = (to_str(&arg(args, 0))?.to_ascii_lowercase(), to_str(&arg(args, 1))?); let mut d = t.data.borrow_mut(); d.retain(|(x, _)| *x != ty); d.push((ty, val)); V::Undef }
            "getData" => { let ty = to_str(&arg(args, 0))?.to_ascii_lowercase(); s(&t.data.borrow().iter().find(|(x, _)| *x == ty).map(|(_, v)| v.clone()).unwrap_or_default()) }
            "clearData" => { t.data.borrow_mut().clear(); V::Undef }
            "setDragImage" => V::Undef,
            _ => return Err(type_error(&format!("dataTransfer.{k} is not a function"))),
        }))());
    }
    if let Some(o) = a.downcast_ref::<Observer>() {
        let id = o.id;
        return Some((|| Ok(match k {
            "observe" => { let (p, nn) = need_node(&arg(args, 0), "observe")?; let cb = o.callback.borrow().clone(); OBSERVERS.with(|os| { let mut os = os.borrow_mut(); let ob = &mut os[id]; ob.live = true; if matches!(ob.this, V::Undef) { ob.this = v.clone(); ob.callback = cb; } if !ob.targets.iter().any(|t| t.0 == p && t.1 == nn) { ob.targets.push((p, nn, None)); } }); V::Undef }
            "unobserve" => { let (p, nn) = need_node(&arg(args, 0), "unobserve")?; let old = OBSERVERS.with(|os| { let mut os = os.borrow_mut(); let ob = &mut os[id]; ob.targets.retain(|t| !(t.0 == p && t.1 == nn)); if ob.targets.is_empty() { Some((std::mem::replace(&mut ob.callback, V::Undef), std::mem::replace(&mut ob.this, V::Undef))) } else { None } }); drop(old); V::Undef }
            "disconnect" => { let old = OBSERVERS.with(|os| { let mut os = os.borrow_mut(); let ob = &mut os[id]; ob.targets.clear(); (std::mem::replace(&mut ob.callback, V::Undef), std::mem::replace(&mut ob.this, V::Undef)) }); drop(old); V::Undef }
            _ => return Err(type_error(&format!("observer.{k} is not a function"))),
        }))());
    }
    None
}
/// the text a value of this layer shows (String(el), `${event}`)
pub fn text_of(v: &V) -> Option<String> {
    let V::Host(h) = v else { return None };
    let a = h.as_any();
    if let Some(d) = a.downcast_ref::<DomNode>() { let (dp, dn) = (d.page.get(), d.node.get()); return Some(with_page(dp, |p| match p.nodes[dn].kind { Kind::Document => "[object HTMLDocument]".into(), Kind::Text => "[object Text]".into(), _ => format!("[object {}]", interface_name(&p.nodes[dn].tag, p.nodes[dn].svg)) })); }
    if a.downcast_ref::<ClassList>().is_some() { let c = a.downcast_ref::<ClassList>().unwrap(); return Some(with_page(c.page, |p| p.classes(c.node).join(" "))); }
    if let Some(e) = a.downcast_ref::<DomEvent>() { return Some(format!("[object {}]", e.class)); }
    if a.downcast_ref::<WindowV>().is_some() { return Some("[object Window]".into()); }
    None
}
fn interface_name(tag: &str, svg: bool) -> &'static str {
    if svg { return if tag == "svg" { "SVGSVGElement" } else { "SVGElement" }; }
    match tag { "div" => "HTMLDivElement", "span" => "HTMLSpanElement", "input" => "HTMLInputElement", "button" => "HTMLButtonElement", "style" => "HTMLStyleElement", "link" => "HTMLLinkElement", "body" => "HTMLBodyElement", "head" => "HTMLHeadElement", "html" => "HTMLHtmlElement", _ => "HTMLElement" }
}

/// camelCase property names (backgroundColor, cssFloat, webkitUserSelect) as CSS's (background-color, float, -webkit-user-select)
pub fn css_name(k: &str) -> String {
    if k.starts_with("--") { return k.to_string(); }
    if k == "cssFloat" { return "float".into(); }
    let mut out = String::new();
    for (i, c) in k.chars().enumerate() { if c.is_ascii_uppercase() { out.push('-'); out.push(c.to_ascii_lowercase()); } else { if i == 0 && k.starts_with("webkit") { out.push('-'); } out.push(c); } }
    if out.starts_with("ms-") { out.insert(0, '-'); }
    out
}
fn kebab(k: &str) -> String { let mut out = String::new(); for c in k.chars() { if c.is_ascii_uppercase() { out.push('-'); out.push(c.to_ascii_lowercase()); } else { out.push(c); } } out }

fn rect_value(r: [f64; 4]) -> V {
    let [x, y, w, h] = r;
    obj(vec![("x", n(x)), ("y", n(y)), ("width", n(w)), ("height", n(h)), ("top", n(y.min(y + h))), ("left", n(x.min(x + w))), ("right", n(x.max(x + w))), ("bottom", n(y.max(y + h))), ("toJSON", native(move |_| Ok(obj(vec![("x", n(x)), ("y", n(y)), ("width", n(w)), ("height", n(h)), ("top", n(y)), ("left", n(x)), ("right", n(x + w)), ("bottom", n(y + h))]))))])
}
fn boxes_of(p: usize, nn: usize) -> Option<page::Boxes> {
    if !layout_on() { return with_page(p, |pg| (pg.nodes[nn].kind == Kind::Element).then(page::Boxes::default)); }
    layout(p); with_page(p, |pg| pg.boxes_now(nn))
}
// ---- layout on or off ------------------------------------------------------------------------------------------------
thread_local! { static NO_LAYOUT: Cell<bool> = const { Cell::new(false) }; }
/// whether pages are laid out. Off is the page a test environment with no layout engine gives (jsdom): every box is
/// 0x0 at 0,0 unless the test sets it (its own getBoundingClientRect, offsetWidth ...), scroll offsets stay as set,
/// nothing lies under a point, and no size ever changes for a ResizeObserver to hear
pub fn layout_on() -> bool { !NO_LAYOUT.with(|x| x.get()) }
pub fn set_layout(on: bool) { NO_LAYOUT.with(|x| x.set(!on)); }
thread_local! { static LACKS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) }; }
/// node methods the test environment lacks (page:lacks): read as undefined, as there
pub fn set_lacks(names: Vec<String>) { LACKS.with(|l| *l.borrow_mut() = names); }
pub fn env_lacks(k: &str) -> bool { LACKS.with(|l| l.borrow().iter().any(|x| x == k)) }
pub fn node_method_names() -> V { arr(NODE_METHODS.iter().map(|k| s(k)).collect()) }

fn node_member(d: &DomNode, v: &V, k: &str) -> R {
    if let Some(x) = d.expando.borrow().iter().find(|(kk, _)| kk == k) { return Ok(x.1.clone()); }
    let (p, nn) = (d.page.get(), d.node.get());
    let (kind, tag, svg, parent) = with_page(p, |pg| { let x = &pg.nodes[nn]; (x.kind, x.tag.clone(), x.svg, x.parent) });
    let elem = kind == Kind::Element;
    let kids = |only_el: bool| -> Vec<usize> { with_page(p, |pg| pg.nodes[nn].children.iter().copied().filter(|c| !only_el || pg.nodes[*c].kind == Kind::Element).collect()) };
    let sib = |dir: i64, only_el: bool| -> V { with_page(p, |pg| { let Some(par) = pg.nodes[nn].parent else { return None }; let l: Vec<usize> = pg.nodes[par].children.iter().copied().filter(|c| !only_el || pg.nodes[*c].kind == Kind::Element || *c == nn).collect(); let i = l.iter().position(|c| *c == nn)? as i64 + dir; if i < 0 { None } else { l.get(i as usize).copied() } }).map(|x| node_value(p, x)).unwrap_or(V::Null) };
    Ok(match k {
        "nodeType" => n(match kind { Kind::Element => 1.0, Kind::Text => 3.0, Kind::Comment => 8.0, Kind::Document => 9.0, Kind::Fragment => 11.0 }),
        "nodeName" => s(&match kind { Kind::Element if !svg => tag.to_ascii_uppercase(), _ => tag.clone() }),
        "tagName" => if elem { s(&if svg { tag.clone() } else { tag.to_ascii_uppercase() }) } else { V::Undef },
        "localName" => if elem { s(&tag) } else { V::Null },
        "namespaceURI" => if elem { s(if svg { "http://www.w3.org/2000/svg" } else { "http://www.w3.org/1999/xhtml" }) } else { V::Null },
        "parentNode" => opt_node(p, parent),
        "parentElement" => opt_node(p, parent.filter(|x| with_page(p, |pg| pg.nodes[*x].kind == Kind::Element))),
        "childNodes" => live_list(p, nn, "childNodes"),
        "children" => live_list(p, nn, "children"),
        "firstChild" => opt_node(p, kids(false).first().copied()), "lastChild" => opt_node(p, kids(false).last().copied()),
        "firstElementChild" => opt_node(p, kids(true).first().copied()), "lastElementChild" => opt_node(p, kids(true).last().copied()),
        "childElementCount" => n(kids(true).len() as f64),
        "nextSibling" => sib(1, false), "previousSibling" => sib(-1, false), "nextElementSibling" => sib(1, true), "previousElementSibling" => sib(-1, true),
        "ownerDocument" => if kind == Kind::Document { V::Null } else { node_value(p, 0) },
        "contentDocument" | "contentWindow" if kind == Kind::Element && with_page(p, |pg| pg.nodes[nn].tag == "iframe" && !pg.nodes[nn].svg) =>
            match iframe_page(p, nn) { Some(c) => if k == "contentDocument" { node_value(c, 0) } else { window_value(c) }, None => V::Null },
        "defaultView" if kind == Kind::Document => if DETACHED_DOCS.with(|d| d.borrow().contains(&p)) { V::Null } else { window_value(p) },
        // a document's DOMImplementation: createHTMLDocument makes a new document of its own (a page with no window,
        // nothing shows it), whose nodes can be adopted into any page
        "implementation" if kind == Kind::Document => obj(vec![
            ("createHTMLDocument", native(|a| {
                let np = new_page(1024.0, 768.0);
                DETACHED_DOCS.with(|d| d.borrow_mut().push(np));
                if let V::Str(t) = arg(a, 0) { with_page(np, |pg| { let head = pg.head().unwrap(); let tl = pg.create_element("title", false); let tx = pg.create_text(&t); pg.append(tl, tx); pg.append(head, tl); }); }
                Ok(node_value(np, 0))
            })),
            ("hasFeature", native(|_| Ok(V::Bool(true)))),
        ]),
        "isConnected" => V::Bool(with_page(p, |pg| pg.is_connected(nn))),
        "textContent" | "innerText" => if kind == Kind::Document { V::Null } else { s(&with_page(p, |pg| pg.text_content(nn))) },
        "innerHTML" if kind != Kind::Text && kind != Kind::Comment => s(&with_page(p, |pg| pg.html(nn, false))),
        "outerHTML" if kind == Kind::Element => s(&with_page(p, |pg| pg.html(nn, true))),
        "data" | "nodeValue" | "wholeText" => if matches!(kind, Kind::Text | Kind::Comment) { s(&with_page(p, |pg| pg.nodes[nn].text.clone())) } else { V::Null },
        "length" if matches!(kind, Kind::Text | Kind::Comment) => n(with_page(p, |pg| pg.nodes[nn].text.encode_utf16().count()) as f64),
        "id" => s(&with_page(p, |pg| pg.attr(nn, "id").unwrap_or("").to_string())),
        "className" => if svg { obj(vec![("baseVal", s(&with_page(p, |pg| pg.attr(nn, "class").unwrap_or("").to_string())))]) } else { s(&with_page(p, |pg| pg.attr(nn, "class").unwrap_or("").to_string())) },
        // one object per element, as a browser's are (el.style === el.style), so what a test puts on one stays
        "classList" => part_of(p, nn, 0, || V::Host(Rc::new(ClassList { page: p, node: nn }))),
        "style" => part_of(p, nn, 1, || V::Host(Rc::new(StyleDecl { page: p, node: nn, own: RefCell::new(vec![]) }))),
        "dataset" => part_of(p, nn, 2, || V::Host(Rc::new(Dataset { page: p, node: nn }))),
        "title" | "placeholder" | "type" | "name" | "href" | "rel" | "src" | "alt" | "role" | "popover" | "lang" | "dir" => if kind == Kind::Document && k == "title" { s(&with_page(p, |pg| doc_title(pg))) } else { s(&with_page(p, |pg| pg.attr(nn, k).unwrap_or("").to_string())) },
        // a text control's value is its edit state's (HTML's value mode "value"); a select's, its selected option's;
        // a checkbox's checked, its checkedness
        "value" => s(&with_page(p, |pg| if crate::adapters::page::types_text(&pg.nodes[nn]) { pg.field_value(nn) } else if pg.nodes[nn].tag == "select" { select_value(pg, nn) } else if pg.nodes[nn].tag == "option" { pg.attr(nn, "value").map(str::to_string).unwrap_or_else(|| pg.text_content(nn).split_whitespace().collect::<Vec<_>>().join(" ")) } else { pg.attr(nn, "value").unwrap_or("").to_string() })),
        "defaultValue" => s(&with_page(p, |pg| if pg.nodes[nn].tag == "textarea" { pg.field_default(nn) } else { pg.attr(nn, "value").unwrap_or("").to_string() })),
        "textLength" => n(with_page(p, |pg| crate::adapters::page::u16_len(&pg.field_value(nn))) as f64),
        "selectionStart" | "selectionEnd" | "selectionDirection" => with_page(p, |pg| {
            if !crate::adapters::page::types_text(&pg.nodes[nn]) { return V::Null; }
            let (a, b, back) = pg.field_selection(nn);
            match k { "selectionStart" => n(a as f64), "selectionEnd" => n(b as f64), _ => s(if back { "backward" } else if a == b { "none" } else { "forward" }) }
        }),
        "checked" if with_page(p, |pg| pg.nodes[nn].tag == "input") => V::Bool(with_page(p, |pg| pg.field_checked(nn))),
        "defaultChecked" => V::Bool(with_page(p, |pg| pg.attr(nn, "checked").is_some())),
        "selectedIndex" => n(with_page(p, |pg| { let opts = options_of(pg, nn); opts.iter().position(|o| Tree::state(pg, *o, "checked")).map(|i| i as f64).unwrap_or(if opts.is_empty() || pg.attr(nn, "multiple").is_some() { -1.0 } else { 0.0 }) })),
        "form" => opt_node(p, with_page(p, |pg| { let mut x = pg.nodes[nn].parent; while let Some(a) = x { if pg.nodes[a].tag == "form" { return Some(a); } x = pg.nodes[a].parent; } None })),
        "checked" | "disabled" | "hidden" | "readOnly" | "required" | "multiple" => V::Bool(with_page(p, |pg| pg.attr(nn, &k.to_ascii_lowercase()).is_some())),
        "draggable" => V::Bool(with_page(p, |pg| pg.attr(nn, "draggable") == Some("true") || (pg.nodes[nn].tag == "img") || (pg.nodes[nn].tag == "a" && pg.attr(nn, "href").is_some()))),
        "tabIndex" => n(with_page(p, |pg| pg.attr(nn, "tabindex").and_then(|t| t.trim().parse::<f64>().ok()).unwrap_or(if matches!(pg.nodes[nn].tag.as_str(), "input" | "button" | "select" | "textarea" | "a") { 0.0 } else { -1.0 }))),
        // shadow trees: an open root is its host's shadowRoot; a closed one only attachShadow's caller holds
        "shadowRoot" => opt_node(p, with_page(p, |pg| pg.nodes[nn].shadow.filter(|r| pg.nodes[*r].tag.ends_with(":open")))),
        "assignedSlot" => opt_node(p, with_page(p, |pg| pg.assigned_slot(nn).filter(|sl| pg.nodes[pg.tree_root(*sl)].tag.ends_with(":open")))),
        "host" if kind == Kind::Fragment => opt_node(p, with_page(p, |pg| pg.nodes[nn].host)),
        "mode" if kind == Kind::Fragment && with_page(p, |pg| pg.is_shadow_root(nn)) => s(if with_page(p, |pg| pg.nodes[nn].tag.ends_with(":open")) { "open" } else { "closed" }),
        "delegatesFocus" | "clonable" | "serializable" if with_page(p, |pg| pg.is_shadow_root(nn)) => V::Bool(false),
        "slotAssignment" if with_page(p, |pg| pg.is_shadow_root(nn)) => s("named"),
        "slot" if elem => s(&with_page(p, |pg| pg.attr(nn, "slot").unwrap_or("").to_string())),
        // the focused element as this root's tree sees it: the host of a shadow tree it sits in, or none when it
        // isn't in this tree at all
        "activeElement" if kind == Kind::Fragment && with_page(p, |pg| pg.is_shadow_root(nn)) => opt_node(p, with_page(p, |pg| pg.holder("focus").map(|f| pg.retarget(f, nn)).filter(|f| pg.tree_root(*f) == nn))),
        "styleSheets" if with_page(p, |pg| pg.is_shadow_root(nn)) => arr(with_page(p, |pg| { let mut out = vec![]; let mut st = vec![nn]; while let Some(x) = st.pop() { if pg.nodes[x].tag == "style" { out.push(pg.text_content(x)); } st.extend(pg.nodes[x].children.iter().rev().copied()); } out }).into_iter().map(|t| sheet_value(&t)).collect()),
        "adoptedStyleSheets" if with_page(p, |pg| pg.is_shadow_root(nn)) => SHADOW_ADOPTED.with(|a| a.borrow().iter().find(|x| x.0 == p && x.1 == nn).map(|x| x.2.clone())).unwrap_or_else(|| arr(vec![])),
        "attributes" => arr(with_page(p, |pg| pg.nodes[nn].attrs.clone()).into_iter().map(|(a, b)| obj(vec![("name", s(&a)), ("value", s(&b)), ("localName", s(&a))])).collect()),
        // the document
        "documentElement" if kind == Kind::Document => opt_node(p, with_page(p, |pg| pg.document_element())),
        "body" if kind == Kind::Document => opt_node(p, with_page(p, |pg| pg.body())),
        "head" if kind == Kind::Document => opt_node(p, with_page(p, |pg| pg.head())),
        "fonts" if kind == Kind::Document => { thread_local! { static FONTS_V: RefCell<Option<V>> = const { RefCell::new(None) }; } FONTS_V.with(|x| x.borrow_mut().get_or_insert_with(fonts_value).clone()) }
        "activeElement" if kind == Kind::Document => opt_node(p, with_page(p, |pg| pg.holder("focus").map(|f| pg.retarget(f, 0)).or_else(|| pg.body()))),
        "readyState" if kind == Kind::Document => s("complete"),
        "getSelection" if kind == Kind::Document => native(move |_| Ok(selection(p))),
        "visibilityState" if kind == Kind::Document => s("visible"),
        "hidden" if kind == Kind::Document => V::Bool(false),
        "URL" | "documentURI" if kind == Kind::Document => s("app:/"),
        "location" if kind == Kind::Document => window_member(p, "location")?,
        "styleSheets" if kind == Kind::Document => arr(with_page(p, |pg| { let mut out = vec![]; let mut st = vec![0usize]; while let Some(x) = st.pop() { if pg.nodes[x].tag == "style" { out.push(pg.text_content(x)); } st.extend(pg.nodes[x].children.iter().rev().copied()); } out }).into_iter().map(|t| sheet_value(&t)).collect()),
        "adoptedStyleSheets" if kind == Kind::Document => ADOPTED.with(|a| a.borrow().iter().find(|(pp, _)| *pp == p).map(|(_, v)| v.clone())).unwrap_or_else(|| arr(vec![])),
        // boxes
        "offsetWidth" | "offsetHeight" | "offsetLeft" | "offsetTop" | "clientWidth" | "clientHeight" | "clientLeft" | "clientTop" | "scrollWidth" | "scrollHeight" | "offsetParent" => {
            let Some(b) = boxes_of(p, nn) else { return Ok(if k == "offsetParent" { V::Null } else { n(0.0) }) };
            let inline = with_page(p, |pg| pg.computed_now(nn).map_or(false, |c| c.display == "inline"));
            let [x, y, w, h] = b.border;
            let [bt, br, bb, bl] = b.borders;
            let op = b.offset_parent.and_then(|o| boxes_of(p, o).map(|ob| (o, ob)));
            // offsetLeft/Top are layout positions: the scroll offsets of the boxes between the element and its offset
            // parent (that one's included) don't move them (CSSOM View 7), as a box's place here does
            let (sx, sy) = if matches!(k, "offsetLeft" | "offsetTop") { with_page(p, |pg| { let (mut sx, mut sy) = (0.0, 0.0); let mut x = pg.nodes[nn].parent; while let Some(a) = x { sx += pg.nodes[a].scroll.0; sy += pg.nodes[a].scroll.1; if Some(a) == op.map(|o| o.0) { break; } x = pg.nodes[a].parent; } (sx, sy) }) } else { (0.0, 0.0) };
            let (x, y) = (x + sx, y + sy);
            match k {
                "offsetWidth" => n(w.round()), "offsetHeight" => n(h.round()),
                "offsetLeft" => n(op.map_or(x, |(_, ob)| x - ob.border[0] - ob.borders[3]).round()),
                "offsetTop" => n(op.map_or(y, |(_, ob)| y - ob.border[1] - ob.borders[0]).round()),
                "offsetParent" => opt_node(p, op.map(|(o, _)| o)),
                "clientWidth" => n(if inline { 0.0 } else { (w - bl - br).round() }), "clientHeight" => n(if inline { 0.0 } else { (h - bt - bb).round() }),
                "clientLeft" => n(bl), "clientTop" => n(bt),
                "scrollWidth" => n(b.scroll_size[0].round()), _ => n(b.scroll_size[1].round()),
            }
        }
        "scrollLeft" => n(with_page(p, |pg| pg.nodes[nn].scroll.0)), "scrollTop" => n(with_page(p, |pg| pg.nodes[nn].scroll.1)),
        "onclick" | "onpointerdown" | "onkeydown" | "onload" => V::Null,
        "constructor" => ctor(if elem { "HTMLElement" } else { "Node" }),
        _ => {
            // a method read as a value (el.focus passed along): bound to the node
            if NODE_METHODS.contains(&k) && node_has(node_iface(p, nn), k) && !env_lacks(k) { let (vv, kk) = (v.clone(), k.to_string()); return Ok(native(move |a| match method(&vv, &kk, a) { Some(r) => r, None => Err(type_error("not a function")) })); }
            V::Undef
        }
    })
}
/// the DOM interface a node is: which of the node methods it has (Document, ShadowRoot, DocumentFragment, Element,
/// CharacterData), as WebIDL gives them; a method another kind has reads as undefined on it, as in a browser
#[derive(Clone, Copy, PartialEq)]
pub enum Iface { Document, ShadowRoot, Fragment, Element, CharData }
pub fn node_iface(p: usize, nn: usize) -> Iface {
    with_page(p, |pg| match pg.nodes[nn].kind {
        Kind::Document => Iface::Document,
        Kind::Fragment => if pg.is_shadow_root(nn) { Iface::ShadowRoot } else { Iface::Fragment },
        Kind::Element => Iface::Element,
        Kind::Text | Kind::Comment => Iface::CharData,
    })
}
pub fn node_has(i: Iface, k: &str) -> bool {
    use Iface::*;
    // Node and EventTarget: every node
    const NODE: &[&str] = &["appendChild", "insertBefore", "removeChild", "replaceChild", "cloneNode", "contains", "getRootNode", "hasChildNodes", "compareDocumentPosition", "isSameNode", "isEqualNode", "normalize", "addEventListener", "removeEventListener", "dispatchEvent"];
    // ParentNode: documents, fragments, elements
    const PARENT: &[&str] = &["append", "prepend", "replaceChildren", "querySelector", "querySelectorAll"];
    // ChildNode: elements and character data
    const CHILD: &[&str] = &["before", "after", "remove", "replaceWith"];
    // DocumentOrShadowRoot hit-tests
    const HIT: &[&str] = &["elementFromPoint", "elementsFromPoint"];
    const DOC: &[&str] = &["createElement", "createElementNS", "createTextNode", "createComment", "createDocumentFragment", "hasFocus", "getElementsByClassName", "getElementsByTagName"];
    if NODE.contains(&k) { return true; }
    match i {
        Document => PARENT.contains(&k) || HIT.contains(&k) || DOC.contains(&k) || k == "getElementById",
        ShadowRoot => PARENT.contains(&k) || HIT.contains(&k) || k == "getElementById",
        Fragment => PARENT.contains(&k) || k == "getElementById",
        CharData => CHILD.contains(&k),
        Element => !HIT.contains(&k) && !(DOC.contains(&k) && !k.starts_with("getElementsBy")) && k != "getElementById",
    }
}
/// the class whose prototype holds a node method in a browser (Node for every node's, else its interface's)
pub fn method_home(v: &V, k: &str) -> Option<&'static str> {
    let V::Host(h) = v else { return None };
    let d = h.as_any().downcast_ref::<DomNode>()?;
    if node_has(Iface::CharData, k) && node_has(Iface::Document, k) { return Some("Node"); }
    Some(match node_iface(d.page.get(), d.node.get()) {
        Iface::Document => "Document",
        Iface::ShadowRoot => if matches!(k, "elementFromPoint" | "elementsFromPoint") { "ShadowRoot" } else { "DocumentFragment" },
        Iface::Fragment => "DocumentFragment",
        Iface::Element => "Element",
        Iface::CharData => "CharacterData",
    })
}
fn iface_methods(i: Iface) -> &'static [&'static str] {
    use std::sync::OnceLock;
    static LISTS: OnceLock<Vec<Vec<&'static str>>> = OnceLock::new();
    let ls = LISTS.get_or_init(|| [Iface::Document, Iface::ShadowRoot, Iface::Fragment, Iface::Element, Iface::CharData].iter()
        .map(|&i| { let mut v: Vec<&'static str> = NODE_METHODS.iter().copied().filter(|k| node_has(i, k)).collect(); v.sort(); v }).collect());
    &ls[i as usize]
}
const NODE_METHODS: &[&str] = &["webkitMatchesSelector", "appendChild", "append", "prepend", "insertBefore", "removeChild", "replaceChild", "remove", "replaceChildren", "replaceWith", "before", "after", "cloneNode", "contains", "getRootNode", "hasChildNodes",
    "setAttribute", "getAttribute", "removeAttribute", "hasAttribute", "toggleAttribute", "setAttributeNS", "getAttributeNS", "removeAttributeNS", "getAttributeNames", "getBoundingClientRect", "getClientRects", "querySelector", "querySelectorAll", "closest", "matches",
    "getElementById", "getElementsByClassName", "getElementsByTagName", "addEventListener", "removeEventListener", "dispatchEvent", "focus", "blur", "click", "setPointerCapture", "releasePointerCapture", "hasPointerCapture", "scrollIntoView", "scrollTo", "scrollBy",
    "select", "showPopover", "hidePopover", "togglePopover", "createElement", "createElementNS", "createTextNode", "createComment", "createDocumentFragment", "elementFromPoint", "elementsFromPoint", "hasFocus", "compareDocumentPosition", "isSameNode", "isEqualNode", "normalize", "animate", "getAnimations", "attachShadow", "assignedNodes", "assignedElements", "insertAdjacentHTML", "insertAdjacentElement", "insertAdjacentText"];

fn node_put(d: &DomNode, k: &str, x: V) -> Result<(), V> {
    let (p, nn) = (d.page.get(), d.node.get());
    let text = |x: &V| -> Result<String, V> { Ok(if matches!(x, V::Null | V::Undef) { String::new() } else { to_str(x)? }) };
    match k {
        "textContent" | "innerText" | "data" | "nodeValue" => { let t = text(&x)?; with_page(p, |pg| pg.set_text_content(nn, &t)); }
        "innerHTML" => { let t = text(&x)?; with_page(p, |pg| pg.set_inner_html(nn, &t)); }
        // outerHTML = html: the node is replaced by the parsed fragment (a node with no parent can't be)
        "outerHTML" => { let t = text(&x)?; with_page(p, |pg| -> Result<(), V> {
            let Some(par) = pg.nodes[nn].parent else { return Err(dom_error("NoModificationAllowedError", "Failed to set the 'outerHTML' property on 'Element': This element has no parent node.")) };
            let svg = pg.nodes[par].svg; let xs = pg.parse_fragment(&t, svg);
            for x in xs { let _ = pg.insert(par, x, Some(nn)); }
            pg.detach(nn); Ok(()) })?; }
        "title" if with_page(p, |pg| pg.nodes[nn].kind) == Kind::Document => { let t = text(&x)?; with_page(p, |pg| set_doc_title(pg, &t)); }
        "value" if with_page(p, |pg| crate::adapters::page::types_text(&pg.nodes[nn])) => { let t = text(&x)?; with_page(p, |pg| pg.set_field_value(nn, &t)); }
        "value" if with_page(p, |pg| pg.nodes[nn].tag == "select") => { let t = text(&x)?; with_page(p, |pg| { let opts = options_of(pg, nn); let hit = opts.iter().copied().find(|o| option_value(pg, *o) == t); for o in opts { pg.fields.entry(o).or_default().checked = Some(Some(o) == hit); } pg.mark_restyle(nn); }); }
        "selectedIndex" => { let i = to_num(&x)? as i64; with_page(p, |pg| { let opts = options_of(pg, nn); for (j, o) in opts.iter().enumerate() { pg.fields.entry(*o).or_default().checked = Some(j as i64 == i); } pg.mark_restyle(nn); }); }
        "defaultValue" => { let t = text(&x)?; with_page(p, |pg| if pg.nodes[nn].tag == "textarea" { pg.set_text_content(nn, &t) } else { pg.set_attr(nn, "value", &t) }); }
        "selectionStart" | "selectionEnd" | "selectionDirection" => with_page(p, |pg| {
            if !crate::adapters::page::types_text(&pg.nodes[nn]) { return; }
            let (a, b, back) = pg.field_selection(nn);
            let num = to_num(&x).unwrap_or(0.0).max(0.0) as usize;
            match k {
                "selectionStart" => pg.set_field_selection(nn, num, b.max(num), back),
                "selectionEnd" => pg.set_field_selection(nn, a.min(num), num, back),
                _ => pg.set_field_selection(nn, a, b, to_str(&x).unwrap_or_default() == "backward"),
            }
        }),
        "checked" if with_page(p, |pg| pg.nodes[nn].tag == "input") => { let on = truthy(&x); with_page(p, |pg| pg.set_field_checked(nn, on)); }
        "defaultChecked" => { let on = truthy(&x); with_page(p, |pg| if on { pg.set_attr(nn, "checked", "") } else { pg.remove_attr(nn, "checked") }); }
        "id" | "className" | "title" | "placeholder" | "type" | "name" | "href" | "rel" | "src" | "alt" | "role" | "popover" | "lang" | "dir" | "value" => { let t = text(&x)?; let a = if k == "className" { "class" } else { k }; with_page(p, |pg| pg.set_attr(nn, a, &t)); }
        "checked" | "disabled" | "hidden" | "readOnly" | "required" | "multiple" => { let on = truthy(&x); let a = k.to_ascii_lowercase(); with_page(p, |pg| if on { pg.set_attr(nn, &a, "") } else { pg.remove_attr(nn, &a) }); }
        "draggable" => { let on = truthy(&x); with_page(p, |pg| pg.set_attr(nn, "draggable", if on { "true" } else { "false" })); }
        "tabIndex" => { let t = to_num(&x)?; with_page(p, |pg| pg.set_attr(nn, "tabindex", &format!("{}", t as i64))); }
        "scrollLeft" | "scrollTop" => {
            let t = to_num(&x)?;
            // a box the test drew itself (its own getBoundingClientRect): the page knows no extent to clamp the offset
            // to, so it keeps what was set, as a page with that box would scroll
            if !layout_on() || d.expando.borrow().iter().any(|(kk, _)| kk == "getBoundingClientRect" || kk == "\0get:getBoundingClientRect") { with_page(p, |pg| { let s0 = &mut pg.nodes[nn].scroll; if k == "scrollLeft" { s0.0 = t; } else { s0.1 = t; } pg.scrolled(); }); return Ok(()); }
            layout(p);
            let _ = with_page(p, |pg| { let b = pg.boxes_now(nn).unwrap_or_default(); let (cw, ch) = (b.border[2] - b.borders[1] - b.borders[3], b.border[3] - b.borders[0] - b.borders[2]);
                let s0 = &mut pg.nodes[nn].scroll; let was = *s0; if k == "scrollLeft" { s0.0 = t.clamp(0.0, (b.scroll_size[0] - cw).max(0.0)); } else { s0.1 = t.clamp(0.0, (b.scroll_size[1] - ch).max(0.0)); } let moved = *s0 != was; pg.scrolled(); moved })
                // a scroll offset that changed gets its scroll event on the next frame
                .then(|| fire_later(p, nn, "scroll"));
        }
        "style" => { let t = text(&x)?; with_page(p, |pg| pg.set_style_text(nn, &t)); }
        "adoptedStyleSheets" if with_page(p, |pg| pg.is_shadow_root(nn)) => {
            SHADOW_ADOPTED.with(|a| { let mut a = a.borrow_mut(); a.retain(|y| !(y.0 == p && y.1 == nn)); a.push((p, nn, x.clone())); });
            let texts: Vec<String> = spread(&x).iter().map(|sh| to_str(&property(sh, &s("__text")).unwrap_or(V::Undef)).unwrap_or_default()).collect();
            with_page(p, |pg| { pg.shadow_adopted.retain(|y| y.0 != nn); pg.shadow_adopted.push((nn, texts.iter().map(|t| crate::adapters::page_sheets::sheet_for(t)).collect())); pg.restyle(); });
        }
        "adoptedStyleSheets" => { ADOPTED.with(|a| { let mut a = a.borrow_mut(); a.retain(|(pp, _)| *pp != p); a.push((p, x.clone())); }); let texts: Vec<String> = spread(&x).iter().map(|sh| to_str(&property(sh, &s("__text")).unwrap_or(V::Undef)).unwrap_or_default()).collect(); with_page(p, |pg| { pg.extra_sheets = texts.iter().map(|t| crate::adapters::page_sheets::sheet_for(t)).collect(); pg.restyle(); }); }
        _ => { { let mut e = d.expando.borrow_mut(); e.retain(|(kk, _)| kk != k); e.push((k.into(), x)); } suspect(&node_value(p, nn)); }
    }
    Ok(())
}

fn node_list(p: usize, args: &[V]) -> Result<Vec<usize>, V> {
    let mut out = vec![];
    for a in args { match node_of(a) { Some((_, x)) => out.push(x), None => { let t = to_str(a)?; out.push(with_page(p, |pg| pg.create_text(&t))); } } }
    Ok(out)
}
fn insert(p: usize, parent: usize, child: usize, before: Option<usize>) -> Result<(), V> {
    with_page(p, |pg| pg.insert(parent, child, before)).map_err(|e| dom_error(e, if e == "NotFoundError" { "The node before which the new node is to be inserted is not a child of this node." } else { "The new child element contains the parent." }))
}

fn node_method(d: &DomNode, v: &V, k: &str, args: &[V]) -> R {
    let (p, nn) = (d.page.get(), d.node.get());
    if NODE_METHODS.contains(&k) && (!node_has(node_iface(p, nn), k) || env_lacks(k)) { return Err(type_error(&format!("{k} is not a function"))); }
    let a = |i: usize| arg(args, i);
    let other = |i: usize, what: &str| -> Result<usize, V> { let (pp, x) = need_node(&a(i), what)?; if pp != p { adopt(pp, x, p) } else { Ok(x) } };
    Ok(match k {
        "appendChild" => { let c = other(0, "appendChild")?; insert(p, nn, c, None)?; a(0) }
        "insertBefore" => { let c = other(0, "insertBefore")?; let b = match a(1) { V::Null | V::Undef => None, x => Some(need_node(&x, "insertBefore")?.1) }; insert(p, nn, c, b)?; a(0) }
        "removeChild" => { let (_, c) = need_node(&a(0), "removeChild")?; if with_page(p, |pg| pg.nodes[c].parent) != Some(nn) { return Err(dom_error("NotFoundError", "The node to be removed is not a child of this node.")); } blur_if_inside(p, c); with_page(p, |pg| pg.detach(c)); a(0) }
        "replaceChild" => { let nw = other(0, "replaceChild")?; let (_, old) = need_node(&a(1), "replaceChild")?; insert(p, nn, nw, Some(old))?; with_page(p, |pg| pg.detach(old)); a(1) }
        "remove" => { blur_if_inside(p, nn); with_page(p, |pg| pg.detach(nn)); V::Undef }
        "append" => { for c in node_list(p, args)? { insert(p, nn, c, None)?; } V::Undef }
        "prepend" => { let first = with_page(p, |pg| pg.nodes[nn].children.first().copied()); for c in node_list(p, args)? { insert(p, nn, c, first)?; } V::Undef }
        "replaceChildren" => { let new = node_list(p, args)?; for c in with_page(p, |pg| pg.nodes[nn].children.clone()) { with_page(p, |pg| pg.detach(c)); } for c in new { insert(p, nn, c, None)?; } V::Undef }
        "before" | "after" | "replaceWith" => {
            let Some(parent) = with_page(p, |pg| pg.nodes[nn].parent) else { return Ok(V::Undef) };
            let new = node_list(p, args)?;
            let anchor = if k == "after" { with_page(p, |pg| { let l = &pg.nodes[parent].children; l.iter().position(|c| *c == nn).and_then(|i| l.get(i + 1).copied()) }) } else { Some(nn) };
            for c in new { insert(p, parent, c, anchor)?; }
            if k == "replaceWith" { with_page(p, |pg| pg.detach(nn)); }
            V::Undef
        }
        // insertAdjacentHTML/Element/Text(position, x): beforebegin, afterbegin, beforeend, afterend
        "insertAdjacentHTML" | "insertAdjacentElement" | "insertAdjacentText" => {
            let pos = to_str(&a(0))?.to_ascii_lowercase();
            let (parent, anchor) = with_page(p, |pg| { let par = pg.nodes[nn].parent; match pos.as_str() {
                "beforebegin" => (par, Some(nn)), "afterend" => (par, par.and_then(|pr| { let l = &pg.nodes[pr].children; l.iter().position(|c| *c == nn).and_then(|i| l.get(i + 1).copied()) })),
                "afterbegin" => (Some(nn), pg.nodes[nn].children.first().copied()), "beforeend" => (Some(nn), None), _ => (None, None) } });
            if !matches!(pos.as_str(), "beforebegin" | "afterend" | "afterbegin" | "beforeend") { return Err(dom_error("SyntaxError", &format!("Failed to execute '{k}' on 'Element': The value provided ('{pos}') is not one of 'beforeBegin', 'afterBegin', 'beforeEnd', or 'afterEnd'."))); }
            let Some(parent) = parent else { return Ok(if k == "insertAdjacentElement" { V::Null } else { V::Undef }) };
            let new = match k {
                "insertAdjacentHTML" => { let t = to_str(&a(1))?; let svg = with_page(p, |pg| pg.nodes[parent].svg); with_page(p, |pg| pg.parse_fragment(&t, svg)) }
                "insertAdjacentText" => { let t = to_str(&a(1))?; vec![with_page(p, |pg| pg.create_text(&t))] }
                _ => vec![other(1, "insertAdjacentElement")?],
            };
            for c in new { insert(p, parent, c, anchor)?; }
            if k == "insertAdjacentElement" { a(1) } else { V::Undef }
        }
        "cloneNode" => { let deep = truthy(&a(0)); node_value(p, with_page(p, |pg| pg.clone_node(nn, deep))) }
        "contains" => match a(0) { V::Null | V::Undef => V::Bool(false), x => { let (pp, c) = need_node(&x, "contains")?; V::Bool(pp == p && with_page(p, |pg| pg.contains(nn, c))) } },
        // {composed: true} goes on from a shadow root through its host to the document
        "getRootNode" => { let composed = truthy(&property(&a(0), &s("composed")).unwrap_or(V::Undef)); node_value(p, with_page(p, |pg| { let mut r = pg.tree_root(nn); while composed { match pg.nodes[r].host { Some(h) => r = pg.tree_root(h), None => break } } r })) }
        "attachShadow" => {
            let mode = to_str(&property(&a(0), &s("mode")).unwrap_or(V::Undef)).unwrap_or_default();
            if mode != "open" && mode != "closed" { return Err(type_error("Failed to execute 'attachShadow' on 'Element': The provided value is not a valid enum value of type ShadowRootMode.")); }
            match with_page(p, |pg| if pg.nodes[nn].kind == Kind::Element { pg.attach_shadow(nn, &mode) } else { Err("NotSupportedError") }) {
                Ok(r) => node_value(p, r),
                Err(e) => return Err(dom_error(e, "Failed to execute 'attachShadow' on 'Element': This element does not support attachShadow")),
            }
        }
        "assignedNodes" | "assignedElements" => {
            let flatten = truthy(&property(&a(0), &s("flatten")).unwrap_or(V::Undef));
            let xs = with_page(p, |pg| { let a = pg.assigned_nodes(nn); if a.is_empty() && flatten { pg.nodes[nn].children.clone() } else { a } });
            arr(xs.into_iter().filter(|x| k == "assignedNodes" || with_page(p, |pg| pg.nodes[*x].kind == Kind::Element)).map(|x| node_value(p, x)).collect())
        }
        "hasChildNodes" => V::Bool(with_page(p, |pg| !pg.nodes[nn].children.is_empty())),
        "isSameNode" => V::Bool(node_of(&a(0)) == Some((p, nn))),
        // the same kind, name, attributes (in any order), text and children, each equal in turn (DOM's "equals")
        "isEqualNode" => match node_of(&a(0)) {
            Some((op, on)) => {
                fn shape(pg: &Page, n: usize) -> (Kind, String, Vec<(String, String)>, String, Vec<usize>) { let x = &pg.nodes[n]; let mut at = x.attrs.clone(); at.sort(); (x.kind, x.tag.clone(), at, x.text.clone(), x.children.clone()) }
                fn equal(pa: usize, a: usize, pb: usize, b: usize) -> bool {
                    let (sa, sb) = (with_page(pa, |pg| shape(pg, a)), with_page(pb, |pg| shape(pg, b)));
                    sa.0 == sb.0 && sa.1 == sb.1 && sa.2 == sb.2 && sa.3 == sb.3 && sa.4.len() == sb.4.len() && sa.4.iter().zip(&sb.4).all(|(x, y)| equal(pa, *x, pb, *y))
                }
                V::Bool(equal(p, nn, op, on))
            }
            None => V::Bool(false),
        },
        "compareDocumentPosition" => { let (_, o) = need_node(&a(0), "compareDocumentPosition")?; n(with_page(p, |pg| if pg.contains(nn, o) && o != nn { 20.0 } else if pg.contains(o, nn) && o != nn { 10.0 } else if o == nn { 0.0 } else { 4.0 })) }
        "normalize" => V::Undef,
        "setAttribute" | "setAttributeNS" => { let off = if k == "setAttributeNS" { 1 } else { 0 }; let (name, val) = (to_str(&a(off))?, to_str(&a(off + 1))?); let name = name.rsplit(':').next().unwrap_or(&name).to_string(); with_page(p, |pg| pg.set_attr(nn, &name, &val)); V::Undef }
        "getAttribute" | "getAttributeNS" => { let name = attr_name(p, nn, to_str(&a(if k == "getAttributeNS" { 1 } else { 0 }))?); with_page(p, |pg| if name == "style" { let t = pg.style_text(nn); if t.is_empty() { pg.attr(nn, "style").map(s).unwrap_or(V::Null) } else { s(&t) } } else { crate::adapters::page_css::Tree::attr(pg, nn, &name).map(s).unwrap_or(V::Null) }) }
        "removeAttribute" | "removeAttributeNS" => { let name = attr_name(p, nn, to_str(&a(if k == "removeAttributeNS" { 1 } else { 0 }))?); with_page(p, |pg| pg.remove_attr(nn, &name)); V::Undef }
        "hasAttribute" => { let name = attr_name(p, nn, to_str(&a(0))?); V::Bool(with_page(p, |pg| pg.nodes[nn].attrs.iter().any(|(x, _)| *x == name))) }
        "toggleAttribute" => { let name = attr_name(p, nn, to_str(&a(0))?); let has = with_page(p, |pg| pg.nodes[nn].attrs.iter().any(|(x, _)| *x == name)); let want = match a(1) { V::Undef => !has, x => truthy(&x) }; with_page(p, |pg| if want { if !has { pg.set_attr(nn, &name, "") } } else { pg.remove_attr(nn, &name) }); V::Bool(want) }
        "getAttributeNames" => arr(with_page(p, |pg| pg.nodes[nn].attrs.iter().map(|(x, _)| s(x)).collect())),
        "getBoundingClientRect" => rect_value(boxes_of(p, nn).map(|b| b.border).unwrap_or([0.0; 4])),
        "getClientRects" => arr(boxes_of(p, nn).map(|b| vec![rect_value(b.border)]).unwrap_or_default()),
        "querySelector" | "querySelectorAll" | "getElementsByClassName" | "getElementsByTagName" => {
            let q = to_str(&a(0))?;
            let sel = match k { "getElementsByClassName" => q.split_whitespace().map(|c| format!(".{c}")).collect::<String>(), "getElementsByTagName" => q.clone(), _ => q.clone() };
            let found = with_page(p, |pg| pg.query(nn, &sel, k == "querySelector")).map_err(|_| dom_error("SyntaxError", &format!("'{sel}' is not a valid selector")))?;
            // getElementsBy* lists are live; querySelectorAll's is a snapshot
            if k == "querySelector" { opt_node(p, found.first().copied()) } else if k == "querySelectorAll" { collection(found.into_iter().map(|x| node_value(p, x)).collect()) } else { live_list(p, nn, &if k == "getElementsByClassName" { format!("class:{q}") } else { format!("tag:{q}") }) }
        }
        "getElementById" => { let id = to_str(&a(0))?; opt_node(p, with_page(p, |pg| pg.query(nn, &format!("[id=\"{}\"]", id.replace('"', "\\\"")), true).ok().and_then(|l| l.first().copied()))) }
        "closest" => { let q = to_str(&a(0))?; opt_node(p, with_page(p, |pg| pg.closest(nn, &q)).map_err(|_| dom_error("SyntaxError", "not a valid selector"))?) }
        "matches" | "webkitMatchesSelector" => { let q = to_str(&a(0))?; V::Bool(with_page(p, |pg| pg.matches_selector(nn, &q)).map_err(|_| dom_error("SyntaxError", "not a valid selector"))?) }
        "addEventListener" => add_listener(p, nn, args)?,
        "removeEventListener" => remove_listener(p, nn, args)?,
        "dispatchEvent" => V::Bool(dispatch(p, nn, &a(0))?),
        "focus" => { focus(p, Some(nn))?; V::Undef }
        "blur" => { if with_page(p, |pg| pg.holder("focus")) == Some(nn) { focus(p, None)?; } V::Undef }
        "click" => { crate::adapters::page_edit::click(p, nn, Box::new(move || { let ev = make_event("MouseEvent", "click", &obj(vec![("bubbles", V::Bool(true)), ("cancelable", V::Bool(true)), ("composed", V::Bool(true))])); dispatch(p, nn, &ev) }))?; V::Undef }
        "setPointerCapture" => { let id = to_num(&a(0))? as i64; CAPTURE.with(|c| { let mut c = c.borrow_mut(); c.retain(|x| !(x.0 == p && x.1 == id)); c.push((p, id, nn)); }); V::Undef }
        "releasePointerCapture" => { let id = to_num(&a(0))? as i64; CAPTURE.with(|c| c.borrow_mut().retain(|x| !(x.0 == p && x.1 == id && x.2 == nn))); V::Undef }
        "hasPointerCapture" => { let id = to_num(&a(0))? as i64; V::Bool(CAPTURE.with(|c| c.borrow().iter().any(|x| x.0 == p && x.1 == id && x.2 == nn))) }
        "scrollIntoView" => {
            // scrollIntoView(true|false) or ({block, inline})
            let (block, inline) = match a(0) { V::Bool(false) => ("end".to_string(), "nearest".to_string()), V::Obj(_) => { let o = a(0); let g = |k: &str, d: &str| match property(&o, &s(k)) { Ok(V::Undef) | Err(_) => d.to_string(), Ok(v) => to_str(&v).unwrap_or_else(|_| d.into()) }; (g("block", "start"), g("inline", "nearest")) } _ => ("start".into(), "nearest".into()) };
            scroll_into_view(p, nn, &block, &inline); V::Undef
        }
        "scrollTo" | "scrollBy" => {
            let (mut x, mut y) = with_page(p, |pg| pg.nodes[nn].scroll);
            let (dx, dy) = match a(0) { V::Obj(_) => (to_num(&property(&a(0), &s("left"))?).ok(), to_num(&property(&a(0), &s("top"))?).ok()), x0 => (to_num(&x0).ok(), to_num(&a(1)).ok()) };
            if k == "scrollTo" { if let Some(v0) = dx { x = v0; } if let Some(v0) = dy { y = v0; } } else { x += dx.unwrap_or(0.0); y += dy.unwrap_or(0.0); }
            node_put(d, "scrollLeft", n(x))?; node_put(d, "scrollTop", n(y))?; V::Undef
        }
        // a text control's selection from script (no events but select/selectionchange, as a browser's)
        "select" if with_page(p, |pg| crate::adapters::page::types_text(&pg.nodes[nn])) => { with_page(p, |pg| { let l = crate::adapters::page::u16_len(&pg.field_value(nn)); pg.set_field_selection(nn, 0, l, false); }); dispatch(p, nn, &make_event("Event", "select", &obj(vec![("bubbles", V::Bool(true))])))?; V::Undef }
        "select" => V::Undef,
        "setSelectionRange" => { let (st, en) = (to_num(&a(0)).unwrap_or(0.0).max(0.0) as usize, to_num(&a(1)).unwrap_or(0.0).max(0.0) as usize); let back = to_str(&a(2)).unwrap_or_default() == "backward"; with_page(p, |pg| if crate::adapters::page::types_text(&pg.nodes[nn]) { pg.set_field_selection(nn, st.min(en), en, back) }); V::Undef }
        "setRangeText" => { let t = to_str(&a(0))?; let range = match (a(1), a(2)) { (V::Undef, _) => None, (x, y) => Some((to_num(&x)?.max(0.0) as usize, to_num(&y)?.max(0.0) as usize)) }; let mode = to_str(&a(3)).unwrap_or_else(|_| "preserve".into()); if let Some((s0, e0)) = range { if s0 > e0 { return Err(dom_error("IndexSizeError", "The start offset is greater than the end offset.")); } } crate::adapters::page_edit::set_range_text(p, nn, &t, range, &mode); V::Undef }
        "checkValidity" | "reportValidity" => V::Bool(true),
        "setCustomValidity" => V::Undef,
        "requestSubmit" => { if with_page(p, |pg| pg.nodes[nn].tag == "form") { crate::adapters::page_edit::submit(p, nn, match a(0) { V::Undef | V::Null => None, x => Some(need_node(&x, "requestSubmit")?.1) })?; } V::Undef }
        "reset" if with_page(p, |pg| pg.nodes[nn].tag == "form") => { crate::adapters::page_edit::reset(p, nn)?; V::Undef }
        "submit" if with_page(p, |pg| pg.nodes[nn].tag == "form") => V::Undef,
        "showPopover" | "hidePopover" | "togglePopover" => { let on = match k { "showPopover" => true, "hidePopover" => false, _ => !with_page(p, |pg| pg.states.iter().any(|(x, st)| *x == nn && st == "popover-open")) }; with_page(p, |pg| pg.set_state(nn, "popover-open", on)); V::Undef }
        "animate" => obj(vec![("cancel", native(|_| Ok(V::Undef))), ("finish", native(|_| Ok(V::Undef))), ("onfinish", V::Null)]),
        "getAnimations" => arr(vec![]),
        // the document's
        "createElement" => { let t = to_str(&a(0))?; node_value(p, with_page(p, |pg| pg.create_element(&t, false))) }
        "createElementNS" => { let ns = to_str(&a(0)).unwrap_or_default(); let t = to_str(&a(1))?; let svg = ns.contains("svg"); node_value(p, with_page(p, |pg| pg.create_element(&t, svg))) }
        "createTextNode" => { let t = to_str(&a(0))?; node_value(p, with_page(p, |pg| pg.create_text(&t))) }
        "createComment" => { let t = to_str(&a(0))?; node_value(p, with_page(p, |pg| pg.create_comment(&t))) }
        "createDocumentFragment" => node_value(p, with_page(p, |pg| pg.create_fragment())),
        "createRange" => range_value(p),
        // hit testing from a document or a shadow root: what lies in a shadow tree below shows as its host there
        "elementFromPoint" | "elementsFromPoint" if !layout_on() => if k == "elementFromPoint" { V::Null } else { arr(vec![]) },
        "elementFromPoint" => { let (x, y) = (to_num(&a(0))?, to_num(&a(1))?); let f = fonts(); opt_node(p, with_page(p, |pg| pg.element_from_point(x, y, &*f).map(|e| pg.retarget(e, nn)).filter(|e| pg.tree_root(*e) == pg.tree_root(nn)))) }
        "elementsFromPoint" => { let (x, y) = (to_num(&a(0))?, to_num(&a(1))?); let f = fonts(); arr(with_page(p, |pg| { let mut out: Vec<usize> = vec![]; for e in pg.elements_from_point(x, y, &*f) { let e = pg.retarget(e, nn); if pg.tree_root(e) == pg.tree_root(nn) && !out.contains(&e) { out.push(e); } } out }).into_iter().map(|e| node_value(p, e)).collect()) }
        "hasFocus" => V::Bool(true),
        _ => {
            // an expando function (el.myHandler = fn; el.myHandler())
            if let Some(f) = d.expando.borrow().iter().find(|(kk, _)| kk == k).map(|x| x.1.clone()) { return call_this(&f, v, args); }
            return Err(type_error(&format!("{k} is not a function")));
        }
    })
}

/// a node of another page moved into this one (a pop-out takes a group's elements): copied with its subtree, its
/// values kept pointing at the copy
fn adopt(from: usize, node: usize, to: usize) -> Result<usize, V> {
    fn copy(from: usize, node: usize, to: usize, map: &mut Vec<(usize, usize)>) -> usize {
        let n0 = with_page(from, |pg| pg.nodes[node].clone());
        let id = with_page(to, |pg| { let mut c = n0.clone(); c.parent = None; c.children = vec![]; pg.nodes.push(c); pg.changed(); pg.nodes.len() - 1 });
        map.push((node, id));
        for ch in n0.children { let k = copy(from, ch, to, map); with_page(to, |pg| pg.append(id, k)); }
        id
    }
    with_page(from, |pg| pg.detach(node));
    let mut map = vec![];
    let id = copy(from, node, to, &mut map);
    // the same values now stand for the moved nodes (identity kept across windows); listeners move with them
    HANDLES.with(|h| { let mut h = h.borrow_mut(); for (old, new) in &map { if let Some(v) = h.remove(&(from, *old)) { if let Some(dn) = node_host(&v) { dn.page.set(to); dn.node.set(*new); } h.insert((to, *new), v); } } });
    LISTENERS.with(|l| { let mut l = l.borrow_mut(); for (old, nw) in &map { if let Some(mut v) = l.remove(&(from, *old)) { for x in v.iter_mut() { x.page = to; x.node = *nw; } l.entry((to, *nw)).or_default().extend(v); } } });
    Ok(id)
}
fn node_host(v: &V) -> Option<&DomNode> { if let V::Host(h) = v { h.as_any().downcast_ref::<DomNode>() } else { None } }

fn blur_if_inside(p: usize, nn: usize) { let f = with_page(p, |pg| pg.holder("focus")); if let Some(f) = f { if with_page(p, |pg| pg.contains(nn, f)) { with_page(p, |pg| pg.set_state(f, "focus", false)); with_page(p, |pg| pg.set_state(f, "focus-visible", false)); } } }

/// scrollIntoView(options): every scrolling ancestor, innermost first, brings the element in by `block` (start, center,
/// end, nearest; start by default) and `inline` (nearest by default), each offset kept inside its scroll range; the
/// ones that moved get a scroll event on the next frame, as a browser's
fn scroll_into_view(p: usize, nn: usize, block: &str, inline: &str) {
    let Some(b) = boxes_of(p, nn) else { return };
    let (mut ex, mut ey) = (b.border[0], b.border[1]);
    let (ew, eh) = (b.border[2], b.border[3]);
    let mut x = with_page(p, |pg| pg.nodes[nn].parent);
    let want = |how: &str, at: f64, size: f64, lo: f64, hi: f64| -> f64 {
        match how {
            "start" => at - lo,
            "end" => at + size - hi,
            "center" => at + size / 2.0 - (lo + hi) / 2.0,
            // nearest: nothing when it is inside; else the nearer edge (the start edge when it is larger than the box)
            _ => if at >= lo && at + size <= hi { 0.0 } else if at < lo || size > hi - lo { at - lo } else { at + size - hi },
        }
    };
    while let Some(anc) = x {
        let scrolls = with_page(p, |pg| pg.nodes[anc].kind == Kind::Element && pg.computed_now(anc).map_or(false, |c| c.overflow_x != "visible" || c.overflow_y != "visible"));
        if scrolls { if let Some(ab) = boxes_of(p, anc) {
            let (left, top) = (ab.border[0] + ab.borders[3], ab.border[1] + ab.borders[0]);
            let (cw, ch) = (ab.border[2] - ab.borders[1] - ab.borders[3], ab.border[3] - ab.borders[0] - ab.borders[2]);
            let moved = with_page(p, |pg| {
                let s0 = pg.nodes[anc].scroll;
                let nx = (s0.0 + want(inline, ex, ew, left, left + cw)).clamp(0.0, (ab.scroll_size[0] - cw).max(0.0));
                let ny = (s0.1 + want(block, ey, eh, top, top + ch)).clamp(0.0, (ab.scroll_size[1] - ch).max(0.0));
                if (nx, ny) != s0 { pg.nodes[anc].scroll = (nx, ny); pg.scrolled(); }
                (nx - s0.0, ny - s0.1)
            });
            if moved != (0.0, 0.0) { ex -= moved.0; ey -= moved.1; fire_later(p, anc, "scroll"); }
        } }
        x = with_page(p, |pg| pg.nodes[anc].parent);
    }
}

fn style_member(st: &StyleDecl, k: &str) -> R {
    Ok(match k {
        "cssText" => s(&with_page(st.page, |p| p.style_text(st.node))),
        "length" => n(with_page(st.page, |p| p.nodes[st.node].style.len()) as f64),
        "setProperty" | "removeProperty" | "getPropertyValue" | "getPropertyPriority" | "item" => { let (pp, nn, kk) = (st.page, st.node, k.to_string()); native(move |a| method(&part_of(pp, nn, 1, || V::Undef), &kk, a).unwrap()) }
        _ => s(&with_page(st.page, |p| p.style_get(st.node, &css_name(k)))),
    })
}
fn class_member(c: &ClassList, k: &str) -> R {
    Ok(match k {
        "length" => n(with_page(c.page, |p| p.classes(c.node).len()) as f64),
        "value" => s(&with_page(c.page, |p| p.classes(c.node).join(" "))),
        _ if k.chars().all(|x| x.is_ascii_digit()) && !k.is_empty() => { let i: usize = k.parse().unwrap(); with_page(c.page, |p| p.classes(c.node).get(i).map(|x| s(x)).unwrap_or(V::Undef)) }
        _ => { let (pp, nn, kk) = (c.page, c.node, k.to_string()); native(move |a| method(&V::Host(Rc::new(ClassList { page: pp, node: nn })), &kk, a).unwrap()) }
    })
}
fn computed_prop(c: &ComputedDecl, prop: &str) -> R {
    let f = fonts();
    let val = with_page(c.page, |p| { let comp = p.computed(c.node, &*f).or_else(|| if layout_on() { None } else { p.detached_style(c.node) }); let b = p.boxes_now(c.node);
        comp.map(|cs| match prop {
            // used values: a box's width and height as laid out
            "width" => b.map(|b| format!("{}px", style::num_text(b.border[2] - b.borders[1] - b.borders[3] - b.padding[1] - b.padding[3]))).unwrap_or_else(|| "auto".into()),
            "height" => b.map(|b| format!("{}px", style::num_text(b.border[3] - b.borders[0] - b.borders[2] - b.padding[0] - b.padding[2]))).unwrap_or_else(|| "auto".into()),
            // a positioned box's inset percentages resolve to px against its containing block (CSSOM's resolved value)
            "top" | "right" | "bottom" | "left" if cs.position != "static" => {
                let i = ["top", "right", "bottom", "left"].iter().position(|k| *k == prop).unwrap();
                match &cs.inset[i] { style::Len::Pct(q) => { let (w, h) = p.cb_size(c.node); format!("{}px", style::num_text(q / 100.0 * if i % 2 == 0 { h } else { w })) } _ => style::computed_text(&cs, prop).unwrap_or_else(|| "auto".into()) }
            }
            // the transition longhands, read from the shorthand and longhands together, one entry per property
            "transition-property" | "transition-duration" | "transition-delay" | "transition-timing-function" => {
                let list = page::transitions_of(&cs);
                if list.is_empty() { style::initial_text(&cs, prop).unwrap_or_default() } else {
                    list.iter().map(|(pr, d, dl, e)| match prop {
                        "transition-property" => pr.clone(),
                        "transition-duration" => format!("{}s", style::num_text(d / 1000.0)),
                        "transition-delay" => format!("{}s", style::num_text(dl / 1000.0)),
                        _ => page::ease_text(*e),
                    }).collect::<Vec<_>>().join(", ")
                }
            }
            // outlines resolve their shorthand and longhands together; a property nothing set answers its initial value
            "outline" | "outline-style" | "outline-width" | "outline-color" | "outline-offset" => style::initial_text(&cs, prop).unwrap_or_default(),
            _ => style::computed_text(&cs, prop).or_else(|| page::other(&cs, prop)).or_else(|| style::initial_text(&cs, prop)).unwrap_or_default(),
        }).unwrap_or_default() });
    Ok(s(&val))
}
fn computed_member(c: &ComputedDecl, k: &str) -> R {
    match k {
        "getPropertyValue" | "getPropertyPriority" => { let (pp, nn, kk) = (c.page, c.node, k.to_string()); Ok(native(move |a| method(&V::Host(Rc::new(ComputedDecl { page: pp, node: nn })), &kk, a).unwrap())) }
        _ => computed_prop(c, &css_name(k)),
    }
}

// ---- events ------------------------------------------------------------------------------------------------------------
// an element's style, classList and dataset objects (kind 0, 1, 2), made once
thread_local! {
    /// the script objects for element parts (style, classList, dataset ...), by (page, node, kind): looked up on every
    /// part access, so a hash map (a list scanned here grew with every part ever made)
    static PARTS: RefCell<std::collections::HashMap<(usize, usize, u8), V>> = RefCell::new(std::collections::HashMap::new());
}
fn part_of(p: usize, nn: usize, kind: u8, make: impl FnOnce() -> V) -> V {
    if let Some(v) = PARTS.with(|x| x.borrow().get(&(p, nn, kind)).cloned()) { return v; }
    let v = make();
    PARTS.with(|x| x.borrow_mut().insert((p, nn, kind), v.clone()));
    v
}
// ---- the selection -------------------------------------------------------------------------------------------------
thread_local! { static SELECTIONS: RefCell<Vec<(usize, V)>> = const { RefCell::new(Vec::new()) }; }
/// a page's Selection (getSelection): one object per page. The page's text is drawn by the shell, which keeps no DOM
/// range, so it holds none until a script adds one
fn selection(p: usize) -> V {
    if let Some(v) = SELECTIONS.with(|x| x.borrow().iter().find(|y| y.0 == p).map(|y| y.1.clone())) { return v; }
    let ranges: Rc<RefCell<Vec<V>>> = Rc::new(RefCell::new(vec![]));
    let sel = obj(vec![]);
    let (r1, r2, r3, r4) = (ranges.clone(), ranges.clone(), ranges.clone(), ranges.clone());
    let sync = { let sel = sel.clone(); move |rs: &Vec<V>| { let n0 = rs.len(); let _ = put(&sel, &s("rangeCount"), n(n0 as f64)); let _ = put(&sel, &s("isCollapsed"), V::Bool(n0 == 0)); let _ = put(&sel, &s("type"), s(if n0 == 0 { "None" } else { "Range" })); } };
    let (s1, s2, s3) = (sync.clone(), sync.clone(), sync.clone());
    for (k, f) in [
        ("removeAllRanges", native(move |_| { r1.borrow_mut().clear(); s1(&r1.borrow()); Ok(V::Undef) })),
        ("empty", native(move |_| { r4.borrow_mut().clear(); s3(&r4.borrow()); Ok(V::Undef) })),
        ("addRange", native(move |a| { let mut rs = r2.borrow_mut(); if rs.is_empty() { rs.push(arg(a, 0)); } s2(&rs); Ok(V::Undef) })),
        ("getRangeAt", native(move |a| { let i = to_num(&arg(a, 0)).unwrap_or(0.0); r3.borrow().get(i as usize).cloned().filter(|_| i >= 0.0).ok_or_else(|| dom_error("IndexSizeError", &format!("Failed to execute 'getRangeAt' on 'Selection': {i} is not a valid index."))) })),
        ("toString", native(|_| Ok(s("")))),
        ("collapse", native(|_| Ok(V::Undef))), ("selectAllChildren", native(|_| Ok(V::Undef))), ("removeRange", native(|_| Ok(V::Undef))),
    ] { let _ = put(&sel, &s(k), f); }
    for (k, x) in [("anchorNode", V::Null), ("focusNode", V::Null), ("anchorOffset", n(0.0)), ("focusOffset", n(0.0))] { let _ = put(&sel, &s(k), x); }
    sync(&ranges.borrow());
    SELECTIONS.with(|x| x.borrow_mut().push((p, sel.clone())));
    sel
}
/// a style sheet as document.styleSheets lists it
fn sheet_value(t: &str) -> V { obj(vec![("href", V::Null), ("type", s("text/css")), ("cssRules", arr(crate::adapters::page_css::split_top(t, '}').into_iter().filter(|r| !r.trim().is_empty()).map(|r| obj(vec![("cssText", s(&format!("{}}}", r.trim())))])).collect()))]) }
thread_local! { static SHADOW_ADOPTED: RefCell<Vec<(usize, usize, V)>> = const { RefCell::new(Vec::new()) }; }
/// a new event of an interface (MouseEvent ...) and type, its fields from an init dictionary
pub fn make_event(class: &str, t: &str, init: &V) -> V {
    let mut fields: Vec<(String, V)> = vec![("type".into(), s(t)), ("bubbles".into(), V::Bool(false)), ("cancelable".into(), V::Bool(false)), ("composed".into(), V::Bool(false)), ("isTrusted".into(), V::Bool(false)),
        ("timeStamp".into(), n(crate::bridge::clock_ms())), ("eventPhase".into(), n(0.0)), ("target".into(), V::Null), ("currentTarget".into(), V::Null), ("defaultPrevented".into(), V::Bool(false))];
    let defaults: &[(&str, V)] = &[];
    let _ = defaults;
    if matches!(class, "MouseEvent" | "PointerEvent" | "DragEvent" | "WheelEvent") {
        for k in ["clientX", "clientY", "screenX", "screenY", "pageX", "pageY", "offsetX", "offsetY", "movementX", "movementY", "button", "buttons", "detail"] { fields.push((k.into(), n(0.0))); }
        for k in ["ctrlKey", "shiftKey", "altKey", "metaKey"] { fields.push((k.into(), V::Bool(false))); }
        fields.push(("relatedTarget".into(), V::Null));
    }
    if class == "PointerEvent" { fields.extend([("pointerId".into(), n(1.0)), ("pointerType".into(), s("mouse")), ("isPrimary".into(), V::Bool(true)), ("width".into(), n(1.0)), ("height".into(), n(1.0)), ("pressure".into(), n(0.0))]); }
    if class == "KeyboardEvent" { fields.extend([("key".into(), s("")), ("code".into(), s("")), ("repeat".into(), V::Bool(false)), ("ctrlKey".into(), V::Bool(false)), ("shiftKey".into(), V::Bool(false)), ("altKey".into(), V::Bool(false)), ("metaKey".into(), V::Bool(false))]); }
    if class == "WheelEvent" { fields.extend([("deltaX".into(), n(0.0)), ("deltaY".into(), n(0.0)), ("deltaZ".into(), n(0.0)), ("deltaMode".into(), n(0.0))]); }
    if class == "DragEvent" { fields.push(("dataTransfer".into(), V::Null)); }
    if class == "InputEvent" { fields.extend([("data".into(), V::Null), ("inputType".into(), s("")), ("isComposing".into(), V::Bool(false)), ("dataTransfer".into(), V::Null)]); }
    if class == "CompositionEvent" { fields.push(("data".into(), s(""))); }
    if class == "ClipboardEvent" { fields.push(("clipboardData".into(), V::Null)); }
    if class == "SubmitEvent" { fields.push(("submitter".into(), V::Null)); }
    if class == "TouchEvent" { for k in ["touches", "targetTouches", "changedTouches"] { fields.push((k.into(), arr(vec![]))); } for k in ["ctrlKey", "shiftKey", "altKey", "metaKey"] { fields.push((k.into(), V::Bool(false))); } }
    if class == "CustomEvent" { fields.push(("detail".into(), V::Null)); }
    if let V::Obj(o) = init { let o = o.borrow(); for (k, v) in o.keys.iter().zip(o.vals.iter()) { fields.retain(|(x, _)| **x != **k); fields.push((k.to_string(), v.clone())); } }
    V::Host(Rc::new(DomEvent { fields: RefCell::new(fields), stop: Cell::new(false), stop_now: Cell::new(false), prevented: Cell::new(false), passive: Cell::new(false), class: class.to_string() }))
}
fn field(e: &DomEvent, k: &str) -> V { e.fields.borrow().iter().rev().find(|(x, _)| x == k).map(|(_, v)| v.clone()).unwrap_or(V::Undef) }
fn set_field(e: &DomEvent, k: &str, v: V) { let mut f = e.fields.borrow_mut(); f.retain(|(x, _)| x != k); f.push((k.into(), v)); }
fn event_member(e: &DomEvent, v: &V, k: &str) -> R {
    Ok(match k {
        "defaultPrevented" => V::Bool(e.prevented.get()),
        "returnValue" => V::Bool(!e.prevented.get()),
        "cancelBubble" => V::Bool(e.stop.get()),
        // a method put on the event itself (a spy) is what a read gets
        "preventDefault" | "stopPropagation" | "stopImmediatePropagation" | "composedPath" | "getModifierState" if e.fields.borrow().iter().any(|(kk, _)| kk == k) => field(e, k),
        "preventDefault" | "stopPropagation" | "stopImmediatePropagation" | "composedPath" | "getModifierState" => { let (vv, kk) = (v.clone(), k.to_string()); native(move |a| method(&vv, &kk, a).unwrap()) }
        "x" => field(e, "clientX"), "y" => field(e, "clientY"),
        "which" => field(e, "button"),
        _ => field(e, k),
    })
}
fn event_of(v: &V) -> Option<&DomEvent> { if let V::Host(h) = v { h.as_any().downcast_ref::<DomEvent>() } else { None } }

fn listener_opts(o: &V) -> (bool, bool, bool) {
    match o { V::Obj(_) => (truthy(&property(o, &s("capture")).unwrap_or(V::Undef)), truthy(&property(o, &s("once")).unwrap_or(V::Undef)), truthy(&property(o, &s("passive")).unwrap_or(V::Undef))), x => (truthy(x), false, false) }
}
fn add_listener(p: usize, nn: usize, a: &[V]) -> R {
    let kind = to_str(&arg(a, 0))?;
    let f = arg(a, 1);
    if matches!(f, V::Null | V::Undef) { return Ok(V::Undef); }
    let (capture, once, passive) = listener_opts(&arg(a, 2));
    let dup = LISTENERS.with(|l| l.borrow().get(&(p, nn)).is_some_and(|v| v.iter().any(|x| !x.removed.get() && x.kind == kind && x.capture == capture && strict_eq(&x.f, &f))));
    if !dup { LISTENERS.with(|l| l.borrow_mut().entry((p, nn)).or_default().push(Listener { page: p, node: nn, kind, f, capture, once, passive, removed: Rc::new(Cell::new(false)) })); }
    // a listener's closure may hold what holds the element: a cycle the runtime's collector looks at
    if !dup && nn != WINDOW { suspect(&node_value(p, nn)); }
    // an AbortSignal option removes it when aborted: not kept (no library this layer serves passes one)
    Ok(V::Undef)
}
fn remove_listener(p: usize, nn: usize, a: &[V]) -> R {
    let kind = to_str(&arg(a, 0))?;
    let f = arg(a, 1);
    let (capture, _, _) = listener_opts(&arg(a, 2));
    LISTENERS.with(|l| { let mut l = l.borrow_mut(); if let Some(v) = l.get_mut(&(p, nn)) { v.retain(|x| { let hit = x.kind == kind && x.capture == capture && strict_eq(&x.f, &f); if hit { x.removed.set(true); } !hit }); if v.is_empty() { l.remove(&(p, nn)); } } });
    Ok(V::Undef)
}
fn target_value(p: usize, nn: usize) -> V { if nn == WINDOW { window_value(p) } else { node_value(p, nn) } }

/// dispatch an event at a node (WINDOW for the window): the DOM's capture, target and bubble phases. Whether the
/// default may go on (false when a listener called preventDefault)
pub fn dispatch(p: usize, nn: usize, ev: &V) -> Result<bool, V> {
    let Some(e) = event_of(ev) else { return Err(type_error("Failed to execute 'dispatchEvent': parameter 1 is not of type 'Event'.")) };
    let kind = to_str(&field(e, "type"))?;
    let bubbles = truthy(&field(e, "bubbles"));
    // the path, as the DOM builds it: the target, then each parent (a light child's slot, a shadow root's host when
    // the event is composed or began outside that root, the document's window), each with the target and related
    // target as a listener there sees them (retargeted to hosts of shadow trees it isn't in)
    let composed = truthy(&field(e, "composed"));
    let related0 = field(e, "relatedTarget");
    let related = node_of(&related0).filter(|x| x.0 == p).map(|x| x.1);
    let retarget = |a: usize, b: usize| -> usize { if a == WINDOW || b == WINDOW { a } else { with_page(p, |pg| pg.retarget(a, if b == WINDOW { 0 } else { b })) } };
    let rt_at = |at: usize| -> Option<usize> { related.map(|r| if at == WINDOW { with_page(p, |pg| pg.retarget(r, 0)) } else { retarget(r, at) }) };
    let first_root = if nn == WINDOW { WINDOW } else { with_page(p, |pg| pg.tree_root(nn)) };
    // (where, the target there (None: the last one's), the related target there)
    let mut path: Vec<(usize, Option<usize>, Option<usize>)> = vec![];
    let rt_here = rt_at(nn);
    if rt_here != Some(nn) || related == Some(nn) {
        path.push((nn, Some(nn), rt_here));
        let mut target = nn;
        let parent_of = |x: usize| -> Option<usize> {
            if x == WINDOW { return None; }
            with_page(p, |pg| {
                if x == 0 { return if DETACHED_DOCS.with(|d| d.borrow().contains(&p)) || kind == "load" { None } else { Some(WINDOW) }; }
                if let Some(sl) = pg.assigned_slot(x) { return Some(sl); }
                if let Some(h) = pg.nodes[x].host { return if !composed && x == first_root { None } else { Some(h) }; }
                pg.nodes[x].parent
            })
        };
        let mut parent = parent_of(nn);
        while let Some(par) = parent {
            let rt = rt_at(par);
            let target_root = with_page(p, |pg| pg.tree_root(target));
            let in_scope = par == WINDOW || with_page(p, |pg| pg.composed_contains(target_root, par));
            if in_scope { path.push((par, None, rt)); }
            else if rt == Some(par) { break; }
            else { target = par; path.push((par, Some(par), rt)); }
            parent = parent_of(par);
        }
    }
    set_field(e, "target", target_value(p, nn));
    set_field(e, "srcElement", target_value(p, nn));
    // composedPath: every node on the way (shadow trees here are open to the script that made them)
    set_field(e, "__path", arr(path.iter().map(|x| target_value(p, x.0)).collect()));
    e.stop.set(false); e.stop_now.set(false);
    let target_for = |i: usize| -> usize { path[..=i].iter().rev().find_map(|x| x.1).unwrap_or(nn) };
    let run_at = |i: usize, phase: u8, capture_pass: bool| -> Result<bool, V> {
        let at = path[i].0;
        // at a target (the target itself, or a host standing for it) capture listeners run in the capture pass and
        // the others in the bubble pass
        let ls: Vec<(V, bool, bool, Rc<Cell<bool>>)> = LISTENERS.with(|l| l.borrow().get(&(p, at)).map(|v| v.iter().filter(|x| x.kind == kind && !x.removed.get() && x.capture == capture_pass).map(|x| (x.f.clone(), x.passive, x.once, x.removed.clone())).collect()).unwrap_or_default());
        let t = target_for(i);
        set_field(e, "target", target_value(p, t));
        set_field(e, "srcElement", target_value(p, t));
        if related.is_some() { set_field(e, "relatedTarget", path[i].2.map(|r| target_value(p, r)).unwrap_or(V::Null)); }
        set_field(e, "currentTarget", target_value(p, at));
        set_field(e, "eventPhase", n(phase as f64));
        for (f, passive, once, removed) in ls {
            if removed.get() { continue; }
            if once { removed.set(true); LISTENERS.with(|l| { let mut l = l.borrow_mut(); if let Some(v) = l.get_mut(&(p, at)) { v.retain(|x| !Rc::ptr_eq(&x.removed, &removed)); if v.is_empty() { l.remove(&(p, at)); } } }); }
            e.passive.set(passive);
            let this = target_value(p, at);
            let r = if matches!(f, V::Func(_)) { call_this(&f, &this, &[ev.clone()]) } else { let h = property(&f, &s("handleEvent"))?; call_this(&h, &f, &[ev.clone()]) };
            e.passive.set(false);
            if let Err(err) = r { report_error(&err); }
            if e.stop_now.get() { return Ok(false); }
        }
        Ok(!e.stop.get())
    };
    let mut go = true;
    for i in (0..path.len()).rev() { if !go { break; } go = run_at(i, if path[i].1.is_some() { 2 } else { 1 }, true)?; }
    for i in 0..path.len() { if !go { break; } if path[i].1.is_some() { go = run_at(i, 2, false)?; } else if bubbles { go = run_at(i, 3, false)?; } }
    // afterwards a listener's view is gone: the target as the document sees it, the related target as given
    let outer = if nn == WINDOW { nn } else { with_page(p, |pg| pg.retarget(nn, 0)) };
    let shadowed = nn != WINDOW && with_page(p, |pg| pg.nodes[pg.tree_root(nn)].host.is_some());
    set_field(e, "target", if shadowed { V::Null } else { target_value(p, outer) });
    set_field(e, "srcElement", if shadowed { V::Null } else { target_value(p, outer) });
    if related.is_some() { set_field(e, "relatedTarget", related0.clone()); }
    set_field(e, "currentTarget", V::Null);
    set_field(e, "eventPhase", n(0.0));
    set_field(e, "defaultPrevented", V::Bool(e.prevented.get()));
    Ok(!e.prevented.get())
}
/// a plain event (Event) of a type at a node
pub fn fire_simple(p: usize, nn: usize, t: &str, bubbles: bool) -> Result<bool, V> { let ev = make_event("Event", t, &obj(vec![("bubbles", V::Bool(bubbles))])); dispatch(p, nn, &ev) }
/// an input event the shell raises: an interface, a type, its fields; trusted, and at the capturing node when a pointer
/// is captured
pub fn fire(p: usize, nn: usize, class: &str, t: &str, fields: Vec<(&str, V)>) -> Result<bool, V> {
    let mut nn = nn;
    if class == "PointerEvent" { let id = fields.iter().find(|(k, _)| *k == "pointerId").and_then(|(_, v)| to_num(v).ok()).unwrap_or(1.0) as i64; if let Some(c) = CAPTURE.with(|c| c.borrow().iter().find(|x| x.0 == p && x.1 == id).map(|x| x.2)) { if with_page(p, |pg| pg.is_connected(c)) { nn = c; } } }
    // a user's input crosses shadow boundaries
    let mut init = vec![("isTrusted", V::Bool(true)), ("composed", V::Bool(true))];
    init.extend(fields);
    let ev = make_event(class, t, &obj(init));
    let r = dispatch(p, nn, &ev);
    if class == "PointerEvent" && (t == "pointerup" || t == "pointercancel") { let id = event_of(&ev).map(|e| to_num(&field(e, "pointerId")).unwrap_or(1.0) as i64).unwrap_or(1); CAPTURE.with(|c| c.borrow_mut().retain(|x| !(x.0 == p && x.1 == id))); }
    r
}
/// the node holding pointer capture for a pointer, if any
pub fn captured(p: usize, pointer: i64) -> Option<usize> { CAPTURE.with(|c| c.borrow().iter().find(|x| x.0 == p && x.1 == pointer).map(|x| x.2)) }
/// a data transfer for a drag (the shell makes one per drag and hands it in each drag event's dataTransfer)
/// the data transfer of a drag the user started
pub fn data_transfer() -> V { new_data_transfer(true) }
/// a clipboard event's clipboardData, holding these (type, text) items
pub fn clipboard_data(items: &[(&str, &str)]) -> V {
    let v = new_data_transfer(false);
    if let V::Host(h) = &v { if let Some(d) = h.as_any().downcast_ref::<DataTransferV>() { d.data.borrow_mut().extend(items.iter().map(|(a, b)| (a.to_string(), b.to_string()))); } }
    v
}
/// the plain text a clipboard event's listener put in its clipboardData
pub fn clipboard_text(v: &V) -> Option<String> {
    if let V::Host(h) = v { if let Some(d) = h.as_any().downcast_ref::<DataTransferV>() { return d.data.borrow().iter().find(|x| x.0 == "text/plain" || x.0 == "text").map(|x| x.1.clone()); } }
    None
}
/// a select's options (in its optgroups too), in tree order
fn options_of(pg: &Page, n: usize) -> Vec<usize> { let mut out = vec![]; let mut st: Vec<usize> = pg.nodes[n].children.iter().rev().copied().collect(); while let Some(k) = st.pop() { if pg.nodes[k].tag == "option" { out.push(k); } else if pg.nodes[k].tag == "optgroup" { st.extend(pg.nodes[k].children.iter().rev().copied()); } } out }
fn option_value(pg: &Page, o: usize) -> String { pg.attr(o, "value").map(str::to_string).unwrap_or_else(|| pg.text_content(o).split_whitespace().collect::<Vec<_>>().join(" ")) }
/// a select's value: its first selected option's (else, one-at-a-time, its first option's)
fn select_value(pg: &Page, n: usize) -> String {
    let opts = options_of(pg, n);
    let pick = opts.iter().copied().find(|o| Tree::state(pg, *o, "checked")).or_else(|| if pg.attr(n, "multiple").is_some() { None } else { opts.first().copied() });
    pick.map(|o| option_value(pg, o)).unwrap_or_default()
}
fn new_data_transfer(for_drag: bool) -> V { V::Host(Rc::new(DataTransferV { data: RefCell::new(vec![]), effect_allowed: RefCell::new(if for_drag { "uninitialized" } else { "none" }.into()), drop_effect: RefCell::new("none".into()), for_drag })) }

/// move focus to a node (None: to the body): blur/focusout on the old one, focus/focusin on the new
pub fn focus(p: usize, to: Option<usize>) -> Result<(), V> {
    let old = with_page(p, |pg| pg.holder("focus"));
    if old == to { return Ok(()); }
    // :focus-visible (Selectors 4, 9.4; the heuristics browsers use): focus moved after a key, or from an element that
    // showed its ring, or into a field that takes typing, shows the ring (a pointer press clears it after)
    let ring = to.is_some_and(|t| KEYBOARD_LAST.with(|k| k.borrow().contains(&p)) || old.is_some_and(|o| with_page(p, |pg| crate::adapters::page_css::Tree::state(pg, o, "focus-visible")))
        || with_page(p, |pg| crate::adapters::page::types_text(&pg.nodes[t])));
    if let Some(o) = old { with_page(p, |pg| { pg.set_state(o, "focus", false); pg.set_state(o, "focus-visible", false); }); let rt = to.map(|t| node_value(p, t)).unwrap_or(V::Null); dispatch(p, o, &make_event("FocusEvent", "blur", &obj(vec![("composed", V::Bool(true)), ("relatedTarget", rt.clone())])))?; dispatch(p, o, &make_event("FocusEvent", "focusout", &obj(vec![("bubbles", V::Bool(true)), ("composed", V::Bool(true)), ("relatedTarget", rt)])))?; }
    if let Some(t) = to { with_page(p, |pg| { pg.set_state(t, "focus", true); if ring { pg.set_state(t, "focus-visible", true); } }); let rt = old.map(|o| node_value(p, o)).unwrap_or(V::Null); dispatch(p, t, &make_event("FocusEvent", "focus", &obj(vec![("composed", V::Bool(true)), ("relatedTarget", rt.clone())])))?; dispatch(p, t, &make_event("FocusEvent", "focusin", &obj(vec![("bubbles", V::Bool(true)), ("composed", V::Bool(true)), ("relatedTarget", rt)])))?; }
    Ok(())
}
thread_local! { static KEYBOARD_LAST: RefCell<std::collections::HashSet<usize>> = RefCell::new(Default::default()); }
/// the page's last input was a key (true) or a pointer press (false): script focus shows its ring after a key
pub fn set_keyboard_last(p: usize, on: bool) { KEYBOARD_LAST.with(|k| { let mut k = k.borrow_mut(); if on { k.insert(p); } else { k.remove(&p); } }); }
/// focus shown as from the keyboard (:focus-visible)
pub fn set_focus_visible(p: usize, on: bool) { with_page(p, |pg| if let Some(f) = pg.holder("focus") { let keep = !on && crate::adapters::page::types_text(&pg.nodes[f]); if !keep { pg.set_state(f, "focus-visible", on); } }); }

/// after a layout: each ResizeObserver whose targets changed content size (or were just observed) gets its entries,
/// as a browser delivers them between layout and paint. Whether any were delivered (the shell lays out again then)
pub fn deliver_observations() -> Result<bool, V> {
    if !layout_on() { return Ok(false); }
    let mut calls: Vec<(V, V, Vec<V>)> = vec![];
    let count = OBSERVERS.with(|o| o.borrow().len());
    for id in 0..count {
        let targets = OBSERVERS.with(|o| o.borrow()[id].targets.clone());
        let mut entries = vec![];
        let mut updated = vec![];
        for (p, nn, last) in targets {
            let b = boxes_of(p, nn);
            let size = b.map(|b| [b.border[2] - b.borders[1] - b.borders[3] - b.padding[1] - b.padding[3], b.border[3] - b.borders[0] - b.borders[2] - b.padding[0] - b.padding[2]]).unwrap_or([0.0, 0.0]);
            if last != Some(size) {
                let bb = b.unwrap_or_default();
                let content = rect_value([bb.padding[3], bb.padding[0], size[0], size[1]]);
                let border_size = arr(vec![obj(vec![("inlineSize", n(bb.border[2])), ("blockSize", n(bb.border[3]))])]);
                let content_size = arr(vec![obj(vec![("inlineSize", n(size[0])), ("blockSize", n(size[1]))])]);
                entries.push(obj(vec![("target", node_value(p, nn)), ("contentRect", content), ("borderBoxSize", border_size), ("contentBoxSize", content_size.clone()), ("devicePixelContentBoxSize", content_size)]));
            }
            updated.push((p, nn, Some(size)));
        }
        OBSERVERS.with(|o| { let mut o = o.borrow_mut(); for (p, nn, sz) in updated { if let Some(t) = o[id].targets.iter_mut().find(|t| t.0 == p && t.1 == nn) { t.2 = sz; } } });
        if !entries.is_empty() { let (cb, this) = OBSERVERS.with(|o| (o.borrow()[id].callback.clone(), o.borrow()[id].this.clone())); calls.push((cb, this, entries)); }
    }
    let any = !calls.is_empty();
    for (cb, this, entries) in calls { let r = call(&cb, &[arr(entries), this]); if let Err(e) = r { report_error(&e); } }
    Ok(any)
}

/// the transitions a class or style change starts end at once here (no animation runs): an element with a transition
/// whose class or inline style changed gets transitionend on the next frame, as a library waiting for it expects
pub fn end_transitions(p: usize) -> Result<(), V> {
    // the transitions that ran: transitionrun and transitionstart when they start, transitionend when they finish
    let (started, ended) = with_page(p, |pg| (std::mem::take(&mut pg.transitions_started), std::mem::take(&mut pg.transitions_ended)));
    let ev = |kind: &str, prop: &str, el: f64| make_event("TransitionEvent", kind, &obj(vec![("bubbles", V::Bool(true)), ("propertyName", s(prop)), ("elapsedTime", n(el)), ("pseudoElement", s(""))]));
    for (nn, prop) in &started { if with_page(p, |pg| pg.is_connected(*nn)) { dispatch(p, *nn, &ev("transitionrun", prop, 0.0))?; dispatch(p, *nn, &ev("transitionstart", prop, 0.0))?; } }
    for (nn, prop, el) in &ended { if with_page(p, |pg| pg.is_connected(*nn)) { dispatch(p, *nn, &ev("transitionend", prop, *el))?; } }
    // an element whose class or inline style changed under a transition this layer doesn't run (a property it doesn't
    // animate): its transitionend comes on the next frame, as a library waiting for it expects
    let touched: Vec<usize> = with_page(p, |pg| { let mut t = std::mem::take(&mut pg.touched); t.sort(); t.dedup(); t.into_iter().filter(|k| !started.iter().any(|s| s.0 == *k) && !pg.transitions.iter().any(|x| x.node == *k) && pg.is_connected(*k) && pg.computed_now(*k).map_or(false, |c| page::transitions_of(c).iter().any(|d| d.1 + d.2 > 0.0))).collect() });
    for nn in touched { dispatch(p, nn, &ev("transitionend", "all", 0.0))?; }
    Ok(())
}

/// an attribute name as the element keeps it: lowercased on an HTML element, as written on an SVG one (viewBox)
fn attr_name(p: usize, nn: usize, name: String) -> String { if with_page(p, |pg| pg.nodes[nn].svg) { name } else { name.to_ascii_lowercase() } }
/// what page p holds (AO_PAGE_STATS): nodes in its arena and connected, listeners, observed targets, queued work
// ---- freeing what nothing reaches ----------------------------------------------------------------------------------
// A browser frees a removed element once no script value reaches it. Here every node handed to script has one handle
// (HANDLES), so a tree out of the document is garbage when no handle of its nodes is held by anything but HANDLES
// (script reaches a whole tree from any of its nodes) and no registry still points at one of them (an observer's
// target, a pointer capture, queued events, a portal, the pointer's hover). Its listeners go with it, and the slots
// are reused. Trees held only through a reference cycle (a listener's closure holding its own element) wait for the
// runtime's cycle collector, which sees through these registries with Host::trace.
/// sweeps run, nodes freed in all, and the last sweep's held nodes: by a script value, by a registry, by a page state
thread_local! { static SWEPT: RefCell<(usize, usize, [usize; 3])> = const { RefCell::new((0, 0, [0; 3])) }; }
fn held_by_script(v: &V) -> bool { match v { V::Host(h) => Rc::strong_count(h) > 1, _ => false } }
/// free page p's loose trees nothing reaches (run between script turns, after a layout); answers how many nodes went
pub fn sweep(p: usize) -> usize {
    use std::collections::HashSet;
    let Some(roots) = with_page(p, |pg| pg.loose_roots()) else { return 0 };
    if roots.is_empty() { with_page(p, |pg| pg.keep_loose(vec![])); return 0; }
    let trees: Vec<(usize, Vec<usize>)> = with_page(p, |pg| roots.iter().map(|&r| (r, pg.tree_of(r))).collect());
    let all: HashSet<usize> = trees.iter().flat_map(|t| t.1.iter().copied()).collect();
    // nodes something other than their own tree's garbage still points at
    let mut pinned: HashSet<usize> = HashSet::new();
    HANDLES.with(|h| { let h = h.borrow(); for &n in &all { if h.get(&(p, n)).is_some_and(held_by_script) { pinned.insert(n); } } });
    let by_script = pinned.clone();
    PARTS.with(|x| for ((pp, n, _), v) in x.borrow().iter() { if *pp == p && all.contains(n) && held_by_script(v) { pinned.insert(*n); } });
    LIVE.with(|l| for x in l.borrow().iter() { if x.page == p && all.contains(&x.node) && x.list.strong_count() > 0 { pinned.insert(x.node); } });
    OBSERVERS.with(|os| for o in os.borrow().iter() { for t in &o.targets { if t.0 == p && all.contains(&t.1) { pinned.insert(t.1); } } });
    MUTOBS.with(|os| for o in os.borrow().iter() { for t in &o.targets { if t.0 == p && all.contains(&t.1) { pinned.insert(t.1); } } });
    CAPTURE.with(|c| for x in c.borrow().iter() { if x.0 == p && all.contains(&x.2) { pinned.insert(x.2); } });
    LATER.with(|l| for x in l.borrow().iter() { if x.0 == p && all.contains(&x.1) { pinned.insert(x.1); } });
    IFRAMES.with(|f| for x in f.borrow().iter() { if x.0 == p && all.contains(&x.1) { pinned.insert(x.1); } });
    for &n in &all { if crate::adapters::page_input::points_at(p, n) { pinned.insert(n); } }
    #[cfg(feature = "ui-egui")]
    for &n in &all { if crate::adapters::page_egui::points_at(p, n) { pinned.insert(n); } }
    let (mut held, mut gone) = (vec![], vec![]);
    let mut why = [0usize; 3];
    let mut by_script_only = vec![];
    for (r, tree) in trees {
        let set: HashSet<usize> = tree.iter().copied().collect();
        let reg = tree.iter().any(|n| pinned.contains(n) && !by_script.contains(n)) || with_page(p, |pg| pg.points_at(&set));
        if !reg && tree.iter().any(|n| by_script.contains(n)) { why[0] += tree.len(); held.push(r); by_script_only.push(r); }
        else if tree.iter().any(|n| pinned.contains(n)) { why[1] += tree.len(); held.push(r); }
        else if with_page(p, |pg| pg.points_at(&set)) { why[2] += tree.len(); held.push(r); }
        else { gone.extend(tree); }
    }
    SWEPT.with(|s| { let mut s = s.borrow_mut(); s.0 += 1; s.1 += gone.len(); s.2 = why; });
    make_holds(p, &by_script_only);
    with_page(p, |pg| pg.keep_loose(held));
    if gone.is_empty() { return 0; }
    free_tree(p, &gone);
    gone.len()
}
// ---- removed trees held only through cycles: the runtime's cycle collector ---------------------------------------
// A removed tree a script value still reaches stays (sweep). When that value is itself garbage held in a cycle (a
// listener's closure holding the library object that holds the element), only the runtime's cycle collector can tell:
// it looks at noted values, counts each one's references from the values it looked at, and frees what nothing outside
// reaches. So that it sees through the page's registries, each removed tree a script holds gets one TreeHold:
//  - TreeHold::trace gives the handle table's entries for the tree's nodes (the table's one reference to each),
//  - each handle of the tree holds the TreeHold and gives it, its own expando values and its listeners' closures
//    (the listener table's one reference to each).
// Every reference given is a real one, given once, so the collector's outside counts are right. A tree changed since
// its hold was made (anything put in or taken out, or put back in the document) gives nothing: held from outside,
// never freed by mistake. The next sweep makes holds again. When the collector finds a tree garbage, TreeHold::clear
// frees it as sweep does, and each handle's clear drops its listeners and expando values.
/// until the runtime's cycle collector is in this tree: rt::tracked_host (a value it looks at)
fn noted(rc: Rc<dyn Host>) -> V { V::Host(rc) }
/// until the runtime's cycle collector is in this tree: rt::gc_suspect (a write that may close a cycle)
fn suspect(_v: &V) {}
pub struct TreeHold { page: usize, root: usize, nodes: Vec<usize>, checked: Cell<u64>, ok: Cell<bool> }
impl Host for TreeHold {
    fn kind(&self) -> &'static str { "dom-tree-hold" }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn trace(&self, f: &mut dyn FnMut(&V)) {
        if !self.still() { return; }
        let Ok(h) = HANDLES.try_with(|h| h.try_borrow().map(|h| self.nodes.iter().filter_map(|n| h.get(&(self.page, *n)).cloned()).collect::<Vec<V>>())) else { return };
        let Ok(vs) = h else { return };
        // the table holds each once; what is given is that reference
        for v in &vs { f(v); }
    }
    fn clear(&self) {
        if !self.still() { return; }
        let set: std::collections::HashSet<usize> = self.nodes.iter().copied().collect();
        if pinned_by_registry(self.page, &set) { return; }
        free_tree(self.page, &self.nodes);
    }
}
impl TreeHold {
    /// whether the tree is as it was when the hold was made: the same nodes, out of the document (checked once per change)
    fn still(&self) -> bool {
        let Ok(Ok(r)) = PAGES.try_with(|ps| ps.try_borrow().map(|ps| {
            let Some(pg) = ps.get(self.page) else { return false };
            if self.checked.get() == pg.tree_gen { return self.ok.get(); }
            let r = self.root < pg.nodes.len() && pg.nodes[self.root].parent.is_none() && pg.nodes[self.root].host.is_none() && { let mut t = pg.tree_of(self.root); t.sort_unstable(); t == self.nodes };
            self.checked.set(pg.tree_gen); self.ok.set(r); r
        })) else { return false };
        r
    }
}
fn node_trace(d: &DomNode, f: &mut dyn FnMut(&V)) {
    let Ok(hold) = d.hold.try_borrow() else { return };
    let V::Host(h) = &*hold else { return };
    let Some(th) = h.as_any().downcast_ref::<TreeHold>() else { return };
    if !th.still() || th.page != d.page.get() || th.nodes.binary_search(&d.node.get()).is_err() { return; }
    f(&hold);
    if let Ok(e) = d.expando.try_borrow() { for (_, v) in e.iter() { f(v); } } else { return; }
    let (p, nn) = (d.page.get(), d.node.get());
    if let Ok(Ok(fs)) = LISTENERS.try_with(|l| l.try_borrow().map(|l| l.get(&(p, nn)).map(|v| v.iter().map(|x| x.f.clone()).collect::<Vec<V>>()).unwrap_or_default())) { for v in &fs { f(v); } }
}
fn node_clear(d: &DomNode) {
    let hold = d.hold.try_borrow_mut().map(|mut h| std::mem::replace(&mut *h, V::Undef)).unwrap_or(V::Undef);
    let gone = if let Ok(mut e) = d.expando.try_borrow_mut() { std::mem::take(&mut *e) } else { vec![] };
    let (p, nn) = (d.page.get(), d.node.get());
    // its listeners, unless its slot went to another node since (its tree was freed already: they went with it)
    let freed = PAGES.try_with(|ps| ps.try_borrow().map(|ps| ps.get(p).is_none_or(|pg| pg.is_free(nn))).unwrap_or(true)).unwrap_or(true);
    let mut fs = vec![];
    if !freed { let _ = LISTENERS.try_with(|l| if let Ok(mut l) = l.try_borrow_mut() { if let Some(v) = l.remove(&(p, nn)) { for x in v { x.removed.set(true); fs.push(x.f); } } }); }
    drop((hold, gone, fs));
}
/// registries that point at a node by number (an observer's target, a capture, queued events, a portal, the pointer, a
/// style or class object a script holds): a tree any of them points into is not freed
fn pinned_by_registry(p: usize, all: &std::collections::HashSet<usize>) -> bool {
    PARTS.with(|x| x.borrow().iter().any(|((pp, n, _), v)| *pp == p && all.contains(n) && held_by_script(v)))
    || LIVE.with(|l| l.borrow().iter().any(|x| x.page == p && all.contains(&x.node) && x.list.strong_count() > 0))
    || OBSERVERS.with(|os| os.borrow().iter().any(|o| o.targets.iter().any(|t| t.0 == p && all.contains(&t.1))))
    || MUTOBS.with(|os| os.borrow().iter().any(|o| o.targets.iter().any(|t| t.0 == p && all.contains(&t.1))))
    || CAPTURE.with(|c| c.borrow().iter().any(|x| x.0 == p && all.contains(&x.2)))
    || LATER.with(|l| l.borrow().iter().any(|x| x.0 == p && all.contains(&x.1)))
    || IFRAMES.with(|f| f.borrow().iter().any(|x| x.0 == p && all.contains(&x.1)))
    || all.iter().any(|&n| crate::adapters::page_input::points_at(p, n))
    || { #[cfg(feature = "ui-egui")] { all.iter().any(|&n| crate::adapters::page_egui::points_at(p, n)) } #[cfg(not(feature = "ui-egui"))] { false } }
    || with_page(p, |pg| pg.points_at(all))
}
/// give each removed tree a script holds a TreeHold (one per tree; one still right is kept)
fn make_holds(p: usize, roots: &[usize]) {
    for &r in roots {
        let mut nodes = with_page(p, |pg| pg.tree_of(r)); nodes.sort_unstable();
        let handles: Vec<V> = HANDLES.with(|h| { let h = h.borrow(); nodes.iter().filter_map(|n| h.get(&(p, *n)).cloned()).collect() });
        // a hold still right for this tree, on every handle of it: kept
        let current: Option<V> = handles.first().and_then(|v| node_host(v)).map(|d| d.hold.borrow().clone());
        if let Some(V::Host(h)) = &current {
            let same = h.as_any().downcast_ref::<TreeHold>().is_some_and(|th| th.root == r && th.nodes == nodes && th.still());
            if same && handles.iter().all(|v| node_host(v).is_some_and(|d| matches!(&*d.hold.borrow(), V::Host(x) if Rc::ptr_eq(x, h)))) { continue; }
        }
        let gen = with_page(p, |pg| pg.tree_gen);
        let hold = noted(Rc::new(TreeHold { page: p, root: r, nodes, checked: Cell::new(gen), ok: Cell::new(true) }));
        for v in &handles { if let Some(d) = node_host(v) { *d.hold.borrow_mut() = hold.clone(); suspect(v); } }
    }
}
/// a removed tree goes: handles, listeners, parts, live lists, adopted sheets and its nodes' slots
fn free_tree(p: usize, gone: &[usize]) {
    let set: std::collections::HashSet<usize> = gone.iter().copied().collect();
    // what goes is dropped after the registries are let go (a value's drop may run code that reads them)
    let mut drop_later: Vec<V> = vec![];
    HANDLES.with(|h| { let mut h = h.borrow_mut(); for &n in gone { if let Some(v) = h.remove(&(p, n)) { drop_later.push(v); } } });
    LISTENERS.with(|ls| { let mut ls = ls.borrow_mut(); for &n in gone { if let Some(v) = ls.remove(&(p, n)) { for l in v { l.removed.set(true); drop_later.push(l.f); } } } });
    PARTS.with(|x| { let mut x = x.borrow_mut(); let gone: Vec<_> = x.keys().filter(|k| k.0 == p && set.contains(&k.1)).copied().collect(); for k in gone { if let Some(v) = x.remove(&k) { drop_later.push(v); } } });
    LIVE.with(|l| l.borrow_mut().retain(|x| !(x.page == p && set.contains(&x.node))));
    SHADOW_ADOPTED.with(|a| { let mut a = a.borrow_mut(); let mut i = 0; while i < a.len() { if a[i].0 == p && set.contains(&a[i].1) { drop_later.push(a.swap_remove(i).2); } else { i += 1; } } });
    with_page(p, |pg| pg.free_nodes(gone));
    drop(drop_later);
}
pub fn stats(p: usize) -> String {
    let (nodes, live, touched) = with_page(p, |pg| { let live = (0..pg.nodes.len()).filter(|&n| pg.is_connected(n)).count(); (pg.nodes.len(), live, pg.touched.len()) });
    let (ls, ls_p) = LISTENERS.with(|l| { let l = l.borrow(); (l.values().map(Vec::len).sum::<usize>(), l.iter().filter(|x| x.0 .0 == p).map(|x| x.1.len()).sum::<usize>()) });
    let obs = OBSERVERS.with(|o| o.borrow().iter().map(|x| x.targets.len()).sum::<usize>());
    let frames = FRAMES.with(|q| q.borrow().0.len()); let later = LATER.with(|l| l.borrow().len());
    let counts = with_page(p, |pg| format!("{:?}", pg.counts));
    let (sw, freed, why) = SWEPT.with(|s| *s.borrow());
    format!("nodes {nodes} connected {live} listeners {ls} (this page {ls_p}) observed {obs} animation frames {frames} later {later} touched {touched} sweeps {sw} freed {freed} held by script/registry/state {}/{}/{} counts {counts}", why[0], why[1], why[2])
}
/// the elements of page p with a listener for any of these event types (where a press or click does something)
/// how many listeners the page layer holds (every page)
pub fn listener_count() -> usize { LISTENERS.with(|l| l.borrow().values().map(Vec::len).sum()) }
pub fn listening(p: usize, kinds: &[&str]) -> Vec<usize> {
    let mut out: Vec<usize> = LISTENERS.with(|l| l.borrow().iter().filter(|(k, v)| k.0 == p && v.iter().any(|x| !x.removed.get() && kinds.contains(&x.kind.as_str()))).map(|(k, _)| k.1).collect());
    out.sort_unstable(); out.dedup(); out
}
/// reset every page, listener and observer (a test's fresh start)
pub fn reset() {
    DETACHED_DOCS.with(|d| d.borrow_mut().clear());
    IFRAMES.with(|d| d.borrow_mut().clear());
    SHADOW_ADOPTED.with(|d| d.borrow_mut().clear());
    SELECTIONS.with(|d| d.borrow_mut().clear());
    PARTS.with(|d| d.borrow_mut().clear());
    LIVE.with(|d| d.borrow_mut().clear());
    PROTO.with(|p| p.borrow_mut().clear());
    #[cfg(feature = "ui-egui")]
    crate::adapters::page_egui::forget_portals(None);
    PAGES.with(|p| *p.borrow_mut() = vec![Page::new(1024.0, 768.0)]);
    HANDLES.with(|h| h.borrow_mut().clear()); WINDOWS.with(|w| w.borrow_mut().clear());
    LISTENERS.with(|l| l.borrow_mut().clear()); OBSERVERS.with(|o| o.borrow_mut().clear()); MUTOBS.with(|o| o.borrow_mut().clear()); MUT_QUEUED.with(|q| q.set(false)); LATER_MUT.with(|l| l.set(false)); CAPTURE.with(|c| c.borrow_mut().clear());
    POPOUTS.with(|p| p.borrow_mut().clear()); LATER.with(|l| l.borrow_mut().clear()); FRAMES.with(|q| q.borrow_mut().0.clear()); URLS.with(|u| u.borrow_mut().clear()); DPR.with(|d| d.borrow_mut().clear());
}

// ---- more of the window: performance, CSS, IntersectionObserver, Range, document.fonts -------------------------------
thread_local! { static PAGE_START: Cell<f64> = const { Cell::new(f64::NAN) }; }
/// a promise already resolved with v (the host's Promise when there is one, else a thenable that calls back at once)
fn resolved(v: V) -> V {
    if let Some(Ok(pr)) = crate::adapters::js::port("global.Promise", &[]) {
        if let Ok(f) = property(&pr, &s("resolve")) { if let Ok(x) = call_with(&f, &pr, &[v.clone()]) { return x; } }
    }
    let v2 = v.clone();
    obj(vec![("then", native(move |a| { let f = arg(a, 0); if !matches!(f, V::Undef | V::Null) { return call(&f, &[v2.clone()]); } Ok(v2.clone()) }))])
}
fn call_with(f: &V, this: &V, args: &[V]) -> R { let mut all = args.to_vec(); all.push(this.clone()); call(f, &all) }
/// performance as the page sees it when the host gives none: now() in ms since the page began, timeOrigin, marks
/// and measures kept as entries
fn performance_value() -> V {
    let start = PAGE_START.with(|s0| { if s0.get().is_nan() { s0.set(crate::bridge::clock_ms()); } s0.get() });
    let entries: Rc<RefCell<Vec<V>>> = Rc::new(RefCell::new(vec![]));
    let (e1, e2, e3, e4, e5) = (entries.clone(), entries.clone(), entries.clone(), entries.clone(), entries.clone());
    let now = move || crate::bridge::clock_ms() - start;
    let entry = |name: &str, kind: &str, at: f64, dur: f64| obj(vec![("name", s(name)), ("entryType", s(kind)), ("startTime", n(at)), ("duration", n(dur)), ("detail", V::Null)]);
    obj(vec![
        ("timeOrigin", n(start)),
        ("now", native(move |_| Ok(n(now())))),
        ("mark", native(move |a| { let name = to_str(&arg(a, 0))?; let e = entry(&name, "mark", crate::bridge::clock_ms() - start, 0.0); e1.borrow_mut().push(e.clone()); Ok(e) })),
        ("measure", native(move |a| {
            let name = to_str(&arg(a, 0))?;
            let at = |k: &V| -> f64 { match k { V::Str(_) => { let nm = to_str(k).unwrap_or_default(); e2.borrow().iter().rev().find(|e| to_str(&property(e, &s("name")).unwrap_or(V::Undef)).ok().as_deref() == Some(nm.as_str())).and_then(|e| to_num(&property(e, &s("startTime")).ok()?).ok()).unwrap_or(0.0) } V::Num(x) => *x, _ => 0.0 } };
            let t0 = match arg(a, 1) { V::Undef => 0.0, x => at(&x) };
            let t1 = match arg(a, 2) { V::Undef => crate::bridge::clock_ms() - start, x => at(&x) };
            let e = entry(&name, "measure", t0, t1 - t0); e2.borrow_mut().push(e.clone()); Ok(e)
        })),
        ("getEntries", native(move |_| Ok(arr(e3.borrow().clone())))),
        ("getEntriesByName", native(move |a| { let nm = to_str(&arg(a, 0))?; Ok(arr(e4.borrow().iter().filter(|e| to_str(&property(e, &s("name")).unwrap_or(V::Undef)).ok().as_deref() == Some(nm.as_str())).cloned().collect())) })),
        ("getEntriesByType", native(|_| Ok(arr(vec![])))),
        ("clearMarks", native(move |_| { e5.borrow_mut().clear(); Ok(V::Undef) })),
        ("clearMeasures", native(|_| Ok(V::Undef))),
    ])
}
/// CSS.escape (CSSOM's serialize-an-identifier) and CSS.supports (a property the page's style knows, with a value it reads)
fn css_value() -> V {
    obj(vec![
        ("escape", native(|a| {
            let t = to_str(&arg(a, 0))?;
            let cs: Vec<char> = t.chars().collect();
            let mut out = String::new();
            for (i, &c) in cs.iter().enumerate() {
                let u = c as u32;
                if u == 0 { out.push('\u{FFFD}'); }
                else if (1..=0x1f).contains(&u) || u == 0x7f || (i == 0 && c.is_ascii_digit()) || (i == 1 && c.is_ascii_digit() && cs[0] == '-') { out.push_str(&format!("\\{:x} ", u)); }
                else if i == 0 && c == '-' && cs.len() == 1 { out.push_str("\\-"); }
                else if u >= 0x80 || c == '-' || c == '_' || c.is_ascii_alphanumeric() { out.push(c); }
                else { out.push('\\'); out.push(c); }
            }
            Ok(s(&out))
        })),
        ("supports", native(|a| {
            let (prop, val) = match arg(a, 1) {
                V::Undef => { let t = to_str(&arg(a, 0))?; let t = t.trim().trim_start_matches('(').trim_end_matches(')').to_string(); match t.split_once(':') { Some((k, v)) => (k.trim().to_string(), v.trim().to_string()), None => return Ok(V::Bool(false)) } }
                v => (to_str(&arg(a, 0))?, to_str(&v)?),
            };
            if prop.starts_with("--") { return Ok(V::Bool(true)); }
            let root = style::Computed::root(16.0);
            let known = style::computed_text(&root, &prop).is_some() || style::initial_text(&root, &prop).is_some() || style::INHERITED_OTHER.contains(&prop.as_str());
            Ok(V::Bool(known && !val.is_empty()))
        })),
        ("px", native(|a| Ok(s(&format!("{}px", to_num(&arg(a, 0))?))))),
    ])
}

/// IntersectionObserver: each observed element's intersection with the root (the viewport, or the root element's
/// box), delivered after layout when an element crosses a threshold (and once when first observed), as a browser's
struct InterObs { callback: V, this: V, root: Option<(usize, usize)>, margin: [f64; 4], thresholds: Vec<f64>, targets: Vec<(usize, usize, Option<usize>)>, live: bool }
thread_local! { static INTER: RefCell<Vec<InterObs>> = const { RefCell::new(Vec::new()) }; }
fn margin_of(t: &str) -> [f64; 4] {
    let v: Vec<f64> = t.split_whitespace().map(|x| x.trim_end_matches("px").parse().unwrap_or(0.0)).collect();
    match v.len() { 1 => [v[0]; 4], 2 => [v[0], v[1], v[0], v[1]], 3 => [v[0], v[1], v[2], v[1]], 4 => [v[0], v[1], v[2], v[3]], _ => [0.0; 4] }
}
fn intersection_observer(a: &[V]) -> R {
    let opts = arg(a, 1);
    let get = |k: &str| if matches!(opts, V::Obj(_)) { property(&opts, &s(k)).unwrap_or(V::Undef) } else { V::Undef };
    let root = match get("root") { V::Undef | V::Null => None, x => node_of(&x) };
    let margin = match get("rootMargin") { V::Undef => [0.0; 4], x => margin_of(&to_str(&x).unwrap_or_default()) };
    let thresholds = match get("threshold") { V::Undef => vec![0.0], V::Num(x) => vec![x], x => { let mut v = vec![]; let len = to_num(&property(&x, &s("length")).unwrap_or(V::Undef)).unwrap_or(0.0) as usize; for i in 0..len { v.push(to_num(&property(&x, &n(i as f64)).unwrap_or(V::Undef)).unwrap_or(0.0)); } v } };
    let id = INTER.with(|o| { let mut o = o.borrow_mut(); o.push(InterObs { callback: arg(a, 0), this: V::Undef, root, margin, thresholds: thresholds.clone(), targets: vec![], live: true }); o.len() - 1 });
    let me = obj(vec![
        ("root", root.map(|(p, nn)| node_value(p, nn)).unwrap_or(V::Null)),
        ("rootMargin", s(&format!("{}px {}px {}px {}px", margin[0], margin[1], margin[2], margin[3]))),
        ("thresholds", arr(thresholds.iter().map(|x| n(*x)).collect())),
        ("observe", native(move |a| { if let Some((p, nn)) = node_of(&arg(a, 0)) { INTER.with(|o| { let mut o = o.borrow_mut(); if !o[id].targets.iter().any(|t| t.0 == p && t.1 == nn) { o[id].targets.push((p, nn, None)); } }); } Ok(V::Undef) })),
        ("unobserve", native(move |a| { if let Some((p, nn)) = node_of(&arg(a, 0)) { INTER.with(|o| o.borrow_mut()[id].targets.retain(|t| !(t.0 == p && t.1 == nn))); } Ok(V::Undef) })),
        ("disconnect", native(move |_| { INTER.with(|o| { let mut o = o.borrow_mut(); o[id].targets.clear(); o[id].live = false; }); Ok(V::Undef) })),
        ("takeRecords", native(|_| Ok(arr(vec![])))),
    ]);
    INTER.with(|o| o.borrow_mut()[id].this = me.clone());
    Ok(me)
}
/// deliver the intersection changes since the last frame (after layout, beside the resize observations)
pub fn deliver_intersections() -> Result<bool, V> {
    if !layout_on() { return Ok(false); }
    let count = INTER.with(|o| o.borrow().len());
    let mut calls = vec![];
    for id in 0..count {
        let (targets, root, margin, th, live) = INTER.with(|o| { let o = o.borrow(); (o[id].targets.clone(), o[id].root, o[id].margin, o[id].thresholds.clone(), o[id].live) });
        if !live || targets.is_empty() { continue; }
        let mut entries = vec![];
        let mut updated = vec![];
        for (p, nn, last) in targets {
            let (w, h) = with_page(p, |pg| (pg.media.width, pg.media.height));
            let rb = match root { Some((rp, rn)) => boxes_of(rp, rn).map(|b| b.border).unwrap_or([0.0; 4]), None => [0.0, 0.0, w, h] };
            let rb = [rb[0] - margin[3], rb[1] - margin[0], rb[2] + margin[1] + margin[3], rb[3] + margin[0] + margin[2]];
            let connected = with_page(p, |pg| pg.is_connected(nn));
            let tb = if connected { boxes_of(p, nn).map(|b| b.clip.map(|c| { let x0 = b.border[0].max(c[0]); let y0 = b.border[1].max(c[1]); let x1 = (b.border[0] + b.border[2]).min(c[0] + c[2]); let y1 = (b.border[1] + b.border[3]).min(c[1] + c[3]); (b.border, [x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0)]) }).unwrap_or((b.border, b.border))) } else { None };
            let (full, vis) = tb.unwrap_or(([0.0; 4], [0.0; 4]));
            let x0 = vis[0].max(rb[0]); let y0 = vis[1].max(rb[1]); let x1 = (vis[0] + vis[2]).min(rb[0] + rb[2]); let y1 = (vis[1] + vis[3]).min(rb[1] + rb[3]);
            let touching = connected && tb.is_some() && x1 >= x0 && y1 >= y0;
            let inter = if touching { [x0, y0, x1 - x0, y1 - y0] } else { [0.0; 4] };
            let area = full[2] * full[3];
            let ratio = if !touching { 0.0 } else if area > 0.0 { (inter[2] * inter[3] / area).min(1.0) } else { 1.0 };
            // the threshold index the ratio has reached (-1 when not intersecting), as the spec compares it
            let idx = if !touching { 0 } else { th.iter().filter(|t| ratio >= **t && !(**t == 0.0 && ratio == 0.0 && !touching)).count() + 1 };
            if last != Some(idx) {
                entries.push(obj(vec![("target", node_value(p, nn)), ("isIntersecting", V::Bool(touching)), ("intersectionRatio", n(ratio)), ("boundingClientRect", rect_value(full)), ("intersectionRect", rect_value(inter)), ("rootBounds", rect_value(rb)), ("time", n(crate::bridge::clock_ms()))]));
            }
            updated.push((p, nn, Some(idx)));
        }
        INTER.with(|o| { let mut o = o.borrow_mut(); for (p, nn, k) in updated { if let Some(t) = o[id].targets.iter_mut().find(|t| t.0 == p && t.1 == nn) { t.2 = k; } } });
        if !entries.is_empty() { let (cb, this) = INTER.with(|o| (o.borrow()[id].callback.clone(), o.borrow()[id].this.clone())); calls.push((cb, this, entries)); }
    }
    let any = !calls.is_empty();
    for (cb, this, entries) in calls { if let Err(e) = call(&cb, &[arr(entries), this]) { report_error(&e); } }
    Ok(any)
}

/// a Range: two boundary points (node, offset) in page p, as the DOM keeps them; its rects are its nodes' boxes
fn range_value(p: usize) -> V {
    let st: Rc<RefCell<[(usize, usize); 2]>> = Rc::new(RefCell::new([(0, 0), (0, 0)]));
    let me = obj(vec![]);
    let sync = { let me = me.clone(); let st = st.clone(); move || {
        let [(a, ao), (b, bo)] = *st.borrow();
        let common = with_page(p, |pg| { let mut x = Some(a); while let Some(k) = x { if pg.contains(k, b) { return k; } x = pg.nodes[k].parent; } 0 });
        for (k, v) in [("startContainer", node_value(p, a)), ("startOffset", n(ao as f64)), ("endContainer", node_value(p, b)), ("endOffset", n(bo as f64)), ("collapsed", V::Bool(a == b && ao == bo)), ("commonAncestorContainer", node_value(p, common))] { let _ = put(&me, &s(k), v); }
    } };
    let len_of = move |nn: usize| with_page(p, |pg| if matches!(pg.nodes[nn].kind, Kind::Text | Kind::Comment) { pg.nodes[nn].text.encode_utf16().count() } else { pg.nodes[nn].children.len() });
    let index_of = move |nn: usize| with_page(p, |pg| pg.nodes[nn].parent.map(|par| (par, pg.nodes[par].children.iter().position(|c| *c == nn).unwrap_or(0))));
    macro_rules! m { ($name:expr, $body:expr) => { let _ = put(&me, &s($name), native($body)); } }
    { let (st, sy) = (st.clone(), sync.clone()); m!("setStart", move |a| { let (_, nn) = need_node(&arg(a, 0), "setStart")?; let o = to_num(&arg(a, 1)).unwrap_or(0.0) as usize; if o > len_of(nn) { return Err(dom_error("IndexSizeError", "The offset is larger than the node's length.")); } let mut s0 = st.borrow_mut(); s0[0] = (nn, o); if s0[1].0 == s0[0].0 && s0[1].1 < o || with_page(p, |pg| !pg.contains(0, s0[1].0)) { s0[1] = (nn, o); } drop(s0); sy(); Ok(V::Undef) }); }
    { let (st, sy) = (st.clone(), sync.clone()); m!("setEnd", move |a| { let (_, nn) = need_node(&arg(a, 0), "setEnd")?; let o = to_num(&arg(a, 1)).unwrap_or(0.0) as usize; if o > len_of(nn) { return Err(dom_error("IndexSizeError", "The offset is larger than the node's length.")); } st.borrow_mut()[1] = (nn, o); sy(); Ok(V::Undef) }); }
    for (name, end, after) in [("setStartBefore", 0usize, false), ("setStartAfter", 0, true), ("setEndBefore", 1, false), ("setEndAfter", 1, true)] {
        let (st, sy) = (st.clone(), sync.clone());
        m!(name, move |a| { let (_, nn) = need_node(&arg(a, 0), "setStart")?; let Some((par, i)) = index_of(nn) else { return Err(dom_error("InvalidNodeTypeError", "The node has no parent.")) }; st.borrow_mut()[end] = (par, i + after as usize); sy(); Ok(V::Undef) });
    }
    { let (st, sy) = (st.clone(), sync.clone()); m!("selectNode", move |a| { let (_, nn) = need_node(&arg(a, 0), "selectNode")?; let Some((par, i)) = index_of(nn) else { return Err(dom_error("InvalidNodeTypeError", "The node has no parent.")) }; *st.borrow_mut() = [(par, i), (par, i + 1)]; sy(); Ok(V::Undef) }); }
    { let (st, sy) = (st.clone(), sync.clone()); m!("selectNodeContents", move |a| { let (_, nn) = need_node(&arg(a, 0), "selectNodeContents")?; *st.borrow_mut() = [(nn, 0), (nn, len_of(nn))]; sy(); Ok(V::Undef) }); }
    { let (st, sy) = (st.clone(), sync.clone()); m!("collapse", move |a| { let to_start = truthy(&arg(a, 0)); let mut s0 = st.borrow_mut(); if to_start { s0[1] = s0[0]; } else { s0[0] = s0[1]; } drop(s0); sy(); Ok(V::Undef) }); }
    { let st = st.clone(); m!("cloneRange", move |_| { let r = range_value(p); let [(a, ao), (b, bo)] = *st.borrow(); let _ = method(&r, "setStart", &[node_value(p, a), n(ao as f64)]); let _ = method(&r, "setEnd", &[node_value(p, b), n(bo as f64)]); Ok(r) }); }
    m!("detach", |_| Ok(V::Undef));
    // the nodes the range covers, whole or in part (text nodes and elements), in tree order
    let covered = { let st = st.clone(); move || -> Vec<usize> {
        let [(a, ao), (b, bo)] = *st.borrow();
        with_page(p, |pg| {
            let start = if matches!(pg.nodes[a].kind, Kind::Text | Kind::Comment) { a } else { pg.nodes[a].children.get(ao).copied().unwrap_or(a) };
            let end = if matches!(pg.nodes[b].kind, Kind::Text | Kind::Comment) { b } else if bo == 0 { b } else { pg.nodes[b].children.get(bo - 1).copied().unwrap_or(b) };
            let mut order = vec![]; let mut stack = vec![0usize];
            while let Some(k) = stack.pop() { order.push(k); stack.extend(pg.nodes[k].children.iter().rev().copied()); }
            let i0 = order.iter().position(|x| *x == start).unwrap_or(0);
            let i1 = order.iter().position(|x| *x == end).unwrap_or(i0);
            if i1 < i0 { return vec![]; }
            let mut out = order[i0..=i1].to_vec();
            // a container whose children are partly outside isn't covered whole: its descendants in the range are
            if !matches!(pg.nodes[start].kind, Kind::Text) && pg.contains(start, end) && start != end { out.retain(|x| *x != start || bo >= len_of_page(pg, b)); }
            out
        })
    } };
    { let (st, cv) = (st.clone(), covered.clone()); m!("toString", move |_| {
        let [(a, ao), (b, bo)] = *st.borrow();
        let nodes = cv();
        Ok(s(&with_page(p, |pg| {
            let mut t = String::new();
            for k in nodes { if pg.nodes[k].kind != Kind::Text { continue; } let x = &pg.nodes[k].text; let from = if k == a { crate::adapters::page::u16_to_byte(x, ao) } else { 0 }; let to = if k == b { crate::adapters::page::u16_to_byte(x, bo) } else { x.len() }; if from <= to { t.push_str(&x[from..to]); } }
            t
        })))
    }); }
    let rects = { let cv = covered.clone(); move || -> Vec<[f64; 4]> {
        let nodes = cv();
        let mut out = vec![];
        for k in nodes {
            let kind = with_page(p, |pg| pg.nodes[k].kind);
            if kind == Kind::Text { with_page(p, |pg| for (t, r) in &pg.text_boxes { if *t == k { out.push(*r); } }); }
            else if kind == Kind::Element { if let Some(b) = boxes_of(p, k) { out.push(b.border); } }
        }
        out
    } };
    { let r = rects.clone(); m!("getClientRects", move |_| { layout(p); Ok(collection(r().into_iter().map(rect_value).collect())) }); }
    { let r = rects.clone(); m!("getBoundingClientRect", move |_| { layout(p); let rs = r(); if rs.is_empty() { return Ok(rect_value([0.0; 4])); } let x0 = rs.iter().map(|q| q[0]).fold(f64::MAX, f64::min); let y0 = rs.iter().map(|q| q[1]).fold(f64::MAX, f64::min); let x1 = rs.iter().map(|q| q[0] + q[2]).fold(f64::MIN, f64::max); let y1 = rs.iter().map(|q| q[1] + q[3]).fold(f64::MIN, f64::max); Ok(rect_value([x0, y0, x1 - x0, y1 - y0])) }); }
    // a fragment parsed in the context of the range's start (libraries build markup with it)
    m!("createContextualFragment", move |a| { let t = to_str(&arg(a, 0))?; let f = with_page(p, |pg| { let fr = pg.create_fragment(); for x in pg.parse_fragment(&t, false) { pg.append(fr, x); } fr }); Ok(node_value(p, f)) });
    { let st = st.clone(); m!("insertNode", move |a| { let (_, nn) = need_node(&arg(a, 0), "insertNode")?; let [(c, o), _] = *st.borrow(); let r = with_page(p, |pg| { if pg.nodes[c].kind == Kind::Text { let par = pg.nodes[c].parent?; let i = pg.nodes[par].children.iter().position(|x| *x == c)?; Some((par, pg.nodes[par].children.get(i + 1).copied())) } else { Some((c, pg.nodes[c].children.get(o).copied())) } }); if let Some((par, before)) = r { with_page(p, |pg| { pg.detach(nn); let _ = pg.insert(par, nn, before); }); } Ok(V::Undef) }); }
    { let (st, cv, sy) = (st.clone(), covered.clone(), sync.clone()); m!("deleteContents", move |_| { let [(a, ao), (b, bo)] = *st.borrow(); let nodes = cv(); with_page(p, |pg| { for k in nodes.iter().rev() { let k = *k; if pg.nodes[k].kind == Kind::Text && (k == a || k == b) { let x = pg.nodes[k].text.clone(); let from = if k == a { crate::adapters::page::u16_to_byte(&x, ao) } else { 0 }; let to = if k == b { crate::adapters::page::u16_to_byte(&x, bo) } else { x.len() }; if from <= to { let nt = format!("{}{}", &x[..from], &x[to..]); pg.set_text_content(k, &nt); } } else if !pg.contains(k, a) && !pg.contains(k, b) { pg.detach(k); } } }); st.borrow_mut()[1] = st.borrow()[0]; sy(); Ok(V::Undef) }); }
    m!("compareBoundaryPoints", |_| Ok(n(0.0)));
    m!("isPointInRange", |_| Ok(V::Bool(false)));
    for (k, x) in [("START_TO_START", 0.0), ("START_TO_END", 1.0), ("END_TO_END", 2.0), ("END_TO_START", 3.0)] { let _ = put(&me, &s(k), n(x)); }
    sync();
    me
}
fn len_of_page(pg: &Page, nn: usize) -> usize { if matches!(pg.nodes[nn].kind, Kind::Text | Kind::Comment) { pg.nodes[nn].text.encode_utf16().count() } else { pg.nodes[nn].children.len() } }
/// document.fonts: the faces a page has are ready at once (the shell loads them before the frame that uses them)
fn fonts_value() -> V {
    let me = obj(vec![("status", s("loaded")), ("size", n(0.0)), ("onloading", V::Null), ("onloadingdone", V::Null), ("onloadingerror", V::Null)]);
    let m2 = me.clone();
    let _ = put(&me, &s("ready"), resolved(m2));
    for (k, f) in [
        ("check", native(|_| Ok(V::Bool(true)))),
        ("load", native(|_| Ok(resolved(arr(vec![]))))),
        ("add", native(|_| Ok(V::Undef))), ("delete", native(|_| Ok(V::Bool(false)))), ("clear", native(|_| Ok(V::Undef))), ("has", native(|_| Ok(V::Bool(false)))),
        ("forEach", native(|_| Ok(V::Undef))), ("values", native(|_| Ok(arr(vec![])))),
        ("addEventListener", native(|_| Ok(V::Undef))), ("removeEventListener", native(|_| Ok(V::Undef))),
    ] { let _ = put(&me, &s(k), f); }
    me
}

// ---- MutationObserver (DOM 4.3) ----------------------------------------------------------------------------------------
/// what one observe() asked for on one node
#[derive(Clone)]
struct MutOpts { child_list: bool, attributes: bool, character_data: bool, subtree: bool, attr_old: bool, text_old: bool, filter: Option<Vec<String>> }
struct MutObs { callback: V, this: V, targets: Vec<(usize, usize, MutOpts)>, records: Vec<V> }
thread_local! {
    static MUTOBS: RefCell<Vec<MutObs>> = const { RefCell::new(Vec::new()) };
    /// a delivery is queued (the "mutation observer microtask queued" flag)
    static MUT_QUEUED: Cell<bool> = const { Cell::new(false) };
}
/// whether page p has an observer watching a node in it: its mutations are recorded only then
fn mut_watch(p: usize) -> bool { MUTOBS.with(|o| o.borrow().iter().any(|x| x.targets.iter().any(|t| t.0 == p))) }
fn mutation_observer(a: &[V]) -> R {
    let cb = arg(a, 0);
    if type_word(&cb) != "function" { return Err(type_error("Failed to construct 'MutationObserver': parameter 1 is not of type 'Function'.")); }
    let id = MUTOBS.with(|o| { let mut o = o.borrow_mut(); o.push(MutObs { callback: cb, this: V::Undef, targets: vec![], records: vec![] }); o.len() - 1 });
    let me = obj(vec![
        ("observe", native(move |a| {
            let Some((p, nn)) = node_of(&arg(a, 0)) else { return Err(type_error("Failed to execute 'observe' on 'MutationObserver': parameter 1 is not of type 'Node'.")) };
            let o = arg(a, 1);
            let get = |k: &str| -> V { if matches!(o, V::Undef | V::Null) { V::Undef } else { property(&o, &s(k)).unwrap_or(V::Undef) } };
            let flag = |k: &str| -> Option<bool> { match get(k) { V::Undef => None, v => Some(truthy(&v)) } };
            let filter = match get("attributeFilter") { V::Undef => None, v => { let len = to_num(&property(&v, &s("length")).unwrap_or(V::Undef)).unwrap_or(0.0) as usize; Some((0..len).map(|i| to_str(&property(&v, &n(i as f64)).unwrap_or(V::Undef)).unwrap_or_default()).collect::<Vec<_>>()) } };
            let (attr_old, text_old) = (flag("attributeOldValue"), flag("characterDataOldValue"));
            // attributes and characterData are implied by their old-value and filter options (DOM 4.3.1 observe steps)
            let attributes = flag("attributes").unwrap_or(attr_old.is_some() || filter.is_some());
            let character_data = flag("characterData").unwrap_or(text_old.is_some());
            let child_list = flag("childList").unwrap_or(false);
            if !child_list && !attributes && !character_data { return Err(type_error("Failed to execute 'observe' on 'MutationObserver': The options object must set at least one of 'attributes', 'characterData', or 'childList' to true.")); }
            if attr_old == Some(true) && !attributes || filter.is_some() && !attributes { return Err(type_error("Failed to execute 'observe' on 'MutationObserver': The options object may only set 'attributeOldValue' or 'attributeFilter' when 'attributes' is true or not present.")); }
            if text_old == Some(true) && !character_data { return Err(type_error("Failed to execute 'observe' on 'MutationObserver': The options object may only set 'characterDataOldValue' to true when 'characterData' is true or not present.")); }
            let opts = MutOpts { child_list, attributes, character_data, subtree: flag("subtree").unwrap_or(false), attr_old: attr_old.unwrap_or(false), text_old: text_old.unwrap_or(false), filter };
            MUTOBS.with(|os| { let mut os = os.borrow_mut(); let t = &mut os[id].targets; match t.iter_mut().find(|x| x.0 == p && x.1 == nn) { Some(x) => x.2 = opts, None => t.push((p, nn, opts)) } });
            with_page(p, |pg| pg.record_mutations = true);
            Ok(V::Undef)
        })),
        ("disconnect", native(move |_| {
            let pages: Vec<usize> = MUTOBS.with(|os| { let mut os = os.borrow_mut(); let ps = os[id].targets.iter().map(|t| t.0).collect(); os[id].targets.clear(); os[id].records.clear(); ps });
            for p in pages { if !mut_watch(p) { with_page(p, |pg| { pg.record_mutations = false; pg.mutations.clear(); }); } }
            Ok(V::Undef)
        })),
        ("takeRecords", native(move |_| Ok(arr(MUTOBS.with(|os| std::mem::take(&mut os.borrow_mut()[id].records)))))),
    ]);
    MUTOBS.with(|o| o.borrow_mut()[id].this = me.clone());
    Ok(me)
}
/// hand page p's new mutations to the observers whose observe() covers them, and queue their delivery as a microtask
fn queue_mutations(p: usize, muts: Vec<page::Mutation>) {
    // each record's target's inclusive ancestors, read once
    let chains: Vec<Vec<usize>> = PAGES.with(|ps| { let ps = ps.borrow(); muts.iter().map(|m| { let mut v = vec![]; let mut x = Some(m.target); while let Some(n) = x { v.push(n); x = ps[p].nodes[n].parent; } v }).collect() });
    let mut any = false;
    let count = MUTOBS.with(|o| o.borrow().len());
    for id in 0..count {
        let targets = MUTOBS.with(|o| o.borrow()[id].targets.iter().filter(|t| t.0 == p).map(|t| (t.1, t.2.clone())).collect::<Vec<_>>());
        if targets.is_empty() { continue; }
        let mut recs = vec![];
        for (m, chain) in muts.iter().zip(&chains) {
            // the options of the nearest observed inclusive ancestor that covers it (one record per observer)
            let mut want: Option<&MutOpts> = None; let mut old = false;
            for (nn, o) in &targets {
                let Some(depth) = chain.iter().position(|x| x == nn) else { continue };
                if depth > 0 && !o.subtree { continue; }
                let ok = match m.kind { "childList" => o.child_list, "attributes" => o.attributes && o.filter.as_ref().map_or(true, |f| m.attr.as_ref().is_some_and(|a| f.contains(a))), _ => o.character_data };
                if !ok { continue; }
                old |= match m.kind { "attributes" => o.attr_old, "characterData" => o.text_old, _ => false };
                want = Some(o);
            }
            if want.is_none() { continue; }
            let nv = |x: Option<usize>| x.map_or(V::Null, |x| node_value(p, x));
            let list = |xs: &[usize]| collection(xs.iter().map(|x| node_value(p, *x)).collect());
            recs.push(obj(vec![
                ("type", s(m.kind)), ("target", node_value(p, m.target)), ("addedNodes", list(&m.added)), ("removedNodes", list(&m.removed)),
                ("previousSibling", nv(m.prev)), ("nextSibling", nv(m.next)), ("attributeName", m.attr.as_deref().map_or(V::Null, s)), ("attributeNamespace", V::Null),
                ("oldValue", if old { m.old.as_deref().map_or(V::Null, s) } else { V::Null }),
            ]));
        }
        if !recs.is_empty() { any = true; MUTOBS.with(|o| o.borrow_mut()[id].records.extend(recs)); }
    }
    if any && !MUT_QUEUED.with(|q| q.replace(true)) {
        // a microtask where the host gives one; else the next frame delivers them
        let qm = match crate::adapters::js::port("global.queueMicrotask", &[]) { Some(Ok(f)) if type_word(&f) == "function" => f, _ => V::Undef };
        let queued = !matches!(qm, V::Undef) && call(&qm, &[native(|_| { deliver_mutations()?; Ok(V::Undef) })]).is_ok();
        if !queued { LATER_MUT.with(|l| l.set(true)); }
    }
}
thread_local! { static LATER_MUT: Cell<bool> = const { Cell::new(false) }; }
/// notify every observer with records (DOM 4.3 "notify mutation observers"): each gets its records and itself
pub fn deliver_mutations() -> Result<bool, V> {
    MUT_QUEUED.with(|q| q.set(false)); LATER_MUT.with(|l| l.set(false));
    let calls: Vec<(V, V, Vec<V>)> = MUTOBS.with(|os| os.borrow_mut().iter_mut().filter(|o| !o.records.is_empty()).map(|o| (o.callback.clone(), o.this.clone(), std::mem::take(&mut o.records))).collect());
    let any = !calls.is_empty();
    for (cb, this, recs) in calls { if let Err(e) = call_this(&cb, &this, &[arr(recs), this.clone()]) { report_error(&e); } }
    Ok(any)
}
/// records waiting for a frame because no microtask could be queued
pub fn mutations_pending() -> bool { LATER_MUT.with(|l| l.get()) }

#[cfg(test)]
mod scroll_event_tests {
    use super::*;
    /// two moves of one scroller in a frame queue one scroll event; another scroller gets its own
    #[test]
    fn scroll_events_join_once_per_element_and_frame() {
        LATER.with(|l| l.borrow_mut().clear());
        fire_later(0, 5, "scroll"); fire_later(0, 5, "scroll"); fire_later(0, 6, "scroll"); fire_later(0, 5, "click"); fire_later(0, 5, "click");
        let q: Vec<(usize, String)> = LATER.with(|l| l.borrow().iter().map(|x| (x.1, x.2.clone())).collect());
        assert_eq!(q, vec![(5, "scroll".to_string()), (6, "scroll".to_string()), (5, "click".to_string()), (5, "click".to_string())]);
        LATER.with(|l| l.borrow_mut().clear());
    }
}
