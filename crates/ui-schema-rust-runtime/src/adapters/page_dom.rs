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
use crate::adapters::style;
use crate::rt::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// a page's window
const WINDOW: usize = usize::MAX;

/// a node's value: its page and place change only when a node moves to another page (a pop-out adopts it)
pub struct DomNode { pub page: Cell<usize>, pub node: Cell<usize>, expando: RefCell<Vec<(String, V)>> }
pub struct StyleDecl { page: usize, node: usize }
pub struct ClassList { page: usize, node: usize }
pub struct Dataset { page: usize, node: usize }
pub struct ComputedDecl { page: usize, node: usize }
pub struct WindowV { pub page: usize, expando: RefCell<Vec<(String, V)>> }
/// `for_drag`: made by a drag the user started; one made by script (new DataTransfer()) keeps its effects at "none" as
/// Chromium does (setters only work on a drag's own data transfer)
pub struct DataTransferV { data: RefCell<Vec<(String, String)>>, effect_allowed: RefCell<String>, drop_effect: RefCell<String>, for_drag: bool }
/// an event: its fields (type, bubbles, clientX ...), the node it is at, and its flags
pub struct DomEvent { fields: RefCell<Vec<(String, V)>>, stop: Cell<bool>, stop_now: Cell<bool>, prevented: Cell<bool>, passive: Cell<bool>, class: String }
pub struct Observer { id: usize }
macro_rules! host { ($t:ty, $k:literal) => { impl Host for $t { fn kind(&self) -> &'static str { $k } fn as_any(&self) -> &dyn std::any::Any { self } } } }
host!(DomNode, "dom-node"); host!(StyleDecl, "dom-style"); host!(ClassList, "dom-classlist"); host!(Dataset, "dom-dataset"); host!(ComputedDecl, "dom-computed");
host!(WindowV, "dom-window"); host!(DataTransferV, "dom-datatransfer"); host!(DomEvent, "dom-event"); host!(Observer, "dom-observer");

struct Listener { page: usize, node: usize, kind: String, f: V, capture: bool, once: bool, passive: bool, removed: Rc<Cell<bool>> }
struct ResizeObs { callback: V, this: V, targets: Vec<(usize, usize, Option<[f64; 2]>)>, live: bool }

thread_local! {
    static PAGES: RefCell<Vec<Page>> = RefCell::new(vec![Page::new(1024.0, 768.0)]);
    static HANDLES: RefCell<HashMap<(usize, usize), V>> = RefCell::new(HashMap::new());
    static WINDOWS: RefCell<HashMap<usize, V>> = RefCell::new(HashMap::new());
    static LISTENERS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) };
    // text is measured by the font engine that will draw it, from the first script on (egui's, before any frame)
    static FONTS: RefCell<Rc<dyn Fonts>> = RefCell::new(default_fonts());
    static OBSERVERS: RefCell<Vec<ResizeObs>> = const { RefCell::new(Vec::new()) };
    /// pointer capture: (page, pointerId) -> node
    static CAPTURE: RefCell<Vec<(usize, i64, usize)>> = const { RefCell::new(Vec::new()) };
    static ADOPTED: RefCell<Vec<(usize, V)>> = const { RefCell::new(Vec::new()) };
}

// ---- the pages -------------------------------------------------------------------------------------------------------
/// run f on page p (the page stays borrowed only while f runs: never call JavaScript inside)
pub fn with_page<T>(p: usize, f: impl FnOnce(&mut Page) -> T) -> T { PAGES.with(|ps| { let mut ps = ps.borrow_mut(); while ps.len() <= p { ps.push(Page::new(1024.0, 768.0)); } f(&mut ps[p]) }) }
/// a new page (a pop-out window's document); its number
pub fn new_page(w: f64, h: f64) -> usize { PAGES.with(|ps| { let mut ps = ps.borrow_mut(); ps.push(Page::new(w, h)); ps.len() - 1 }) }
pub fn page_count() -> usize { PAGES.with(|ps| ps.borrow().len()) }
#[cfg(feature = "ui-egui")]
fn default_fonts() -> Rc<dyn Fonts> { crate::adapters::page_egui::headless_fonts() }
#[cfg(not(feature = "ui-egui"))]
fn default_fonts() -> Rc<dyn Fonts> { Rc::new(PlainFonts) }
pub fn set_fonts(f: Rc<dyn Fonts>) { FONTS.with(|x| *x.borrow_mut() = f); with_all(|p| p.changed()); }
fn with_all(f: impl Fn(&mut Page)) { PAGES.with(|ps| for p in ps.borrow_mut().iter_mut() { f(p) }) }
fn with_all_any(f: impl Fn(&Page) -> bool) -> bool { PAGES.with(|ps| ps.borrow().iter().any(|p| f(p))) }
pub fn fonts() -> Rc<dyn Fonts> { FONTS.with(|f| f.borrow().clone()) }
/// lay page p out now (when anything changed)
pub fn layout(p: usize) { let f = fonts(); with_page(p, |pg| pg.layout(&*f)); }

/// the value for node n of page p (one value per node, so identity holds)
pub fn node_value(p: usize, n: usize) -> V {
    if let Some(v) = HANDLES.with(|h| h.borrow().get(&(p, n)).cloned()) { return v; }
    let v = V::Host(Rc::new(DomNode { page: Cell::new(p), node: Cell::new(n), expando: RefCell::new(vec![]) }));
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
    if id == "js.globalNamed" { let name = to_str(&arg(args, 0)).ok()?; return global(&name, &[]); }
    if id == "js.construct" { let c = arg(args, 0); if CTORS.with(|cs| cs.borrow().iter().any(|(_, f)| strict_eq(f, &c))) { return Some(call(&c, args.get(1..).unwrap_or(&[]))); } return None; }
    // animation frames are the page's: callbacks run at the shell's next frame, before layout (run_animation_frames)
    if id == "js.requestAnimationFrame" { return Some(request_frame(&arg(args, 0))); }
    if id == "js.cancelAnimationFrame" { cancel_frame(&arg(args, 0)); return Some(Ok(V::Undef)); }
    let name = id.strip_prefix("js.global.").or_else(|| id.strip_prefix("js.value."))?;
    global(name, args)
}

// ---- the page's address --------------------------------------------------------------------------------------------
/// where a page is, for code that reads location (same-origin checks, URLs resolved against the page): an app's page
/// has no web address, so the main page is app://local/ unless the shell sets one; a window it opens gets the URL it was
/// opened with, resolved against its opener's
pub const APP_URL: &str = "app://local/";
thread_local! { static URLS: RefCell<Vec<(usize, String)>> = const { RefCell::new(Vec::new()) }; }
pub fn set_url(p: usize, url: &str) { URLS.with(|u| { let mut u = u.borrow_mut(); u.retain(|x| x.0 != p); u.push((p, url.to_string())); }); }
pub fn url_of(p: usize) -> String { URLS.with(|u| u.borrow().iter().find(|x| x.0 == p).map(|x| x.1.clone())).unwrap_or_else(|| APP_URL.into()) }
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
    for (_, f) in due { if let Err(e) = call(&f, &[n(now)]) { report_error(&e); } }
}
pub fn global(name: &str, _args: &[V]) -> Option<R> {
    let w = window_value(0);
    Some(match name {
        "document" => Ok(node_value(0, 0)),
        "window" | "self" | "globalThis" => Ok(w),
        "getComputedStyle" | "matchMedia" | "innerWidth" | "innerHeight" | "devicePixelRatio" | "screenX" | "screenY" | "scrollX" | "scrollY" | "ResizeObserver" | "MutationObserver" | "requestAnimationFrame" | "cancelAnimationFrame" | "location"
        | "Event" | "CustomEvent" | "MouseEvent" | "PointerEvent" | "KeyboardEvent" | "FocusEvent" | "DragEvent" | "WheelEvent" | "UIEvent" | "DOMRect" | "DataTransfer" => window_member(0, name),
        _ if node_class(name) => window_member(0, name),
        _ => return None,
    })
}

/// the DOM's node classes a script may name (instanceof, constructors)
fn node_class(name: &str) -> bool {
    matches!(name, "Node" | "EventTarget" | "Element" | "HTMLElement" | "SVGElement" | "SVGSVGElement" | "Text" | "Comment" | "CharacterData" | "DocumentFragment" | "Document")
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
thread_local! { static COLLECTIONS: RefCell<Vec<std::rc::Weak<RefCell<Vec<V>>>>> = const { RefCell::new(Vec::new()) }; }
fn collection(xs: Vec<V>) -> V {
    let v = arr(xs);
    if let V::Arr(a) = &v { COLLECTIONS.with(|c| { let mut c = c.borrow_mut(); if c.len() > 256 { c.retain(|w| w.strong_count() > 0); } c.push(Rc::downgrade(a)); }); }
    v
}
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

// constructors made once, so instanceof can tell them apart
thread_local! { static CTORS: RefCell<Vec<(String, V)>> = const { RefCell::new(Vec::new()) }; }
fn ctor(name: &str) -> V {
    if let Some(v) = CTORS.with(|c| c.borrow().iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())) { return v; }
    let nm = name.to_string();
    let f = match name {
        "ResizeObserver" => native(|a| { let id = OBSERVERS.with(|o| { let mut o = o.borrow_mut(); o.push(ResizeObs { callback: arg(a, 0), this: V::Undef, targets: vec![], live: true }); o.len() - 1 }); let v = V::Host(Rc::new(Observer { id })); OBSERVERS.with(|o| o.borrow_mut()[id].this = v.clone()); Ok(v) }),
        // MutationObserver: observed, never delivered (no library this layer serves depends on its records)
        "MutationObserver" => native(|_| Ok(obj(vec![("observe", native(|_| Ok(V::Undef))), ("disconnect", native(|_| Ok(V::Undef))), ("takeRecords", native(|_| Ok(arr(vec![]))))]))),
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
        let chain: &[&str] = match e.class.as_str() { "PointerEvent" => &["PointerEvent", "MouseEvent", "UIEvent", "Event"], "DragEvent" | "WheelEvent" => &[e.class.as_str(), "MouseEvent", "UIEvent", "Event"], "MouseEvent" | "KeyboardEvent" | "FocusEvent" => &[e.class.as_str(), "UIEvent", "Event"], "CustomEvent" => &["CustomEvent", "Event"], _ => &["Event"] };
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
        "window" | "self" | "globalThis" | "parent" | "top" => window_value(p),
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
        "ResizeObserver" | "MutationObserver" | "Event" | "CustomEvent" | "MouseEvent" | "PointerEvent" | "KeyboardEvent" | "FocusEvent" | "DragEvent" | "WheelEvent" | "UIEvent" | "DOMRect" | "DataTransfer" => ctor(k),
        _ if node_class(k) => ctor(k),
        "location" => location_value(p),
        "requestAnimationFrame" => native(|a| request_frame(&arg(a, 0))),
        "cancelAnimationFrame" => native(|a| { cancel_frame(&arg(a, 0)); Ok(V::Undef) }),
        "setTimeout" | "clearTimeout" | "setInterval" | "clearInterval" | "queueMicrotask" | "performance" | "navigator" | "localStorage" | "sessionStorage" | "console" =>
            crate::adapters::js::port(&format!("global.{k}"), &[]).unwrap_or(Ok(V::Undef))?,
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
fn fire_later(p: usize, n: usize, t: &str) { LATER.with(|l| l.borrow_mut().push((p, n, t.into()))); }
/// an error a shell caught from page code, reported as a browser reports an uncaught one (console.error)
pub fn report_error(e: &V) { crate::bridge::host_global("console.error", &[error_text(e)]).ok(); }
/// work queued for the next frame (events to fire, transitions to end)
pub fn has_pending() -> bool { FRAMES.with(|q| !q.borrow().0.is_empty()) || LATER.with(|l| !l.borrow().is_empty()) || with_all_any(|p| !p.touched.is_empty()) }
/// events queued for the next turn (a pop-out's load): the shell runs them each frame
pub fn run_later() -> Result<(), V> { let due = LATER.with(|l| std::mem::take(&mut *l.borrow_mut())); for (p, n, t) in due { fire_simple(p, n, &t, false)?; } Ok(()) }

// ---- members -----------------------------------------------------------------------------------------------------------
/// a property of one of this layer's values (None: not ours)
pub fn member(v: &V, k: &str) -> Option<R> {
    let V::Host(h) = v else { return None };
    let a = h.as_any();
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
/// a page value another engine holds (a test host's window, document, an element): handed over live, by number for good,
/// so the host reads, writes and calls it through a stand-in and identity holds both ways. Its class, the most specific
/// one a browser gives it (HTMLDivElement, Document, PointerEvent ...); None: not one of this layer's
pub fn live_kind(v: &V) -> Option<String> {
    let V::Host(h) = v else { return None };
    let a = h.as_any();
    Some(if let Some(d) = a.downcast_ref::<DomNode>() {
        with_page(d.page.get(), |p| { let x = &p.nodes[d.node.get()]; match x.kind { Kind::Document => "Document".into(), Kind::Text => "Text".into(), Kind::Comment => "Comment".into(), Kind::Fragment => "DocumentFragment".into(),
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
        "PointerEvent" | "DragEvent" | "WheelEvent" => "MouseEvent", "MouseEvent" | "KeyboardEvent" | "FocusEvent" | "InputEvent" => "UIEvent", "UIEvent" | "CustomEvent" => "Event",
        "HTMLElement" | "SVGElement" => "Element", "SVGSVGElement" => "SVGElement", "Text" | "Comment" => "CharacterData",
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
    if a.is::<DomNode>() { return &["addEventListener", "after", "animate", "append", "appendChild", "before", "blur", "click", "cloneNode", "closest", "compareDocumentPosition", "contains", "createComment", "createDocumentFragment", "createElement", "createElementNS", "createTextNode", "dispatchEvent", "elementFromPoint", "elementsFromPoint", "focus", "getAnimations", "getAttribute", "getAttributeNS", "getAttributeNames", "getBoundingClientRect", "getClientRects", "getElementById", "getElementsByClassName", "getElementsByTagName", "getRootNode", "hasAttribute", "hasChildNodes", "hasFocus", "hasPointerCapture", "hidePopover", "insertBefore", "isSameNode", "matches", "normalize", "prepend", "querySelector", "querySelectorAll", "releasePointerCapture", "remove", "removeAttribute", "removeAttributeNS", "removeChild", "removeEventListener", "replaceChild", "replaceChildren", "replaceWith", "scrollBy", "scrollIntoView", "scrollTo", "select", "setAttribute", "setAttributeNS", "setPointerCapture", "showPopover", "toggleAttribute", "togglePopover", "webkitMatchesSelector"]; }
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
            "observe" => { let (p, nn) = need_node(&arg(args, 0), "observe")?; OBSERVERS.with(|os| { let mut os = os.borrow_mut(); let ob = &mut os[id]; ob.live = true; if !ob.targets.iter().any(|t| t.0 == p && t.1 == nn) { ob.targets.push((p, nn, None)); } }); V::Undef }
            "unobserve" => { let (p, nn) = need_node(&arg(args, 0), "unobserve")?; OBSERVERS.with(|os| os.borrow_mut()[id].targets.retain(|t| !(t.0 == p && t.1 == nn))); V::Undef }
            "disconnect" => { OBSERVERS.with(|os| { let mut os = os.borrow_mut(); os[id].targets.clear(); }); V::Undef }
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
fn boxes_of(p: usize, nn: usize) -> Option<page::Boxes> { layout(p); with_page(p, |pg| pg.boxes_now(nn)) }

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
        "childNodes" => collection(kids(false).into_iter().map(|c| node_value(p, c)).collect()),
        "children" => collection(kids(true).into_iter().map(|c| node_value(p, c)).collect()),
        "firstChild" => opt_node(p, kids(false).first().copied()), "lastChild" => opt_node(p, kids(false).last().copied()),
        "firstElementChild" => opt_node(p, kids(true).first().copied()), "lastElementChild" => opt_node(p, kids(true).last().copied()),
        "childElementCount" => n(kids(true).len() as f64),
        "nextSibling" => sib(1, false), "previousSibling" => sib(-1, false), "nextElementSibling" => sib(1, true), "previousElementSibling" => sib(-1, true),
        "ownerDocument" => if kind == Kind::Document { V::Null } else { node_value(p, 0) },
        "defaultView" if kind == Kind::Document => window_value(p),
        "isConnected" => V::Bool(with_page(p, |pg| pg.is_connected(nn))),
        "textContent" | "innerText" => if kind == Kind::Document { V::Null } else { s(&with_page(p, |pg| pg.text_content(nn))) },
        "data" | "nodeValue" | "wholeText" => if matches!(kind, Kind::Text | Kind::Comment) { s(&with_page(p, |pg| pg.nodes[nn].text.clone())) } else { V::Null },
        "length" if matches!(kind, Kind::Text | Kind::Comment) => n(with_page(p, |pg| pg.nodes[nn].text.encode_utf16().count()) as f64),
        "id" => s(&with_page(p, |pg| pg.attr(nn, "id").unwrap_or("").to_string())),
        "className" => if svg { obj(vec![("baseVal", s(&with_page(p, |pg| pg.attr(nn, "class").unwrap_or("").to_string())))]) } else { s(&with_page(p, |pg| pg.attr(nn, "class").unwrap_or("").to_string())) },
        "classList" => V::Host(Rc::new(ClassList { page: p, node: nn })),
        "style" => V::Host(Rc::new(StyleDecl { page: p, node: nn })),
        "dataset" => V::Host(Rc::new(Dataset { page: p, node: nn })),
        "title" | "placeholder" | "type" | "name" | "href" | "rel" | "src" | "alt" | "role" | "popover" | "lang" | "dir" => if kind == Kind::Document && k == "title" { s(&with_page(p, |pg| doc_title(pg))) } else { s(&with_page(p, |pg| pg.attr(nn, k).unwrap_or("").to_string())) },
        "value" => s(&with_page(p, |pg| pg.attr(nn, "value").unwrap_or("").to_string())),
        "checked" | "disabled" | "hidden" | "readOnly" | "required" | "multiple" => V::Bool(with_page(p, |pg| pg.attr(nn, &k.to_ascii_lowercase()).is_some())),
        "draggable" => V::Bool(with_page(p, |pg| pg.attr(nn, "draggable") == Some("true") || (pg.nodes[nn].tag == "img") || (pg.nodes[nn].tag == "a" && pg.attr(nn, "href").is_some()))),
        "tabIndex" => n(with_page(p, |pg| pg.attr(nn, "tabindex").and_then(|t| t.trim().parse::<f64>().ok()).unwrap_or(if matches!(pg.nodes[nn].tag.as_str(), "input" | "button" | "select" | "textarea" | "a") { 0.0 } else { -1.0 }))),
        "shadowRoot" | "assignedSlot" => V::Null,
        "attributes" => arr(with_page(p, |pg| pg.nodes[nn].attrs.clone()).into_iter().map(|(a, b)| obj(vec![("name", s(&a)), ("value", s(&b)), ("localName", s(&a))])).collect()),
        // the document
        "documentElement" if kind == Kind::Document => opt_node(p, with_page(p, |pg| pg.document_element())),
        "body" if kind == Kind::Document => opt_node(p, with_page(p, |pg| pg.body())),
        "head" if kind == Kind::Document => opt_node(p, with_page(p, |pg| pg.head())),
        "activeElement" if kind == Kind::Document => opt_node(p, with_page(p, |pg| pg.holder("focus").or_else(|| pg.body()))),
        "readyState" if kind == Kind::Document => s("complete"),
        "visibilityState" if kind == Kind::Document => s("visible"),
        "hidden" if kind == Kind::Document => V::Bool(false),
        "URL" | "documentURI" if kind == Kind::Document => s("app:/"),
        "location" if kind == Kind::Document => window_member(p, "location")?,
        "styleSheets" if kind == Kind::Document => arr(with_page(p, |pg| { let mut out = vec![]; let mut st = vec![0usize]; while let Some(x) = st.pop() { if pg.nodes[x].tag == "style" { out.push(pg.text_content(x)); } st.extend(pg.nodes[x].children.iter().rev().copied()); } out }).into_iter().map(|t| obj(vec![("href", V::Null), ("type", s("text/css")), ("cssRules", arr(crate::adapters::page_css::split_top(&t, '}').into_iter().filter(|r| !r.trim().is_empty()).map(|r| obj(vec![("cssText", s(&format!("{}}}", r.trim())))])).collect()))])).collect()),
        "adoptedStyleSheets" if kind == Kind::Document => ADOPTED.with(|a| a.borrow().iter().find(|(pp, _)| *pp == p).map(|(_, v)| v.clone())).unwrap_or_else(|| arr(vec![])),
        // boxes
        "offsetWidth" | "offsetHeight" | "offsetLeft" | "offsetTop" | "clientWidth" | "clientHeight" | "clientLeft" | "clientTop" | "scrollWidth" | "scrollHeight" | "offsetParent" => {
            let Some(b) = boxes_of(p, nn) else { return Ok(if k == "offsetParent" { V::Null } else { n(0.0) }) };
            let inline = with_page(p, |pg| pg.computed_now(nn).map_or(false, |c| c.display == "inline"));
            let [x, y, w, h] = b.border;
            let [bt, br, bb, bl] = b.borders;
            let op = b.offset_parent.and_then(|o| boxes_of(p, o).map(|ob| (o, ob)));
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
            if NODE_METHODS.contains(&k) { let (vv, kk) = (v.clone(), k.to_string()); return Ok(native(move |a| match method(&vv, &kk, a) { Some(r) => r, None => Err(type_error("not a function")) })); }
            V::Undef
        }
    })
}
const NODE_METHODS: &[&str] = &["appendChild", "append", "prepend", "insertBefore", "removeChild", "replaceChild", "remove", "replaceChildren", "replaceWith", "before", "after", "cloneNode", "contains", "getRootNode", "hasChildNodes",
    "setAttribute", "getAttribute", "removeAttribute", "hasAttribute", "toggleAttribute", "setAttributeNS", "getAttributeNS", "removeAttributeNS", "getAttributeNames", "getBoundingClientRect", "getClientRects", "querySelector", "querySelectorAll", "closest", "matches",
    "getElementById", "getElementsByClassName", "getElementsByTagName", "addEventListener", "removeEventListener", "dispatchEvent", "focus", "blur", "click", "setPointerCapture", "releasePointerCapture", "hasPointerCapture", "scrollIntoView", "scrollTo", "scrollBy",
    "select", "showPopover", "hidePopover", "togglePopover", "createElement", "createElementNS", "createTextNode", "createComment", "createDocumentFragment", "elementFromPoint", "elementsFromPoint", "hasFocus", "compareDocumentPosition", "isSameNode", "isEqualNode", "normalize", "animate", "getAnimations"];

fn node_put(d: &DomNode, k: &str, x: V) -> Result<(), V> {
    let (p, nn) = (d.page.get(), d.node.get());
    let text = |x: &V| -> Result<String, V> { Ok(if matches!(x, V::Null | V::Undef) { String::new() } else { to_str(x)? }) };
    match k {
        "textContent" | "innerText" | "data" | "nodeValue" => { let t = text(&x)?; with_page(p, |pg| pg.set_text_content(nn, &t)); }
        "innerHTML" => { let t = text(&x)?; if !t.trim().is_empty() && t.contains('<') { return Err(dom_error("NotSupportedError", "innerHTML with markup is not supported by the page layer")); } with_page(p, |pg| pg.set_text_content(nn, &t)); }
        "title" if with_page(p, |pg| pg.nodes[nn].kind) == Kind::Document => { let t = text(&x)?; with_page(p, |pg| set_doc_title(pg, &t)); }
        "id" | "className" | "title" | "placeholder" | "type" | "name" | "href" | "rel" | "src" | "alt" | "role" | "popover" | "lang" | "dir" | "value" => { let t = text(&x)?; let a = if k == "className" { "class" } else { k }; with_page(p, |pg| pg.set_attr(nn, a, &t)); }
        "checked" | "disabled" | "hidden" | "readOnly" | "required" | "multiple" => { let on = truthy(&x); let a = k.to_ascii_lowercase(); with_page(p, |pg| if on { pg.set_attr(nn, &a, "") } else { pg.remove_attr(nn, &a) }); }
        "draggable" => { let on = truthy(&x); with_page(p, |pg| pg.set_attr(nn, "draggable", if on { "true" } else { "false" })); }
        "tabIndex" => { let t = to_num(&x)?; with_page(p, |pg| pg.set_attr(nn, "tabindex", &format!("{}", t as i64))); }
        "scrollLeft" | "scrollTop" => {
            let t = to_num(&x)?;
            layout(p);
            with_page(p, |pg| { let b = pg.boxes_now(nn).unwrap_or_default(); let (cw, ch) = (b.border[2] - b.borders[1] - b.borders[3], b.border[3] - b.borders[0] - b.borders[2]);
                let s0 = &mut pg.nodes[nn].scroll; if k == "scrollLeft" { s0.0 = t.clamp(0.0, (b.scroll_size[0] - cw).max(0.0)); } else { s0.1 = t.clamp(0.0, (b.scroll_size[1] - ch).max(0.0)); } pg.changed(); });
        }
        "style" => { let t = text(&x)?; with_page(p, |pg| pg.set_style_text(nn, &t)); }
        "adoptedStyleSheets" => { ADOPTED.with(|a| { let mut a = a.borrow_mut(); a.retain(|(pp, _)| *pp != p); a.push((p, x.clone())); }); let texts: Vec<String> = spread(&x).iter().map(|sh| to_str(&property(sh, &s("__text")).unwrap_or(V::Undef)).unwrap_or_default()).collect(); with_page(p, |pg| { pg.extra_sheets = texts.iter().map(|t| { let mut sh = crate::adapters::page_css::Sheet::default(); sh.insert(t); sh }).collect(); pg.changed(); }); }
        _ => { let mut e = d.expando.borrow_mut(); e.retain(|(kk, _)| kk != k); e.push((k.into(), x)); }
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
        "cloneNode" => { let deep = truthy(&a(0)); node_value(p, with_page(p, |pg| pg.clone_node(nn, deep))) }
        "contains" => match a(0) { V::Null | V::Undef => V::Bool(false), x => { let (pp, c) = need_node(&x, "contains")?; V::Bool(pp == p && with_page(p, |pg| pg.contains(nn, c))) } },
        "getRootNode" => { let mut r = nn; with_page(p, |pg| while let Some(x) = pg.nodes[r].parent { r = x; }); node_value(p, r) }
        "hasChildNodes" => V::Bool(with_page(p, |pg| !pg.nodes[nn].children.is_empty())),
        "isSameNode" => V::Bool(node_of(&a(0)) == Some((p, nn))),
        "compareDocumentPosition" => { let (_, o) = need_node(&a(0), "compareDocumentPosition")?; n(with_page(p, |pg| if pg.contains(nn, o) && o != nn { 20.0 } else if pg.contains(o, nn) && o != nn { 10.0 } else if o == nn { 0.0 } else { 4.0 })) }
        "normalize" => V::Undef,
        "setAttribute" | "setAttributeNS" => { let off = if k == "setAttributeNS" { 1 } else { 0 }; let (name, val) = (to_str(&a(off))?, to_str(&a(off + 1))?); let name = name.rsplit(':').next().unwrap_or(&name).to_string(); with_page(p, |pg| pg.set_attr(nn, &name, &val)); V::Undef }
        "getAttribute" | "getAttributeNS" => { let name = to_str(&a(if k == "getAttributeNS" { 1 } else { 0 }))?.to_ascii_lowercase(); with_page(p, |pg| if name == "style" { let t = pg.style_text(nn); if t.is_empty() { pg.attr(nn, "style").map(s).unwrap_or(V::Null) } else { s(&t) } } else { crate::adapters::page_css::Tree::attr(pg, nn, &name).map(s).unwrap_or(V::Null) }) }
        "removeAttribute" | "removeAttributeNS" => { let name = to_str(&a(if k == "removeAttributeNS" { 1 } else { 0 }))?; with_page(p, |pg| pg.remove_attr(nn, &name)); V::Undef }
        "hasAttribute" => { let name = to_str(&a(0))?.to_ascii_lowercase(); V::Bool(with_page(p, |pg| pg.nodes[nn].attrs.iter().any(|(x, _)| *x == name))) }
        "toggleAttribute" => { let name = to_str(&a(0))?.to_ascii_lowercase(); let has = with_page(p, |pg| pg.nodes[nn].attrs.iter().any(|(x, _)| *x == name)); let want = match a(1) { V::Undef => !has, x => truthy(&x) }; with_page(p, |pg| if want { if !has { pg.set_attr(nn, &name, "") } } else { pg.remove_attr(nn, &name) }); V::Bool(want) }
        "getAttributeNames" => arr(with_page(p, |pg| pg.nodes[nn].attrs.iter().map(|(x, _)| s(x)).collect())),
        "getBoundingClientRect" => rect_value(boxes_of(p, nn).map(|b| b.border).unwrap_or([0.0; 4])),
        "getClientRects" => arr(boxes_of(p, nn).map(|b| vec![rect_value(b.border)]).unwrap_or_default()),
        "querySelector" | "querySelectorAll" | "getElementsByClassName" | "getElementsByTagName" => {
            let q = to_str(&a(0))?;
            let sel = match k { "getElementsByClassName" => q.split_whitespace().map(|c| format!(".{c}")).collect::<String>(), "getElementsByTagName" => q.clone(), _ => q };
            let found = with_page(p, |pg| pg.query(nn, &sel, k == "querySelector")).map_err(|_| dom_error("SyntaxError", &format!("'{sel}' is not a valid selector")))?;
            if k == "querySelector" { opt_node(p, found.first().copied()) } else { collection(found.into_iter().map(|x| node_value(p, x)).collect()) }
        }
        "getElementById" => { let id = to_str(&a(0))?; opt_node(p, with_page(p, |pg| pg.query(nn, &format!("[id=\"{}\"]", id.replace('"', "\\\"")), true).ok().and_then(|l| l.first().copied()))) }
        "closest" => { let q = to_str(&a(0))?; opt_node(p, with_page(p, |pg| pg.closest(nn, &q)).map_err(|_| dom_error("SyntaxError", "not a valid selector"))?) }
        "matches" | "webkitMatchesSelector" => { let q = to_str(&a(0))?; V::Bool(with_page(p, |pg| pg.matches_selector(nn, &q)).map_err(|_| dom_error("SyntaxError", "not a valid selector"))?) }
        "addEventListener" => add_listener(p, nn, args)?,
        "removeEventListener" => remove_listener(p, nn, args)?,
        "dispatchEvent" => V::Bool(dispatch(p, nn, &a(0))?),
        "focus" => { focus(p, Some(nn))?; V::Undef }
        "blur" => { if with_page(p, |pg| pg.holder("focus")) == Some(nn) { focus(p, None)?; } V::Undef }
        "click" => { let ev = make_event("MouseEvent", "click", &obj(vec![("bubbles", V::Bool(true)), ("cancelable", V::Bool(true)), ("composed", V::Bool(true))])); dispatch(p, nn, &ev)?; V::Undef }
        "setPointerCapture" => { let id = to_num(&a(0))? as i64; CAPTURE.with(|c| { let mut c = c.borrow_mut(); c.retain(|x| !(x.0 == p && x.1 == id)); c.push((p, id, nn)); }); V::Undef }
        "releasePointerCapture" => { let id = to_num(&a(0))? as i64; CAPTURE.with(|c| c.borrow_mut().retain(|x| !(x.0 == p && x.1 == id && x.2 == nn))); V::Undef }
        "hasPointerCapture" => { let id = to_num(&a(0))? as i64; V::Bool(CAPTURE.with(|c| c.borrow().iter().any(|x| x.0 == p && x.1 == id && x.2 == nn))) }
        "scrollIntoView" => { scroll_into_view(p, nn); V::Undef }
        "scrollTo" | "scrollBy" => {
            let (mut x, mut y) = with_page(p, |pg| pg.nodes[nn].scroll);
            let (dx, dy) = match a(0) { V::Obj(_) => (to_num(&property(&a(0), &s("left"))?).ok(), to_num(&property(&a(0), &s("top"))?).ok()), x0 => (to_num(&x0).ok(), to_num(&a(1)).ok()) };
            if k == "scrollTo" { if let Some(v0) = dx { x = v0; } if let Some(v0) = dy { y = v0; } } else { x += dx.unwrap_or(0.0); y += dy.unwrap_or(0.0); }
            node_put(d, "scrollLeft", n(x))?; node_put(d, "scrollTop", n(y))?; V::Undef
        }
        "select" => V::Undef,
        "showPopover" | "hidePopover" | "togglePopover" => { let on = match k { "showPopover" => true, "hidePopover" => false, _ => !with_page(p, |pg| pg.states.iter().any(|(x, st)| *x == nn && st == "popover-open")) }; with_page(p, |pg| pg.set_state(nn, "popover-open", on)); V::Undef }
        "animate" => obj(vec![("cancel", native(|_| Ok(V::Undef))), ("finish", native(|_| Ok(V::Undef))), ("onfinish", V::Null)]),
        "getAnimations" => arr(vec![]),
        // the document's
        "createElement" => { let t = to_str(&a(0))?; node_value(p, with_page(p, |pg| pg.create_element(&t, false))) }
        "createElementNS" => { let ns = to_str(&a(0)).unwrap_or_default(); let t = to_str(&a(1))?; let svg = ns.contains("svg"); node_value(p, with_page(p, |pg| pg.create_element(&t, svg))) }
        "createTextNode" => { let t = to_str(&a(0))?; node_value(p, with_page(p, |pg| pg.create_text(&t))) }
        "createComment" => { let t = to_str(&a(0))?; node_value(p, with_page(p, |pg| pg.create_comment(&t))) }
        "createDocumentFragment" => node_value(p, with_page(p, |pg| pg.create_fragment())),
        "elementFromPoint" => { let (x, y) = (to_num(&a(0))?, to_num(&a(1))?); let f = fonts(); opt_node(p, with_page(p, |pg| pg.element_from_point(x, y, &*f))) }
        "elementsFromPoint" => { let (x, y) = (to_num(&a(0))?, to_num(&a(1))?); let f = fonts(); arr(with_page(p, |pg| pg.elements_from_point(x, y, &*f)).into_iter().map(|e| node_value(p, e)).collect()) }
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
    LISTENERS.with(|l| for x in l.borrow_mut().iter_mut() { if x.page == from { if let Some((_, nw)) = map.iter().find(|(o, _)| *o == x.node) { x.page = to; x.node = *nw; } } });
    Ok(id)
}
fn node_host(v: &V) -> Option<&DomNode> { if let V::Host(h) = v { h.as_any().downcast_ref::<DomNode>() } else { None } }

fn blur_if_inside(p: usize, nn: usize) { let f = with_page(p, |pg| pg.holder("focus")); if let Some(f) = f { if with_page(p, |pg| pg.contains(nn, f)) { with_page(p, |pg| pg.set_state(f, "focus", false)); with_page(p, |pg| pg.set_state(f, "focus-visible", false)); } } }

fn scroll_into_view(p: usize, nn: usize) {
    let Some(b) = boxes_of(p, nn) else { return };
    let mut x = with_page(p, |pg| pg.nodes[nn].parent);
    while let Some(anc) = x {
        let scrolls = with_page(p, |pg| pg.computed_now(anc).map_or(false, |c| c.overflow_x != "visible" || c.overflow_y != "visible"));
        if scrolls { if let Some(ab) = boxes_of(p, anc) {
            with_page(p, |pg| { let s0 = &mut pg.nodes[anc].scroll; let (top, bottom) = (ab.border[1] + ab.borders[0], ab.border[1] + ab.border[3] - ab.borders[2]); let (left, right) = (ab.border[0] + ab.borders[3], ab.border[0] + ab.border[2] - ab.borders[1]);
                if b.border[1] < top { s0.1 -= top - b.border[1]; } else if b.border[1] + b.border[3] > bottom { s0.1 += b.border[1] + b.border[3] - bottom; }
                if b.border[0] < left { s0.0 -= left - b.border[0]; } else if b.border[0] + b.border[2] > right { s0.0 += b.border[0] + b.border[2] - right; }
                s0.0 = s0.0.max(0.0); s0.1 = s0.1.max(0.0); pg.changed(); });
            return;
        } }
        x = with_page(p, |pg| pg.nodes[anc].parent);
    }
}

fn style_member(st: &StyleDecl, k: &str) -> R {
    Ok(match k {
        "cssText" => s(&with_page(st.page, |p| p.style_text(st.node))),
        "length" => n(with_page(st.page, |p| p.nodes[st.node].style.len()) as f64),
        "setProperty" | "removeProperty" | "getPropertyValue" | "getPropertyPriority" | "item" => { let (pp, nn, kk) = (st.page, st.node, k.to_string()); native(move |a| method(&V::Host(Rc::new(StyleDecl { page: pp, node: nn })), &kk, a).unwrap()) }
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
    let val = with_page(c.page, |p| { let comp = p.computed(c.node, &*f); let b = p.boxes_now(c.node);
        comp.map(|cs| match prop {
            // used values: a box's width and height as laid out
            "width" => b.map(|b| format!("{}px", style::num_text(b.border[2] - b.borders[1] - b.borders[3] - b.padding[1] - b.padding[3]))).unwrap_or_else(|| "auto".into()),
            "height" => b.map(|b| format!("{}px", style::num_text(b.border[3] - b.borders[0] - b.borders[2] - b.padding[0] - b.padding[2]))).unwrap_or_else(|| "auto".into()),
            _ => style::computed_text(&cs, prop).or_else(|| page::other(&cs, prop)).unwrap_or_default(),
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
    let dup = LISTENERS.with(|l| l.borrow().iter().any(|x| !x.removed.get() && x.page == p && x.node == nn && x.kind == kind && x.capture == capture && strict_eq(&x.f, &f)));
    if !dup { LISTENERS.with(|l| l.borrow_mut().push(Listener { page: p, node: nn, kind, f, capture, once, passive, removed: Rc::new(Cell::new(false)) })); }
    // an AbortSignal option removes it when aborted: not kept (no library this layer serves passes one)
    Ok(V::Undef)
}
fn remove_listener(p: usize, nn: usize, a: &[V]) -> R {
    let kind = to_str(&arg(a, 0))?;
    let f = arg(a, 1);
    let (capture, _, _) = listener_opts(&arg(a, 2));
    LISTENERS.with(|l| l.borrow_mut().retain(|x| { let hit = x.page == p && x.node == nn && x.kind == kind && x.capture == capture && strict_eq(&x.f, &f); if hit { x.removed.set(true); } !hit }));
    Ok(V::Undef)
}
fn target_value(p: usize, nn: usize) -> V { if nn == WINDOW { window_value(p) } else { node_value(p, nn) } }

/// dispatch an event at a node (WINDOW for the window): the DOM's capture, target and bubble phases. Whether the
/// default may go on (false when a listener called preventDefault)
pub fn dispatch(p: usize, nn: usize, ev: &V) -> Result<bool, V> {
    let Some(e) = event_of(ev) else { return Err(type_error("Failed to execute 'dispatchEvent': parameter 1 is not of type 'Event'.")) };
    let kind = to_str(&field(e, "type"))?;
    let bubbles = truthy(&field(e, "bubbles"));
    // the path: the target, its ancestors, then the window (when the target is in the document)
    let mut path = vec![nn];
    if nn != WINDOW {
        let mut x = with_page(p, |pg| pg.nodes[nn].parent);
        while let Some(k) = x { path.push(k); x = with_page(p, |pg| pg.nodes[k].parent); }
        if *path.last().unwrap() == 0 { path.push(WINDOW); }
    }
    set_field(e, "target", target_value(p, nn));
    set_field(e, "srcElement", target_value(p, nn));
    set_field(e, "__path", arr(path.iter().map(|x| target_value(p, *x)).collect()));
    e.stop.set(false); e.stop_now.set(false);
    let run_at = |at: usize, phase: u8| -> Result<bool, V> {
        // capture listeners run in the capture phase, others in the bubble phase; both at the target (capture first)
        let ls: Vec<(V, bool, bool, Rc<Cell<bool>>, bool)> = LISTENERS.with(|l| l.borrow().iter().filter(|x| x.page == p && x.node == at && x.kind == kind && !x.removed.get() && match phase { 1 => x.capture, 3 => !x.capture, _ => true }).map(|x| (x.f.clone(), x.passive, x.once, x.removed.clone(), x.capture)).collect());
        let mut ls = ls;
        if phase == 2 { ls.sort_by_key(|x| !x.4); }
        set_field(e, "currentTarget", target_value(p, at));
        set_field(e, "eventPhase", n(phase as f64));
        for (f, passive, once, removed, capture) in ls {
            if removed.get() { continue; }
            if once { removed.set(true); LISTENERS.with(|l| l.borrow_mut().retain(|x| !Rc::ptr_eq(&x.removed, &removed))); }
            e.passive.set(passive);
            let this = target_value(p, at);
            let _ = capture;
            let r = if matches!(f, V::Func(_)) { call_this(&f, &this, &[ev.clone()]) } else { let h = property(&f, &s("handleEvent"))?; call_this(&h, &f, &[ev.clone()]) };
            e.passive.set(false);
            if let Err(err) = r { report_error(&err); }
            if e.stop_now.get() { return Ok(false); }
        }
        Ok(!e.stop.get())
    };
    let mut go = true;
    for at in path.iter().skip(1).rev() { if !go { break; } go = run_at(*at, 1)?; }
    if go { go = run_at(nn, 2)?; }
    if bubbles { for at in path.iter().skip(1) { if !go { break; } go = run_at(*at, 3)?; } }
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
    let mut init = vec![("isTrusted", V::Bool(true))];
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
fn new_data_transfer(for_drag: bool) -> V { V::Host(Rc::new(DataTransferV { data: RefCell::new(vec![]), effect_allowed: RefCell::new(if for_drag { "uninitialized" } else { "none" }.into()), drop_effect: RefCell::new("none".into()), for_drag })) }

/// move focus to a node (None: to the body): blur/focusout on the old one, focus/focusin on the new
pub fn focus(p: usize, to: Option<usize>) -> Result<(), V> {
    let old = with_page(p, |pg| pg.holder("focus"));
    if old == to { return Ok(()); }
    if let Some(o) = old { with_page(p, |pg| { pg.set_state(o, "focus", false); pg.set_state(o, "focus-visible", false); }); let rt = to.map(|t| node_value(p, t)).unwrap_or(V::Null); dispatch(p, o, &make_event("FocusEvent", "blur", &obj(vec![("relatedTarget", rt.clone())])))?; dispatch(p, o, &make_event("FocusEvent", "focusout", &obj(vec![("bubbles", V::Bool(true)), ("relatedTarget", rt)])))?; }
    if let Some(t) = to { with_page(p, |pg| pg.set_state(t, "focus", true)); let rt = old.map(|o| node_value(p, o)).unwrap_or(V::Null); dispatch(p, t, &make_event("FocusEvent", "focus", &obj(vec![("relatedTarget", rt.clone())])))?; dispatch(p, t, &make_event("FocusEvent", "focusin", &obj(vec![("bubbles", V::Bool(true)), ("relatedTarget", rt)])))?; }
    Ok(())
}
/// focus shown as from the keyboard (:focus-visible)
pub fn set_focus_visible(p: usize, on: bool) { with_page(p, |pg| if let Some(f) = pg.holder("focus") { pg.set_state(f, "focus-visible", on); }); }

/// after a layout: each ResizeObserver whose targets changed content size (or were just observed) gets its entries,
/// as a browser delivers them between layout and paint. Whether any were delivered (the shell lays out again then)
pub fn deliver_observations() -> Result<bool, V> {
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
    let touched: Vec<usize> = with_page(p, |pg| { let mut t = std::mem::take(&mut pg.touched); t.sort(); t.dedup(); t.into_iter().filter(|k| pg.is_connected(*k) && pg.computed_now(*k).map_or(false, |c| page::other(c, "transition").or_else(|| page::other(c, "transition-duration")).map_or(false, |t| t.chars().any(|ch| ch.is_ascii_digit() && ch != '0')))).collect() });
    for nn in touched { dispatch(p, nn, &make_event("TransitionEvent", "transitionend", &obj(vec![("bubbles", V::Bool(true)), ("propertyName", s("all"))])))?; }
    Ok(())
}

/// reset every page, listener and observer (a test's fresh start)
pub fn reset() {
    #[cfg(feature = "ui-egui")]
    crate::adapters::page_egui::forget_portals(None);
    PAGES.with(|p| *p.borrow_mut() = vec![Page::new(1024.0, 768.0)]);
    HANDLES.with(|h| h.borrow_mut().clear()); WINDOWS.with(|w| w.borrow_mut().clear());
    LISTENERS.with(|l| l.borrow_mut().clear()); OBSERVERS.with(|o| o.borrow_mut().clear()); CAPTURE.with(|c| c.borrow_mut().clear());
    POPOUTS.with(|p| p.borrow_mut().clear()); LATER.with(|l| l.borrow_mut().clear()); FRAMES.with(|q| q.borrow_mut().0.clear()); URLS.with(|u| u.borrow_mut().clear()); DPR.with(|d| d.borrow_mut().clear());
}
