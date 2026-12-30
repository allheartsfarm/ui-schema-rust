// egui in a web page that behaves like a web form (crate features "ui-egui" and "web-page", on by default; wasm32 only).
//
// eframe's web runner draws egui on one canvas and types through one hidden <input>. Most of what a person expects
// from a form in a browser needs real page elements, so this plugin mirrors egui's AccessKit tree into the page,
// in tree order, beside the canvas:
// - every text field gets its own real <input> or <textarea>, invisible and placed over the field. A tap lands on a
//   real input, so the on-screen keyboard opens inside the tap, the long-press Copy/Paste menu works, the keyboard's
//   previous/next arrows and Tab move between fields, and autocorrect, dictation, paste, cut and undo edit the
//   input's own value. Each change goes to egui as the field's whole new value (AccessKit SetValue), never as
//   characters added after the old text; the input's selection becomes the field's selection.
// - every other part a screen reader would read (labels, buttons, checkboxes, sliders, links, headings) gets an
//   element with its role and name, so VoiceOver and TalkBack read the form; their activation reaches egui as AccessKit
//   Click, Focus, Increment and Decrement actions.
// - touches, mouse presses and the wheel that land on a mirrored field go to egui too (drags still scroll the form),
//   and a two-finger pinch is the browser's own zoom, as on any web page (egui sees none of it); an app that handles
//   pinch itself (a map, a drawing) asks for egui's zoom instead with `pinch_in_egui(true)`.
// It is the same for every library the pipeline writes for egui: nothing here knows about any one library. `install`
// is called from the egui drawing (adapters/egui.rs draw) on every frame, and installs once per context.

#[cfg(not(all(target_arch = "wasm32", feature = "web-page")))]
pub fn install(_ctx: &::egui::Context) {}

static PINCH_IN_EGUI: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Two fingers zoom egui (its zoom factor) instead of the page. Off by default: the browser zooms the page, as it does
/// any web page. Call before the first frame.
#[allow(dead_code)]
pub fn pinch_in_egui(on: bool) { PINCH_IN_EGUI.store(on, std::sync::atomic::Ordering::Relaxed); }
fn pinch_in_egui_now() -> bool { PINCH_IN_EGUI.load(std::sync::atomic::Ordering::Relaxed) }

#[cfg(all(target_arch = "wasm32", feature = "web-page"))]
#[allow(unused_imports)]
pub use web::{install, install_on};

#[cfg(all(target_arch = "wasm32", feature = "web-page"))]
mod web {
    use ::egui::accesskit::{self, Action, ActionData, ActionRequest, NodeId, Role, TreeId};
    use ::egui::{Context, Event, FullOutput, Pos2, RawInput, Vec2};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::{Document, Element, HtmlCanvasElement, HtmlElement, HtmlInputElement, HtmlTextAreaElement};

    const MARK: &str = "data-ao-node";
    const CLASS: &str = "ao-web-page";
    // the page's CSS pixels at or above which iOS doesn't zoom the page when an input takes focus
    const NO_ZOOM_FONT: f32 = 16.0;
    // how far a touch may move and still be a tap (CSS pixels), and how long a press may last before it is a long press
    const TAP_SLOP: f64 = 10.0;
    const LONG_PRESS_MS: f64 = 450.0;
    const MIN_ZOOM: f32 = 0.5;
    const MAX_ZOOM: f32 = 3.0;

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Kind { Line, Lines, Other }

    struct Item {
        el: HtmlElement,
        kind: Kind,
        // what was last written to the element, so an unchanged frame touches nothing in the page
        shown: String,
        // where a tap on the canvas still means this field (its drawn box, in CSS px from the canvas's corner), if showing
        hit: Option<::egui::Rect>,
        // a field's text as the page lays it out: (text, font px) -> its width in CSS px, so its letters can be spaced
        // to sit on egui's and the browser's selection and handles land on the drawn letters
        measured: Option<(String, u32, f64)>,
    }

    #[derive(Default)]
    struct Touching {
        start: Option<(f64, f64, f64)>, moved: bool, node: Option<u64>, selecting: bool,
        // a one-finger drag scrolls what is under it, as on a web page: the last point and time, and the speed (points per ms)
        dragging: bool, last: Option<(Pos2, f64)>, speed: Vec2,
        // where the scroll began: the wheel turns there for the whole drag and its fling, so what began scrolling keeps
        // scrolling wherever the finger goes (a page latches a scroll to its scroller until the finger lifts)
        anchor: Option<Pos2>,
        // which scroller the drag latched to, decided once at its start as a page does: the form (Some(false)), or,
        // when the form doesn't move under the first scroll (at its end that way), what holds the page (Some(true));
        // the scroll owed to the page until that is decided
        latch: Option<bool>,
        owed: Vec2,
    }

    /// This layer's version, on its root element as `data-build`; raised with every change a person could notice.
    pub const BUILD: &str = "15";

    struct Mirror {
        ctx: Context,
        canvas: HtmlCanvasElement,
        root: HtmlElement,
        items: HashMap<u64, Item>,
        order: Vec<u64>,
        // AccessKit's tree as last sent (egui sends every node each frame; kept so a frame without an update changes nothing)
        nodes: HashMap<NodeId, accesskit::Node>,
        tree_root: Option<NodeId>,
        queue: Vec<Event>,
        // the mirrored text field that has the page's focus, and whether an input method is composing in it
        active: Option<u64>,
        composing: bool,
        // the field the page's focus left for nothing (the keyboard's Done, a tap outside): egui lets it go next frame,
        // unless another mirrored field took the focus meanwhile (iOS sends no relatedTarget when moving between fields)
        left: Option<u64>,
        // after a tap or click egui placed the caret from its own text layout: copy egui's selection to the input once
        pull_selection: Option<u64>,
        touching: Touching,
        // fingers down (egui touch id -> position in points), and the last distance between the first two
        fingers: Vec<(u64, Pos2)>,
        pinch: Option<f32>,
        pinching: bool,
        // the page's own pinch is going on (two fingers went down): egui sees no touches until all are up
        page_pinch: bool,
        // the mirrored element a finger or button last pressed, and when: its click is that press's, not a new one
        pressed: Option<(u64, f64)>,
        // the last tap that lifted on a text field's own input, and when: the browser focuses it and places the caret
        tapped: Option<(u64, f64)>,
        // the event log: on, its element, the focus last logged
        log_on: bool,
        log_el: Option<HtmlElement>,
        log_last: String,
        // a finger's scroll still moving after the lift, as a page's does: (points per ms, last frame's time, where)
        fling: Option<(Vec2, f64, Pos2)>,
        // the fling is the page's (its drag latched to the page), not the form's
        fling_page: bool,
        // this frame's input held a drag's wheel turn (whether egui consumed it decides the drag's latch)
        wheeled: bool,
        // the field and keyboard height the focused field was last lifted above the keyboard for
        lifted: Option<(u64, i64)>,
        // the form's edges in the page: an input just before the first field the app drew and one just after the last.
        // An app may draw only the rows on screen (a long list); a web form has every field in the page, so the
        // keyboard's next and previous arrows (and Tab) always reach the following field. Reaching an edge scrolls the
        // form until the following field is drawn and hands it the focus
        edges: Option<(HtmlInputElement, HtmlInputElement)>,
        // stepping past an edge: (direction, the field it started from, frames tried, since when the form hasn't moved, its top)
        stepping: Option<(i32, u64, u32, u64, f64)>,
        // the last field that had the page's focus, and the edge (direction) found to be the form's real end there
        last_active: Option<u64>,
        edge_end: Option<(i32, u64)>,
        // each node's parent in the last tree
        parents: HashMap<u64, NodeId>,
        // the focused field whose row the app no longer draws (scrolled far out of a list that draws only the rows on
        // screen): its input stays, with the focus and the keyboard, as a web page's field does wherever it is scrolled.
        // (field, where it was last drawn, in page pixels)
        held: Option<(u64, ::egui::Rect)>,
        // typing into a held field: the form scrolls back until the app draws it again, as a page scrolls the caret into
        // view on typing; (field, its value typed meanwhile, since when the form hasn't moved, the watched top, frames)
        returning: Option<(u64, String, u64, f64, u32)>,
        // a value typed while held that egui has not taken yet (its text is not written over it until it has)
        pending: Option<(u64, String)>,
        held_last: Option<(u64, ::egui::Rect)>,
        _listeners: Vec<Closure<dyn FnMut(web_sys::Event)>>,
    }

    thread_local! { static MIRROR: RefCell<Option<Mirror>> = const { RefCell::new(None) }; }

    struct Plugin;

    impl ::egui::Plugin for Plugin {
        fn debug_name(&self) -> &'static str { "ao web page" }
        fn setup(&mut self, ctx: &Context) { ctx.enable_accesskit(); }
        fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) { with(|m| m.before_pass(ctx, input)); }
        fn output_hook(&mut self, ctx: &Context, output: &mut FullOutput) { with(|m| m.after_pass(ctx, output)); }
    }

    fn with(f: impl FnOnce(&mut Mirror)) {
        MIRROR.with(|m| { if let Ok(mut m) = m.try_borrow_mut() { if let Some(m) = m.as_mut() { f(m) } } });
    }

    /// Mirror this context's frames into the page beside its canvas. The canvas is the one eframe's web runner draws
    /// on: found from the hidden input eframe parks after it (focused while the app starts), else the page's first canvas.
    pub fn install(ctx: &Context) {
        if MIRROR.with(|m| m.borrow().is_some()) { return; }
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return };
        let from_agent = doc.active_element().and_then(|e| e.previous_element_sibling()).and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok());
        let canvas = from_agent.or_else(|| doc.query_selector("canvas").ok().flatten().and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok()));
        if let Some(canvas) = canvas { install_on(ctx, &canvas); }
    }

    /// The same, for a canvas the app names.
    pub fn install_on(ctx: &Context, canvas: &HtmlCanvasElement) {
        if MIRROR.with(|m| m.borrow().is_some()) { return; }
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return };
        let Ok(root) = make_root(&doc, canvas) else { return };
        let mut mirror = Mirror {
            ctx: ctx.clone(), canvas: canvas.clone(), root: root.clone(), items: HashMap::new(), order: Vec::new(),
            nodes: HashMap::new(), tree_root: None, queue: Vec::new(), active: None, composing: false, left: None, pull_selection: None,
            touching: Touching::default(), fingers: Vec::new(), pinch: None, pinching: false, page_pinch: false, pressed: None, tapped: None, log_on: false, log_el: None, log_last: String::new(), fling: None, fling_page: false, wheeled: false, lifted: None, edges: None, stepping: None, last_active: None, edge_end: None, parents: HashMap::new(), held: None, returning: None, pending: None, held_last: None, _listeners: Vec::new(),
        };
        mirror._listeners = listen(&doc, &root);
        if let Ok(edges) = make_edges(&doc, &root) {
            for (el, dir) in [(&edges.0, -1i32), (&edges.1, 1i32)] {
                let c = Closure::wrap(Box::new(move |e: web_sys::Event| with(|m| {
                    let stops = m.stops();
                    // where the focus came from: the element that just lost it (a frame may not have run since it got it)
                    let came = e.dyn_ref::<web_sys::FocusEvent>().and_then(|f| f.related_target()).and_then(|t| t.dyn_into::<Element>().ok()).filter(|el| m.is_ours(el)).and_then(|el| el.get_attribute(MARK)).and_then(|v| v.parse::<u64>().ok());
                    let from = came.or(m.last_active).filter(|f| stops.contains(f)).or_else(|| if dir < 0 { stops.first().copied() } else { stops.last().copied() });
                    if let Some(from) = from { m.stepping = Some((dir, from, 0, 0, f64::NAN)); m.ctx.request_repaint(); }
                })) as Box<dyn FnMut(web_sys::Event)>);
                let _ = el.add_event_listener_with_callback("focus", c.as_ref().unchecked_ref());
                mirror._listeners.push(c);
            }
            mirror.edges = Some(edges);
        }
        mirror.log_on = web_sys::window().and_then(|w| w.location().search().ok()).is_some_and(|q| q.contains("ao-log"));
        MIRROR.with(|m| *m.borrow_mut() = Some(mirror));
        ctx.add_plugin(Plugin);
        ctx.request_repaint();
    }

    fn make_root(doc: &Document, canvas: &HtmlCanvasElement) -> Result<HtmlElement, JsValue> {
        // a field's selection is the page's (its handles and menu act on it; egui draws only the caret, so there is one
        // selection, on the letters); the tap highlight is never drawn. manipulation: the browser may pinch-zoom
        // the page (and pan, which egui's drags cancel), never double-tap zoom; with egui's own pinch, nothing at all
        let touch = if super::pinch_in_egui_now() { "none" } else { "manipulation" };
        canvas.style().set_property("touch-action", touch)?;
        if doc.get_element_by_id("ao-web-page-style").is_none() {
            let style = doc.create_element("style")?;
            style.set_id("ao-web-page-style");
            style.set_text_content(Some(&format!(
                ".{CLASS}{{position:absolute;overflow:hidden;pointer-events:none;margin:0;padding:0;border:0;z-index:1}}\
                 .{CLASS}>*{{position:absolute;margin:0;padding:0;border:0;outline:none;background:transparent;color:transparent;\
                 box-sizing:border-box;-webkit-tap-highlight-color:transparent;touch-action:{touch};overflow:hidden;white-space:pre;\
                 caret-color:transparent;-webkit-text-fill-color:transparent;appearance:none;-webkit-appearance:none;resize:none;\
                 font-family:system-ui,sans-serif;line-height:1.2;opacity:0}}\
                 .{CLASS}>input,.{CLASS}>textarea{{opacity:1}}\
                 .{CLASS}>*::selection{{background:transparent;color:transparent}}\
                 .{CLASS}>input::selection,.{CLASS}>textarea::selection{{background:rgba(0,110,255,.28);color:transparent}}\
                 .{CLASS}>span{{z-index:1;opacity:1;user-select:text;-webkit-user-select:text;-webkit-touch-callout:default;transform-origin:0 0}}\
                 .{CLASS}>span::selection{{background:rgba(0,110,255,.28);color:transparent}}"
            )));
            if let Some(head) = doc.head() { head.append_child(&style)?; }
        }
        let root: HtmlElement = doc.create_element("div")?.dyn_into()?;
        root.set_class_name(CLASS);
        // which version of this layer a page runs (a page can show it, so a cached older build is easy to tell)
        root.set_attribute("data-build", BUILD)?;
        // the canvas is a picture of what the mirror says: screen readers read the mirror
        canvas.set_attribute("aria-hidden", "true")?;
        let parent = canvas.parent_node().ok_or("the canvas has no parent")?;
        // eframe's own hidden text input sits right after the canvas: keep screen readers and Tab off it
        let mut after = canvas.next_sibling();
        if let Some(agent) = after.clone().and_then(|n| n.dyn_into::<HtmlInputElement>().ok()) {
            agent.set_attribute("aria-hidden", "true")?;
            agent.set_tab_index(-1);
            after = agent.next_sibling();
        }
        parent.insert_before(&root, after.as_ref())?;
        Ok(root)
    }

    fn make_edges(doc: &Document, root: &HtmlElement) -> Result<(HtmlInputElement, HtmlInputElement), JsValue> {
        let parent = root.parent_node().ok_or("the root has no parent")?;
        let make = || -> Result<HtmlInputElement, JsValue> {
            let el: HtmlInputElement = doc.create_element("input")?.dyn_into()?;
            el.set_class_name("ao-web-page-edge");
            // nothing to see or read: a place the keyboard's arrows can go (16px: iOS doesn't zoom to it). It takes
            // hits, on top of the form, one pixel at a corner of the drawing (place_edges): iOS's previous and next
            // buttons skip a field whose middle a tap wouldn't reach (WebKit's isObscuredElement)
            el.set_attribute("aria-hidden", "true")?;
            el.set_attribute("autocomplete", "off")?;
            el.set_attribute("style", "position:absolute;left:0;top:0;width:1px;height:1px;margin:0;padding:0;border:0;opacity:0;font-size:16px;pointer-events:auto;z-index:2;caret-color:transparent")?;
            el.set_disabled(true);
            Ok(el)
        };
        let (before, after) = (make()?, make()?);
        parent.insert_before(&before, Some(root))?;
        parent.insert_before(&after, root.next_sibling().as_ref())?;
        Ok((before, after))
    }

    // ---- page events -> egui --------------------------------------------------------------------------------------

    fn node_of(target: Option<web_sys::EventTarget>) -> Option<(u64, HtmlElement)> {
        let el: HtmlElement = target?.dyn_into().ok()?;
        let id = el.get_attribute(MARK)?.parse().ok()?;
        Some((id, el))
    }

    fn action(node: u64, action: Action, data: Option<ActionData>) -> Event {
        Event::AccessKitActionRequest(ActionRequest { action, target_tree: TreeId::ROOT, target_node: NodeId(node), data })
    }

    fn key(key: ::egui::Key, pressed: bool) -> Event {
        Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: ::egui::Modifiers::NONE }
    }

    fn text_value(el: &HtmlElement) -> Option<String> {
        el.dyn_ref::<HtmlInputElement>().map(|i| i.value()).or_else(|| el.dyn_ref::<HtmlTextAreaElement>().map(|t| t.value()))
    }
    fn set_text_value(el: &HtmlElement, v: &str) {
        if let Some(i) = el.dyn_ref::<HtmlInputElement>() { i.set_value(v) } else if let Some(t) = el.dyn_ref::<HtmlTextAreaElement>() { t.set_value(v) }
    }
    // the selection as UTF-16 offsets and whether it runs backwards
    fn selection(el: &HtmlElement) -> Option<(u32, u32, bool)> {
        if let Some(i) = el.dyn_ref::<HtmlInputElement>() {
            let (a, b) = (i.selection_start().ok()??, i.selection_end().ok()??);
            Some((a, b, i.selection_direction().ok().flatten().as_deref() == Some("backward")))
        } else {
            let t = el.dyn_ref::<HtmlTextAreaElement>()?;
            let (a, b) = (t.selection_start().ok()??, t.selection_end().ok()??);
            Some((a, b, t.selection_direction().ok().flatten().as_deref() == Some("backward")))
        }
    }
    // a field's caret for the log: start..end of length
    fn caret_of(el: &HtmlElement) -> String {
        let n = text_value(el).map(|v| v.encode_utf16().count()).unwrap_or(0);
        match selection(el) { Some((a, b, _)) if a == b => format!("{a} of {n}"), Some((a, b, _)) => format!("{a}..{b} of {n}"), None => "none".into() }
    }
    fn set_selection(el: &HtmlElement, a: u32, b: u32, backward: bool) {
        let dir = if backward { "backward" } else { "forward" };
        if let Some(i) = el.dyn_ref::<HtmlInputElement>() { let _ = i.set_selection_range_with_direction(a, b, dir); }
        else if let Some(t) = el.dyn_ref::<HtmlTextAreaElement>() { let _ = t.set_selection_range_with_direction(a, b, dir); }
    }
    // UTF-16 offset <-> char index in the same text (the page counts UTF-16 units, egui counts chars)
    fn utf16_to_char(text: &str, at: u32) -> usize {
        let (mut units, mut chars) = (0u32, 0usize);
        for c in text.chars() { if units >= at { break; } units += c.len_utf16() as u32; chars += 1; }
        chars
    }
    fn char_to_utf16(text: &str, at: usize) -> u32 { text.chars().take(at).map(|c| c.len_utf16() as u32).sum() }

    impl Mirror {
        // a position on the page (client CSS pixels) in egui points
        fn point(&self, x: f64, y: f64) -> Pos2 {
            let r = self.canvas.get_bounding_client_rect();
            let z = self.ctx.zoom_factor();
            Pos2::new(((x - r.left()) as f32) / z, ((y - r.top()) as f32) / z)
        }
        fn push(&mut self, e: Event) { self.queue.push(e); self.ctx.request_repaint(); }
    }

    fn listen(doc: &Document, root: &HtmlElement) -> Vec<Closure<dyn FnMut(web_sys::Event)>> {
        let mut out = Vec::new();
        let mut extra: Vec<Closure<dyn FnMut(web_sys::Event)>> = Vec::new();
        let mut on = |target: &web_sys::EventTarget, name: &str, passive: bool, f: Box<dyn FnMut(web_sys::Event)>| {
            let c = Closure::wrap(f);
            let opts = web_sys::AddEventListenerOptions::new();
            opts.set_passive(passive);
            let _ = target.add_event_listener_with_callback_and_add_event_listener_options(name, c.as_ref().unchecked_ref(), &opts);
            out.push(c);
        };
        let root_t: &web_sys::EventTarget = root.as_ref();
        on(root_t, "focusin", true, Box::new(|e| with(|m| {
            let Some((id, el)) = node_of(e.target()) else { return };
            let kind = m.items.get(&id).map(|i| i.kind);
            if matches!(kind, Some(Kind::Line | Kind::Lines)) { m.active = Some(id); m.composing = false; let _ = el; }
            m.push(action(id, Action::Focus, None));
            // a field scrolled away (the keyboard's next arrow, Tab) is brought into view; a field on screen stays where it
            // is, as on a web page (egui's own scroll-into-view centres it)
            let away = el.dyn_ref::<HtmlElement>().is_some_and(|h| h.style().get_property_value("pointer-events").ok().as_deref() == Some("none"));
            if away { m.push(action(id, Action::ScrollIntoView, None)); }
        })));
        on(root_t, "focusout", true, Box::new(|e| with(|m| {
            let Some((id, _)) = node_of(e.target()) else { return };
            if m.active == Some(id) { m.active = None; m.composing = false; }
            // focus left the page's form for nothing (the keyboard's Done, a tap outside): egui lets the field go too
            let to = e.dyn_ref::<web_sys::FocusEvent>().and_then(|f| f.related_target());
            if to.is_none() { m.left = Some(id); }
        })));
        // every edit, whatever made it (typing, autocorrect's replacement, dictation's draft, paste, cut, undo): the whole
        // value, so a replacement replaces and a composing draft shows while it changes
        on(root_t, "input", true, Box::new(|e| with(|m| {
            let Some((id, el)) = node_of(e.target()) else { return };
            let Some(v) = text_value(&el) else { return };
            // a held field (its row isn't drawn): the value waits, and the form scrolls back to it
            if m.held.is_some_and(|(h, _)| h == id) {
                if m.log_on { m.log("typing into a field scrolled out of the drawn rows: scrolling back to it"); }
                m.pending = Some((id, v.clone()));
                m.returning = Some((id, v, 0, f64::NAN, 0));
                m.ctx.request_repaint();
                return;
            }
            // (a value still waiting from while it was held is this one now)
            if m.pending.as_ref().is_some_and(|(p, _)| *p == id) { m.pending = Some((id, v.clone())); }
            m.push(action(id, Action::SetValue, Some(ActionData::Value(v.into()))));
        })));
        on(root_t, "compositionstart", true, Box::new(|_| with(|m| m.composing = true)));
        on(root_t, "compositionend", true, Box::new(|e| with(|m| {
            m.composing = false;
            if let Some((id, el)) = node_of(e.target()) { if let Some(v) = text_value(&el) { m.push(action(id, Action::SetValue, Some(ActionData::Value(v.into())))); } }
        })));
        on(root_t, "keydown", false, Box::new(|e| with(|m| {
            let Some(k) = e.dyn_ref::<web_sys::KeyboardEvent>() else { return };
            let Some((id, el)) = node_of(e.target()) else { return };
            if k.is_composing() { return; }
            let kind = m.items.get(&id).map(|i| i.kind).unwrap_or(Kind::Other);
            match (kind, k.key().as_str()) {
                // Enter and Escape reach egui as in any egui app; the page's field keeps its focus, as a web form's does
                (Kind::Line, "Enter") => { m.push(key(::egui::Key::Enter, true)); m.push(key(::egui::Key::Enter, false)); }
                (Kind::Line | Kind::Lines, "Escape") => { m.push(key(::egui::Key::Escape, true)); m.push(key(::egui::Key::Escape, false)); }
                (Kind::Other, "ArrowUp" | "ArrowRight") if el.get_attribute("role").as_deref() == Some("slider") => { e.prevent_default(); m.push(action(id, Action::Increment, None)); }
                (Kind::Other, "ArrowDown" | "ArrowLeft") if el.get_attribute("role").as_deref() == Some("slider") => { e.prevent_default(); m.push(action(id, Action::Decrement, None)); }
                _ => {}
            }
        })));
        // a screen reader's activation, Enter or Space on a mirrored button, checkbox, link or menu item
        on(root_t, "click", false, Box::new(|e| with(|m| {
            let Some((id, _)) = node_of(e.target()) else { return };
            if m.items.get(&id).map(|i| i.kind) != Some(Kind::Other) { return; }
            e.prevent_default();
            // a tap or a click already reached egui as a press and release (on_touch, on_pointer): the click the browser
            // sends after it is the same tap, never a second one (a menu would open and close at once). Only a click
            // with no press of its own (a screen reader's activation, Enter or Space) is egui's click
            let pressed = m.pressed.take().is_some_and(|(n, t)| n == id && js_sys::Date::now() - t < 1500.0);
            if !pressed { m.push(action(id, Action::Click, None)); }
        })));
        // touches on a mirrored field go to egui as eframe sends the canvas's (so a drag over a field scrolls the form and a
        // tap places egui's caret), and stop here: eframe's document listeners would otherwise cancel the tap's focus.
        // The tap itself is left to the page, so the input takes focus inside it and the keyboard opens.
        for name in ["touchstart", "touchmove", "touchend", "touchcancel"] {
            let phase = match name { "touchstart" => ::egui::TouchPhase::Start, "touchmove" => ::egui::TouchPhase::Move, "touchend" => ::egui::TouchPhase::End, _ => ::egui::TouchPhase::Cancel };
            on(root_t, name, false, Box::new(move |e| with(|m| on_touch(m, &e, phase))));
            // the canvas's own touches too, before eframe's listeners (which cancel every touch, and so the page's pinch):
            // taken on the way down at the canvas's parent
            if !super::pinch_in_egui_now() {
                if let Some(parent) = root.parent_node() {
                    let c = Closure::wrap(Box::new(move |e: web_sys::Event| with(|m| { if is_canvas(m, &e) { on_touch(m, &e, phase); } })) as Box<dyn FnMut(web_sys::Event)>);
                    let opts = web_sys::AddEventListenerOptions::new();
                    opts.set_passive(false);
                    opts.set_capture(true);
                    let _ = parent.add_event_listener_with_callback_and_add_event_listener_options(name, c.as_ref().unchecked_ref(), &opts);
                    extra.push(c);
                }
            }
        }
        for name in ["pointerdown", "pointerup", "pointermove", "mousemove", "mouseup", "mousedown"] {
            on(root_t, name, true, Box::new(move |e| with(|m| on_pointer(m, &e, name))));
        }
        on(root_t, "wheel", false, Box::new(|e| with(|m| {
            let Some(w) = e.dyn_ref::<web_sys::WheelEvent>() else { return };
            e.prevent_default();
            e.stop_propagation();
            let unit = match w.delta_mode() { 1 => ::egui::MouseWheelUnit::Line, 2 => ::egui::MouseWheelUnit::Page, _ => ::egui::MouseWheelUnit::Point };
            let z = m.ctx.zoom_factor();
            let scale = if unit == ::egui::MouseWheelUnit::Point { 1.0 / z } else { 1.0 };
            m.push(Event::MouseWheel {
                unit, delta: -Vec2::new(w.delta_x() as f32, w.delta_y() as f32) * scale, phase: ::egui::TouchPhase::Move,
                source: ::egui::MouseWheelSource::Unknown,
                modifiers: ::egui::Modifiers { alt: w.alt_key(), ctrl: w.ctrl_key(), shift: w.shift_key(), mac_cmd: w.meta_key(), command: w.ctrl_key() || w.meta_key() },
            });
        })));
        // the root never scrolls (a focused input would scroll it to show itself, moving every field off its place)
        on(root_t, "scroll", true, Box::new(|e| { if let Some(el) = e.target().and_then(|t| t.dyn_into::<HtmlElement>().ok()) { el.set_scroll_top(0); el.set_scroll_left(0); } }));
        // the caret moved inside the focused field (arrows, a long press, the selection handles): egui's follows
        let doc_t: &web_sys::EventTarget = doc.as_ref();
        on(doc_t, "selectionchange", true, Box::new(|_| with(|m| {
            if m.active.is_some() { m.ctx.request_repaint(); }
            if m.log_on {
                let a = web_sys::window().and_then(|w| w.document()).and_then(|d| d.active_element()).filter(|a| m.is_ours(a)).and_then(|a| a.dyn_into::<HtmlElement>().ok());
                if let Some(a) = a.filter(|a| text_value(a).is_some()) { let line = format!("page caret moved: {}", caret_of(&a)); m.log(&line); }
            }
        })));
        // the event log (off until the page asks: ?ao-log in its address, or an `ao-web-page-log` event on the document):
        // focus, blur, touches, keys and resizes as the browser sends them, and the focus egui ends each frame with
        on(doc_t, "ao-web-page-log", true, Box::new(|_| with(|m| { m.log_on = !m.log_on; m.log(if m.log_on { "log on" } else { "log off" }); })));
        for name in ["focusin", "focusout", "touchstart", "touchend", "touchcancel", "keydown", "compositionstart", "compositionend"] {
            let c = Closure::wrap(Box::new(move |e: web_sys::Event| with(|m| {
                if !m.log_on { return; }
                let what = describe(e.target());
                let more = match name {
                    "focusin" | "focusout" => format!(" related={}{}", describe(e.dyn_ref::<web_sys::FocusEvent>().and_then(|f| f.related_target())), e.target().and_then(|t| t.dyn_into::<HtmlElement>().ok()).filter(|h| text_value(h).is_some()).map(|h| format!(" caret {}", caret_of(&h))).unwrap_or_default()),
                    "keydown" => format!(" key={}", e.dyn_ref::<web_sys::KeyboardEvent>().map(|k| k.key()).unwrap_or_default()),
                    "touchstart" | "touchend" | "touchcancel" => {
                        let t = e.dyn_ref::<web_sys::TouchEvent>();
                        let at = t.and_then(|t| t.changed_touches().get(0)).map(|p| (p.client_x(), p.client_y()));
                        let doc = web_sys::window().and_then(|w| w.document());
                        let under = at.and_then(|(x, y)| doc.as_ref()?.element_from_point(x as f32, y as f32)).map(|el| describe(Some(el.into()))).unwrap_or_default();
                        let vv = web_sys::window().and_then(|w| w.visual_viewport()).map(|v| format!(" visual top {} h {}", v.offset_top().round(), v.height().round())).unwrap_or_default();
                        let fields = if name == "touchstart" { m.items.values().filter(|i| matches!(i.kind, Kind::Line | Kind::Lines)).filter_map(|i| { let r = i.el.get_bounding_client_rect(); (r.height() > 2.0).then(|| format!("{}@{},{}", describe(Some(i.el.clone().into())), r.top().round(), r.height().round())) }).collect::<Vec<_>>().join(" ") } else { String::new() };
                        format!(" fingers={} at={:?} under={under}{vv}{}", t.map(|t| t.touches().length()).unwrap_or(0), at, if fields.is_empty() { String::new() } else { format!(" fields: {fields}") })
                    }
                    _ => String::new(),
                };
                m.log(&format!("{name} {what}{more}"));
            })) as Box<dyn FnMut(web_sys::Event)>);
            let opts = web_sys::AddEventListenerOptions::new();
            opts.set_passive(true);
            opts.set_capture(true);
            let _ = doc_t.add_event_listener_with_callback_and_add_event_listener_options(name, c.as_ref().unchecked_ref(), &opts);
            extra.push(c);
        }
        if let Some(w) = web_sys::window() {
            let resize = |label: &'static str| Closure::wrap(Box::new(move |_e: web_sys::Event| with(|m| {
                if !m.log_on { return; }
                let w = web_sys::window();
                let vv = w.as_ref().and_then(|w| w.visual_viewport()).map(|v| format!("visual {}x{} at {} scale {}", v.width().round(), v.height().round(), v.offset_top().round(), v.scale())).unwrap_or_default();
                let inner = w.as_ref().map(|w| format!("inner {}x{}", w.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(0.0), w.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(0.0))).unwrap_or_default();
                m.log(&format!("{label} {inner} {vv}"));
            })) as Box<dyn FnMut(web_sys::Event)>);
            let c = resize("resize");
            let _ = w.add_event_listener_with_callback("resize", c.as_ref().unchecked_ref());
            extra.push(c);
            if let Some(vv) = w.visual_viewport() {
                let c = resize("visual-resize");
                let _ = vv.add_event_listener_with_callback("resize", c.as_ref().unchecked_ref());
                extra.push(c);
            }
            let c = Closure::wrap(Box::new(move |_e: web_sys::Event| with(|m| if m.log_on { m.log("window blur") })) as Box<dyn FnMut(web_sys::Event)>);
            let _ = w.add_event_listener_with_callback("blur", c.as_ref().unchecked_ref());
            extra.push(c);
            let c = Closure::wrap(Box::new(move |_e: web_sys::Event| with(|m| if m.log_on { m.log("window focus") })) as Box<dyn FnMut(web_sys::Event)>);
            let _ = w.add_event_listener_with_callback("focus", c.as_ref().unchecked_ref());
            extra.push(c);
        }
        // the page's pinch on the canvas: Safari's gesture events and touch pointers go to neither egui nor eframe (eframe
        // cancels gestures and presses on touch pointers as well as touches); on_touch has given egui the finger already
        if !super::pinch_in_egui_now() {
            if let Some(parent) = root.parent_node() {
                for name in ["gesturestart", "gesturechange", "gestureend", "pointerdown", "pointerup", "pointermove", "pointercancel"] {
                    let gesture = name.starts_with("gesture");
                    let c = Closure::wrap(Box::new(move |e: web_sys::Event| with(|m| {
                        if !is_canvas(m, &e) { return; }
                        let touch = e.dyn_ref::<web_sys::PointerEvent>().is_some_and(|p| p.pointer_type() == "touch");
                        if gesture || touch { e.stop_propagation(); }
                    })) as Box<dyn FnMut(web_sys::Event)>);
                    let opts = web_sys::AddEventListenerOptions::new();
                    opts.set_passive(true);
                    opts.set_capture(true);
                    let _ = parent.add_event_listener_with_callback_and_add_event_listener_options(name, c.as_ref().unchecked_ref(), &opts);
                    extra.push(c);
                }
            }
        }
        out.extend(extra);
        out
    }

    // an element in the log: its field's label or role, else its tag
    fn describe(t: Option<web_sys::EventTarget>) -> String {
        let Some(el) = t.and_then(|t| t.dyn_into::<Element>().ok()) else { return "none".into() };
        let label = el.get_attribute("aria-label").or_else(|| {
            let doc = el.owner_document()?;
            let ids = el.get_attribute("aria-labelledby")?;
            Some(ids.split(' ').filter_map(|i| doc.get_element_by_id(i)).filter_map(|e| e.text_content()).collect::<Vec<_>>().join(" "))
        }).unwrap_or_default();
        let role = el.get_attribute("data-role").unwrap_or_else(|| el.tag_name().to_lowercase());
        if label.is_empty() { role } else { format!("{role} \"{}\"", label.trim()) }
    }

    fn describe_id(items: &HashMap<u64, Item>, dom_id: &str) -> String {
        dom_id.strip_prefix("ao-n-").and_then(|n| n.parse::<u64>().ok()).and_then(|n| items.get(&n)).map(|i| describe(Some(i.el.clone().into()))).unwrap_or_else(|| "an unmirrored widget".into())
    }


    fn is_canvas(m: &Mirror, e: &web_sys::Event) -> bool {
        let c: &web_sys::EventTarget = m.canvas.as_ref();
        e.target().as_ref() == Some(c)
    }

    fn clickable(role: &str) -> bool { matches!(role, "button" | "checkbox" | "switch" | "radio" | "combobox" | "option" | "link" | "menuitem" | "tab") }

    fn on_touch(m: &mut Mirror, e: &web_sys::Event, phase: ::egui::TouchPhase) {
        let Some(t) = e.dyn_ref::<web_sys::TouchEvent>() else { return };
        e.stop_propagation();
        // two fingers: the browser's zoom, untouched (no preventDefault); egui lets go of the first finger's press and
        // sees nothing more until every finger is up
        if !super::pinch_in_egui_now() {
            if m.page_pinch || (phase == ::egui::TouchPhase::Start && t.touches().length() >= 2) {
                if !m.page_pinch {
                    m.page_pinch = true;
                    let far = Pos2::new(-1.0e6, -1.0e6);
                    m.queue.push(Event::PointerMoved(far));
                    m.queue.push(Event::PointerButton { pos: far, button: ::egui::PointerButton::Primary, pressed: false, modifiers: ::egui::Modifiers::NONE });
                    m.queue.push(Event::PointerGone);
                    m.touching = Touching::default();
                    m.ctx.request_repaint();
                }
                if t.touches().length() == 0 { m.page_pinch = false; }
                return;
            }
        }
        let node = node_of(e.target()).map(|(id, _)| id);
        let now = js_sys::Date::now();
        let changed = t.changed_touches();
        for i in 0..changed.length() {
            let Some(touch) = changed.get(i) else { continue };
            let (x, y) = (touch.client_x() as f64, touch.client_y() as f64);
            let pos = m.point(x, y);
            let primary = i == 0 && (phase != ::egui::TouchPhase::Start || t.touches().length() == 1);
            match phase {
                ::egui::TouchPhase::Start if primary => {
                    // a finger down stops a scroll still moving, as on a web page
                    if m.fling.take().is_some() { m.queue.push(Event::PointerGone); }
                    // and ends egui's scroll: what was left of the last one (a quick flick's wheel turns egui spreads over
                    // frames) never carries into this touch
                    m.queue.push(wheel(Vec2::ZERO, ::egui::TouchPhase::End));
                    m.touching = Touching { start: Some((x, y, now)), moved: false, node, selecting: false, dragging: false, last: Some((pos, now)), speed: Vec2::ZERO, anchor: None, latch: None, owed: Vec2::ZERO };
                    m.pressed = node.map(|n| (n, now));
                    m.queue.push(Event::PointerMoved(pos));
                    m.queue.push(Event::PointerButton { pos, button: ::egui::PointerButton::Primary, pressed: true, modifiers: ::egui::Modifiers::NONE });
                }
                ::egui::TouchPhase::Move if primary => {
                    if let Some((x0, y0, t0)) = m.touching.start {
                        // (held still until now: judged before this move counts)
                        if !m.touching.selecting && !m.touching.dragging && !m.touching.moved && now - t0 >= LONG_PRESS_MS { m.touching.selecting = true; }
                        if !m.touching.moved && ((x - x0).powi(2) + (y - y0).powi(2)).sqrt() > TAP_SLOP { m.touching.moved = true; }
                        // a finger held still past a long press is the page's: its press-and-drag (the caret, the
                        // loupe, a selection's handles), never a scroll. A finger that moves past the slop before then is
                        // egui's scroll, wherever it went down (a field, a label, the drawing), and its moves are
                        // cancelled. The small moves of a finger held still are never cancelled: iOS would take the
                        // touch as the page's own and drop its press-and-drag
                        if m.touching.moved && !m.touching.selecting { e.prevent_default(); }
                    }
                    // past the slop, before a long press, the finger scrolls: the press lets go where nothing is (so the
                    // field or button under it is neither dragged nor clicked), and each move is a scroll by as much as the
                    // finger moved, of what is under the finger (a page's scroll, which egui's own drag scrolling isn't:
                    // that one is on only once egui has seen touch events, and they change how egui treats a tap)
                    if m.touching.moved && !m.touching.selecting {
                        if !m.touching.dragging {
                            m.touching.dragging = true;
                            m.touching.anchor = m.touching.start.map(|(x0, y0, _)| m.point(x0, y0));
                            let far = Pos2::new(-1.0e6, -1.0e6);
                            m.queue.push(Event::PointerMoved(far));
                            m.queue.push(Event::PointerButton { pos: far, button: ::egui::PointerButton::Primary, pressed: false, modifiers: ::egui::Modifiers::NONE });
                            // a finger's scroll: egui moves by each turn as it comes (no smoothing, which would leave part
                            // of a fast swipe for later frames), until the touch's scroll ends
                            m.queue.push(wheel(Vec2::ZERO, ::egui::TouchPhase::Start));
                        }
                        if let Some((last, t)) = m.touching.last {
                            let d = pos - last;
                            let dt = (now - t).max(1.0) as f32;
                            m.touching.speed = m.touching.speed * 0.4 + (d / dt) * 0.6;
                            if m.touching.latch == Some(true) {
                                let z = m.ctx.zoom_factor();
                                page_scroll(&m.canvas, -d * z);
                            } else {
                                m.queue.push(Event::PointerMoved(m.touching.anchor.unwrap_or(pos)));
                                m.queue.push(wheel(d, ::egui::TouchPhase::Move));
                                if m.touching.latch.is_none() { m.touching.owed += d; }
                            }
                        }
                        m.touching.last = Some((pos, now));
                        m.ctx.request_repaint();
                        continue;
                    }
                    m.touching.last = Some((pos, now));
                    m.queue.push(Event::PointerMoved(pos));
                }
                ::egui::TouchPhase::End | ::egui::TouchPhase::Cancel if primary && m.touching.dragging => {
                    // the scroll goes on after the lift at the finger's speed, slowing down (the pointer stays over what
                    // scrolls until it stops)
                    let fresh = m.touching.last.is_some_and(|(_, t)| now - t < 80.0);
                    let v = if fresh && phase == ::egui::TouchPhase::End { m.touching.speed } else { Vec2::ZERO };
                    m.fling_page = m.touching.latch == Some(true);
                    if v.length() > 0.05 { m.fling = Some((v, now, m.touching.anchor.or(m.touching.last.map(|l| l.0)).unwrap_or(pos))); } else { m.queue.push(Event::PointerGone); }
                    // egui's scroll ends with the finger, or, flinging the form, when the fling stops
                    if m.fling.is_none() || m.fling_page { m.queue.push(wheel(Vec2::ZERO, ::egui::TouchPhase::End)); }
                    m.touching = Touching::default();
                }
                ::egui::TouchPhase::End | ::egui::TouchPhase::Cancel if primary => {
                    m.queue.push(Event::PointerButton { pos, button: ::egui::PointerButton::Primary, pressed: false, modifiers: ::egui::Modifiers::NONE });
                    m.queue.push(Event::PointerGone);
                    let tap = m.touching.start.is_some_and(|(_, _, t0)| now - t0 < LONG_PRESS_MS) && !m.touching.moved;
                    if tap { if let Some(n) = node.filter(|n| m.items.get(n).is_some_and(|i| matches!(i.kind, Kind::Line | Kind::Lines))) { m.tapped = Some((n, now)); } }
                    // a tap on a field's own input: the browser puts the caret where the finger was, as on any web page
                    // (egui's caret from the same press is never written back over it: on iOS it could land first, or be
                    // from before the field had egui's focus)
                    // a tap that missed every page element and hit the canvas: inside a field's drawn box it focuses that
                    // field here, inside the tap (iOS opens the keyboard only then, and would otherwise focus the canvas);
                    // elsewhere it leaves the field, as a tap outside a web form's field does
                    let on_words = e.target().and_then(|t| t.dyn_into::<Element>().ok()).is_some_and(|el| el.tag_name() == "SPAN" && m.is_ours(&el));
                    if tap && phase == ::egui::TouchPhase::End && (is_canvas(m, e) || on_words) {
                        let c = m.canvas.get_bounding_client_rect();
                        let at = Pos2::new((x - c.left()) as f32, (y - c.top()) as f32);
                        let hit = m.items.iter().filter_map(|(id, i)| i.hit.filter(|r| r.contains(at)).map(|r| (*id, r.area(), i.el.clone()))).min_by(|a, b| a.1.total_cmp(&b.1));
                        if let Some((id, _, el)) = hit {
                            e.prevent_default();
                            let _ = focus_without_scroll(&el);
                            // the tap was beside the text (the box's padding, the label): the caret goes to the end, as
                            // a browser puts it when a label focuses its field
                            if let Some(v) = text_value(&el) { let n = v.encode_utf16().count() as u32; set_selection(&el, n, n, false); }
                            let _ = id;
                            if m.log_on { m.log(&format!("caret set: end (tap beside the text) -> {}", caret_of(&el))); }
                            if m.log_on { m.log(&format!("tap on canvas at {},{} -> field {}", at.x.round(), at.y.round(), describe(Some(el.into())))); }
                        } else if is_canvas(m, e) {
                            if let Some(active) = m.active.and_then(|a| m.items.get(&a)).map(|i| i.el.clone()) { let _ = active.blur(); }
                        }
                    }
                    m.touching = Touching::default();
                }
                _ => {}
            }
            // egui's own touches serve only its pinch; with the page's pinch a finger is egui's pointer and nothing more
            if super::pinch_in_egui_now() {
                m.queue.push(Event::Touch { device_id: ::egui::TouchDeviceId(0), id: ::egui::TouchId(touch.identifier() as u64), phase, pos, force: Some(touch.force()) });
            }
        }
        m.ctx.request_repaint();
    }

    fn on_pointer(m: &mut Mirror, e: &web_sys::Event, name: &str) {
        // eframe listens on the document for releases and moves: a press that started on a field is ours to finish
        e.stop_propagation();
        let Some(p) = e.dyn_ref::<web_sys::PointerEvent>() else { return };
        if p.pointer_type() == "touch" { return; }
        let pos = m.point(p.client_x() as f64, p.client_y() as f64);
        let button = match p.button() { 1 => ::egui::PointerButton::Middle, 2 => ::egui::PointerButton::Secondary, _ => ::egui::PointerButton::Primary };
        let modifiers = ::egui::Modifiers { alt: p.alt_key(), ctrl: p.ctrl_key(), shift: p.shift_key(), mac_cmd: p.meta_key(), command: p.ctrl_key() || p.meta_key() };
        match name {
            "pointerdown" => {
                m.touching = Touching { start: Some((p.client_x() as f64, p.client_y() as f64, js_sys::Date::now())), moved: false, node: node_of(e.target()).map(|(id, _)| id), ..Default::default() };
                m.pressed = m.touching.node.map(|n| (n, js_sys::Date::now()));
                m.push(Event::PointerMoved(pos));
                m.push(Event::PointerButton { pos, button, pressed: true, modifiers });
            }
            "pointermove" => {
                if let Some((x0, y0, _)) = m.touching.start { if ((p.client_x() as f64 - x0).powi(2) + (p.client_y() as f64 - y0).powi(2)).sqrt() > TAP_SLOP { m.touching.moved = true; } }
                m.push(Event::PointerMoved(pos));
            }
            "pointerup" => {
                m.push(Event::PointerButton { pos, button, pressed: false, modifiers });
                m.touching = Touching::default();
            }
            _ => {}
        }
    }

    // ---- egui frames -> the page ----------------------------------------------------------------------------------

    impl Mirror {
        fn before_pass(&mut self, ctx: &Context, input: &mut RawInput) {
            // a scroll's end in the same frame as its last turns would drop them (egui clears the frame's scroll at an
            // end): a quick swipe's last moves and its lift often come together, so the end waits for the next frame
            let cut = self.queue.iter().position({ let mut turned = false; move |e| match e {
                Event::MouseWheel { phase: ::egui::TouchPhase::End | ::egui::TouchPhase::Cancel, .. } => turned,
                Event::MouseWheel { delta, .. } => { if *delta != Vec2::ZERO { turned = true; } false }
                _ => false,
            } });
            let later = cut.map(|i| self.queue.split_off(i)).unwrap_or_default();
            if !later.is_empty() { ctx.request_repaint(); }
            self.wheeled = self.touching.dragging && self.queue.iter().any(|e| matches!(e, Event::MouseWheel { .. }));
            input.events.append(&mut self.queue);
            self.queue = later;
            // a scroll still moving after the finger lifted: as far as its speed carries it since the last frame, slowing
            if let Some((v, t, at)) = self.fling {
                let now = js_sys::Date::now();
                let dt = (now - t).clamp(0.0, 50.0) as f32;
                let v2 = v * 0.95f32.powf(dt / 16.0);
                if v2.length() < 0.02 {
                    self.fling = None;
                    if !self.fling_page { input.events.push(wheel(Vec2::ZERO, ::egui::TouchPhase::End)); }
                    input.events.push(Event::PointerGone);
                } else {
                    if self.fling_page { page_scroll(&self.canvas, -v * dt * ctx.zoom_factor()); } else {
                        input.events.push(Event::PointerMoved(at));
                        input.events.push(wheel(v * dt, ::egui::TouchPhase::Move));
                    }
                    self.fling = Some((v2, now, at));
                    ctx.request_repaint();
                }
            }
            // a mirrored field has the page's focus: to egui its viewport does (so it draws the caret and takes keys)
            // the page's focused element is the truth, read each frame (a focus event can be missed: an iframe's first
            // tap, a field focused before this layer listened); egui's focus follows it before any widget runs
            self.active = self.active_field();
            if let Some(id) = self.active {
                input.focused = true;
                // not while a finger is down: iOS moves the page's focus at the lift, and egui's press may already be
                // on the field being tapped
                let egui_id = unsafe { ::egui::Id::from_high_entropy_bits(id) };
                if self.touching.start.is_none() && ctx.memory(|m| m.focused()) != Some(egui_id) { ctx.memory_mut(|m| m.request_focus(egui_id)); }
            }
            if let Some(id) = self.left.take() {
                if self.active.is_none() { ctx.memory_mut(|m| m.surrender_focus(unsafe { ::egui::Id::from_high_entropy_bits(id) })); }
            }
            self.pinch_zoom(ctx, input);
        }

        fn is_ours(&self, a: &Element) -> bool { let r: &Element = self.root.as_ref(); a.parent_element().as_ref() == Some(r) }

        fn log(&mut self, line: &str) {
            let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return };
            if self.log_el.is_none() {
                let Ok(el) = doc.create_element("pre") else { return };
                let Ok(el) = el.dyn_into::<HtmlElement>() else { return };
                el.set_id("ao-web-page-log");
                let _ = el.set_attribute("style", "position:fixed;right:0;top:0;width:min(420px,90vw);max-height:40vh;overflow:auto;margin:0;padding:6px;z-index:2147483647;background:rgba(255,255,255,.92);color:#111;font:11px/1.3 ui-monospace,monospace;white-space:pre-wrap;border:1px solid #999;pointer-events:auto;-webkit-user-select:text;user-select:text");
                if let Some(body) = doc.body() { let _ = body.append_child(&el); }
                self.log_el = Some(el);
            }
            let Some(el) = &self.log_el else { return };
            let t = js_sys::Date::now() % 100000.0 / 1000.0;
            let text = format!("{}{:>7.3} {line}\n", el.text_content().unwrap_or_default(), t);
            let lines: Vec<&str> = text.lines().collect();
            let keep = lines[lines.len().saturating_sub(80)..].join("\n") + "\n";
            el.set_text_content(Some(&keep));
            el.set_scroll_top(el.scroll_height());
        }

        fn active_field(&self) -> Option<u64> {
            let doc = web_sys::window().and_then(|w| w.document())?;
            let a = doc.active_element()?;
            if !self.is_ours(&a) { return None; }
            let id = a.get_attribute(MARK)?.parse::<u64>().ok()?;
            self.items.get(&id).filter(|i| matches!(i.kind, Kind::Line | Kind::Lines)).map(|_| id)
        }

        // what Tab and the keyboard's arrows go through, in reading order (fields, buttons, switches)
        fn stops(&self) -> Vec<u64> { self.order.iter().copied().filter(|n| self.items.get(n).is_some_and(|i| i.el.tab_index() >= 0)).collect() }

        // the edges are open unless the form was found to end there (the arrows then grey out, as at a web form's ends)
        fn place_edges(&mut self) {
            let now = web_sys::window().and_then(|w| w.document()).and_then(|d| d.active_element()).filter(|a| self.is_ours(a)).and_then(|a| a.get_attribute(MARK)).and_then(|v| v.parse::<u64>().ok());
            if now.is_some() { self.last_active = now; }
            let Some((before, after)) = self.edges.clone() else { return };
            // (while stepping, an edge keeps its focus: a disabled input would lose it)
            if self.stepping.is_some() { return; }
            // the edges sit a pixel inside the drawing's top left and bottom left corners
            let c: &HtmlElement = self.canvas.as_ref();
            let (left, top, h) = (c.offset_left(), c.offset_top(), c.client_height());
            for (el, y) in [(&before, top + 1), (&after, top + (h - 2).max(0))] {
                let s = el.style();
                let (l, t) = (format!("{left}px"), format!("{y}px"));
                if s.get_property_value("left").ok().as_deref() != Some(l.as_str()) { let _ = s.set_property("left", &l); }
                if s.get_property_value("top").ok().as_deref() != Some(t.as_str()) { let _ = s.set_property("top", &t); }
            }
            let stops = self.stops();
            if self.edge_end.is_some_and(|(d, f)| stops.get(if d < 0 { 0 } else { stops.len().saturating_sub(1) }) != Some(&f)) { self.edge_end = None; }
            for (el, dir) in [(&before, -1), (&after, 1)] {
                let open = !stops.is_empty() && !self.edge_end.is_some_and(|(d, _)| d == dir);
                if el.disabled() == open { el.set_disabled(!open); }
            }
        }

        // an edge has the focus: scroll the form a little each frame until a field is drawn past the one it came from,
        // then that field takes the focus; if the form doesn't move, it ends there, and the field keeps the focus
        fn step_past_edge(&mut self, ctx: &Context) {
            self.place_edges();
            let Some((dir, from, frames, still, top)) = self.stepping else { return };
            let fields = self.stops();
            let at = fields.iter().position(|n| *n == from);
            let next = at.and_then(|i| if dir > 0 { fields.get(i + 1) } else if i > 0 { fields.get(i - 1) } else { None }).and_then(|n| self.items.get(n)).map(|i| i.el.clone());
            if let Some(next) = next {
                self.stepping = None;
                let _ = focus_without_scroll(&next);
                if let Some(v) = text_value(&next) { let n = v.encode_utf16().count() as u32; set_selection(&next, n, n, false); }
                if self.log_on { self.log(&format!("arrow past the drawn fields -> {}, caret set: end -> {}", describe(Some(next.clone().into())), caret_of(&next))); }
                return;
            }
            let from_el = self.items.get(&from).map(|i| i.el.clone());
            // what the scroll turns over and is watched on: the field it came from if it shows, else the nearest stop that
            // shows (the one it came from may be scrolled half out, hidden: it doesn't move)
            let shown = |n: &u64| self.items.get(n).and_then(|i| i.hit).map(|r| (*n, r));
            let near = self.items.get(&from).and_then(|i| i.hit).map(|r| (from, r)).or_else(|| if dir < 0 { fields.iter().find_map(shown) } else { fields.iter().rev().find_map(shown) });
            let now_top = near.and_then(|(n, _)| self.items.get(&n)).map(|i| i.el.get_bounding_client_rect().top()).unwrap_or(f64::NAN);
            // (still: since when the form hasn't moved, in ms; it ends there once it stays put for a moment)
            let t = js_sys::Date::now();
            let still = if frames > 0 && (now_top - top).abs() < 0.5 { if still == 0 { t as u64 } else { still } } else { 0 };
            let ended = still != 0 && t - still as f64 > 400.0;
            if at.is_none() || ended || frames > 600 {
                self.stepping = None;
                if ended { self.edge_end = Some((dir, from)); }
                if self.log_on { self.log("arrow past the drawn fields: the form ends here"); }
                match from_el { Some(e) => { let _ = focus_without_scroll(&e); if let Some(v) = text_value(&e) { let n = v.encode_utf16().count() as u32; set_selection(&e, n, n, false); } } None => { if let Some((b, a)) = &self.edges { let _ = b.blur(); let _ = a.blur(); } } }
                return;
            }
            // the wheel turns over the field it came from, so the scroll is the form's around it
            if let Some((_, r)) = near {
                let zoom = ctx.zoom_factor();
                self.queue.push(Event::PointerMoved(Pos2::new(r.center().x / zoom, r.center().y / zoom)));
                self.queue.push(Event::MouseWheel { unit: ::egui::MouseWheelUnit::Point, delta: Vec2::new(0.0, -(dir as f32) * 48.0 / zoom), modifiers: ::egui::Modifiers::NONE, phase: ::egui::TouchPhase::Move, source: ::egui::MouseWheelSource::Unknown });
            }
            self.stepping = Some((dir, from, frames + 1, still, now_top));
            ctx.request_repaint();
        }

        // typing into a held field: scroll the form toward where it went, over where it was, until the app draws it again;
        // then its typed value goes to egui (egui then keeps its caret in view). If the form stops moving, it stays held
        fn scroll_back_to_held(&mut self, ctx: &Context) {
            // remember each drawn field's place, for when it goes
            if let Some(a) = self.active_field() { if let Some(r) = self.items.get(&a).and_then(|i| i.hit) { self.held_last = Some((a, r)); } }
            // a value typed while held goes to egui each frame the field is drawn until egui has it (the scroll back may
            // still be easing, and carry the field out again for a frame)
            if let Some((pid, pv)) = self.pending.clone() {
                let drawn = self.held.is_none_or(|h| h.0 != pid) && self.items.contains_key(&pid);
                let has = self.nodes.get(&NodeId(pid)).and_then(|n| n.value().map(|v| v.to_string()));
                if drawn && self.returning.is_none() && has.as_deref() != Some(pv.as_str()) {
                    self.queue.push(action(pid, Action::SetValue, Some(ActionData::Value(pv.into()))));
                    ctx.request_repaint();
                }
            }
            let Some((id, value, still, top, frames)) = self.returning.clone() else {
                // a value still waiting, and the field scrolled out again: back to it again
                if let Some((pid, pv)) = self.pending.clone() {
                    if self.held.is_some_and(|h| h.0 == pid) { self.returning = Some((pid, pv, 0, f64::NAN, 0)); ctx.request_repaint(); }
                }
                return;
            };
            // back once it shows (drawn in the tree is not enough: it may be cut by the list's edge)
            let shown = self.held.is_none_or(|h| h.0 != id) && self.items.get(&id).is_some_and(|i| i.hit.is_some());
            if shown {
                self.returning = None;
                if self.items.contains_key(&id) {
                    self.queue.push(action(id, Action::SetValue, Some(ActionData::Value(value.into()))));
                    if self.log_on { self.log("the field is drawn again: its typed value goes to egui"); }
                }
                ctx.request_repaint();
                return;
            }
            let Some(r) = self.held.filter(|h| h.0 == id).map(|h| h.1).or(self.held_last.filter(|h| h.0 == id).map(|h| h.1)) else { return };
            let c: &HtmlElement = self.canvas.as_ref();
            let h = c.client_height() as f32;
            // which way: it went above the drawing or below it
            let dir: f32 = if r.center().y < h / 2.0 { 1.0 } else { -1.0 };
            // watched: the first drawn field's top (the form moving at all)
            let now_top = self.order.first().and_then(|n| self.items.get(n)).map(|i| i.el.get_bounding_client_rect().top()).unwrap_or(f64::NAN);
            let t = js_sys::Date::now();
            let still = if frames > 0 && (now_top - top).abs() < 0.5 { if still == 0 { t as u64 } else { still } } else { 0 };
            if (still != 0 && t - still as f64 > 400.0) || frames > 900 {
                self.returning = None;
                if self.log_on { self.log("the form doesn't scroll back to the field: it stays out of view"); }
                return;
            }
            let zoom = ctx.zoom_factor();
            let at = Pos2::new(r.center().x, r.center().y.clamp(24.0, (h - 24.0).max(24.0)));
            self.queue.push(Event::PointerMoved(Pos2::new(at.x / zoom, at.y / zoom)));
            self.queue.push(Event::MouseWheel { unit: ::egui::MouseWheelUnit::Point, delta: Vec2::new(0.0, dir * 120.0 / zoom), modifiers: ::egui::Modifiers::NONE, phase: ::egui::TouchPhase::Move, source: ::egui::MouseWheelSource::Unknown });
            self.returning = Some((id, value, still, now_top, frames + 1));
            ctx.request_repaint();
        }

        // a drag's first scroll went to the form: if a scroll area of the form took it, the drag stays the form's; if
        // none did (at its end that way, or nothing to scroll), the drag is the page's from then on, as a page hands a
        // scroll that starts at a scroller's end to the one around it, and the scroll owed goes to the page. (egui
        // leaves the frame's wheel delta in place unless a scroll area consumed it)
        fn latch_drag(&mut self, ctx: &Context) {
            if !self.touching.dragging || self.touching.latch.is_some() || self.touching.owed == Vec2::ZERO { return; }
            if !std::mem::take(&mut self.wheeled) { return; }
            // judged along the drag's main direction only: a finger never moves straight, and a list that scrolls up
            // and down leaves the sideways part of each turn to whatever is around it
            let left = ctx.input(|i| i.smooth_scroll_delta());
            let owed = self.touching.owed;
            let axis = if owed.y.abs() >= owed.x.abs() { 1 } else { 0 };
            if left[axis].abs() > 0.01 && left[axis].signum() == owed[axis].signum() {
                self.touching.latch = Some(true);
                let owed = std::mem::take(&mut self.touching.owed);
                page_scroll(&self.canvas, -owed * ctx.zoom_factor());
                if self.log_on { self.log("the form is at its end this way: the drag scrolls the page"); }
            } else {
                self.touching.latch = Some(false);
            }
        }

        fn focused_now(&self) -> bool {
            let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return false };
            doc.active_element().is_some_and(|a| self.is_ours(&a))
        }

        // two fingers set egui's zoom factor (as Cmd +/- does) and scroll nothing; Safari's gesture scale does the same
        fn pinch_zoom(&mut self, ctx: &Context, input: &mut RawInput) {
            if !super::pinch_in_egui_now() { return; }
            for e in &input.events {
                if let Event::Touch { id, phase, pos, .. } = e {
                    match phase {
                        ::egui::TouchPhase::Start | ::egui::TouchPhase::Move => {
                            if let Some(f) = self.fingers.iter_mut().find(|f| f.0 == id.0) { f.1 = *pos } else { self.fingers.push((id.0, *pos)) }
                        }
                        _ => self.fingers.retain(|f| f.0 != id.0),
                    }
                }
            }
            if self.fingers.len() >= 2 {
                let d = self.fingers[0].1.distance(self.fingers[1].1).max(1.0);
                if !self.pinching {
                    // the first finger's press ends where no widget is, so lifting it clicks nothing
                    let away = Pos2::new(-1.0e6, -1.0e6);
                    input.events.retain(|e| !matches!(e, Event::PointerMoved(_) | Event::PointerButton { .. } | Event::Touch { .. } | Event::Zoom(_) | Event::MouseWheel { .. }));
                    input.events.push(Event::PointerMoved(away));
                    input.events.push(Event::PointerButton { pos: away, button: ::egui::PointerButton::Primary, pressed: false, modifiers: ::egui::Modifiers::NONE });
                    input.events.push(Event::PointerGone);
                    self.pinching = true;
                    self.pinch = Some(d);
                    return;
                }
                if let Some(d0) = self.pinch { zoom_by(ctx, d / d0); }
                self.pinch = Some(d);
            } else {
                self.pinch = None;
            }
            if self.pinching {
                input.events.retain(|e| !matches!(e, Event::PointerMoved(_) | Event::PointerButton { .. } | Event::Touch { .. } | Event::Zoom(_) | Event::MouseWheel { .. }));
                if self.fingers.is_empty() { self.pinching = false; input.events.push(Event::PointerGone); }
                return;
            }
            let mut scale = 1.0;
            input.events.retain(|e| if let Event::Zoom(f) = e { scale *= f; false } else { true });
            if scale != 1.0 { zoom_by(ctx, scale); }
        }

        fn after_pass(&mut self, ctx: &Context, output: &mut FullOutput) {
            if let Some(update) = &output.platform_output.accesskit_update {
                if let Some(tree) = &update.tree { self.tree_root = Some(tree.root); }
                for (id, node) in &update.nodes { self.nodes.insert(*id, node.clone()); }
            }
            let Some(root) = self.tree_root else { return };
            let _ = self.place_root();
            // the tree in reading order: what a screen reader reads, and the order Tab and the keyboard's arrows follow
            let mut wanted: Vec<(u64, Kind, Role)> = Vec::new();
            let mut stack = vec![root];
            let mut seen = std::collections::HashSet::new();
            let mut walk = Vec::new();
            self.parents.clear();
            while let Some(id) = stack.pop() {
                if !seen.insert(id) { continue; }
                let Some(node) = self.nodes.get(&id) else { continue };
                walk.push(id);
                for c in node.children().iter().rev() { stack.push(*c); self.parents.insert(c.0, id); }
            }
            for id in &walk {
                let node = &self.nodes[id];
                if let Some(kind) = kind_of(node) { wanted.push((id.0, kind, node.role())); }
            }
            // nodes no longer reachable go (egui sends the whole tree each frame)
            let reachable: std::collections::HashSet<NodeId> = walk.iter().copied().collect();
            self.nodes.retain(|id, _| reachable.contains(id));
            let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return };
            let mut keep: std::collections::HashSet<u64> = wanted.iter().map(|w| w.0).collect();
            // the focused field stays when its row is no longer drawn (held); it is let go once it loses the focus
            let active = self.active_field();
            let was_held = self.held.map(|h| h.0);
            self.held = None;
            if let Some(a) = active.filter(|a| !keep.contains(a)) {
                let last = self.items.get(&a).and_then(|i| i.hit).or_else(|| self.held_last.filter(|h| h.0 == a).map(|h| h.1));
                if let (Some(r), Some(el)) = (last, self.items.get(&a).map(|i| i.el.clone())) {
                    keep.insert(a);
                    self.held = Some((a, r));
                    if was_held != Some(a) {
                        // out of reach (no taps), inside the drawing (a page has nothing to scroll to), still focused
                        let c: &HtmlElement = self.canvas.as_ref();
                        let top = (r.min.y as f64).clamp(0.0, (c.client_height() as f64 - r.height() as f64).max(0.0));
                        let st = el.style();
                        let _ = st.set_property("pointer-events", "none");
                        let _ = st.set_property("top", &format!("{top}px"));
                        if let Some(item) = self.items.get_mut(&a) { item.hit = None; item.shown = String::new(); }
                        if self.log_on { self.log(&format!("{} scrolled out of the drawn rows: its input stays focused", describe(Some(el.into())))); }
                    }
                }
            }
            // (a field that lost the focus is neither scrolled back to nor waited on)
            if self.returning.as_ref().is_some_and(|r| active != Some(r.0)) { self.returning = None; }
            if self.pending.as_ref().is_some_and(|p| active != Some(p.0)) { self.pending = None; }
            for (id, item) in self.items.iter() { if !keep.contains(id) { item.el.remove(); } }
            self.items.retain(|id, _| keep.contains(id));
            let zoom = ctx.zoom_factor();
            for (id, kind, role) in &wanted {
                let node = self.nodes[&NodeId(*id)].clone();
                let make = match self.items.get(id) { Some(it) => it.kind != *kind || it.el.get_attribute("data-role").as_deref() != Some(role_name(*role)), None => true };
                if make {
                    if let Some(old) = self.items.remove(id) { old.el.remove(); }
                    let Ok(el) = make_element(&doc, *id, *kind, *role) else { continue };
                    self.items.insert(*id, Item { el, kind: *kind, shown: String::new(), hit: None, measured: None });
                }
                self.update_item(ctx, *id, &node, zoom);
            }
            // put the elements in reading order, moving only those out of place and never the focused one (moving it
            // would blur it, and close the keyboard): the others are placed around it
            let order: Vec<u64> = wanted.iter().map(|w| w.0).collect();
            if order != self.order {
                let focused = doc.active_element();
                let mut prev: Option<web_sys::Node> = None;
                for id in order.iter() {
                    let el: &Element = self.items[id].el.as_ref();
                    if focused.as_ref() == Some(el) { prev = Some(el.clone().into()); continue; }
                    let at = match &prev { Some(p) => p.next_sibling(), None => self.root.first_child() };
                    let node: &web_sys::Node = el.as_ref();
                    if at.as_ref() != Some(node) { let _ = self.root.insert_before(node, at.as_ref()); }
                    prev = Some(node.clone());
                }
                self.order = order;
            }
            // egui's focused node on the root (`data-egui-focus`), so a page or a test can see that it is the page's
            let ef = ctx.memory(|m| m.focused()).map(|i| format!("ao-n-{}", i.value())).unwrap_or_default();
            if self.root.get_attribute("data-egui-focus").unwrap_or_default() != ef { let _ = self.root.set_attribute("data-egui-focus", &ef); }
            if self.log_on {
                let page = web_sys::window().and_then(|w| w.document()).and_then(|d| d.active_element()).map(|a| describe(Some(a.into()))).unwrap_or_default();
                let now = format!("frame: page focus {page}, egui focus {}", if ef.is_empty() { "none".to_string() } else { describe_id(&self.items, &ef) });
                if now != self.log_last { self.log_last = now.clone(); self.log(&now); }
            }
            self.follow_egui_focus(ctx);
            self.latch_drag(ctx);
            self.scroll_back_to_held(ctx);
            self.step_past_edge(ctx);
            self.sync_selection(ctx);
            self.keep_above_keyboard();
        }

        fn place_root(&self) -> Result<(), JsValue> {
            let s = self.root.style();
            let c: &HtmlElement = self.canvas.as_ref();
            s.set_property("top", &format!("{}px", c.offset_top()))?;
            s.set_property("left", &format!("{}px", c.offset_left()))?;
            s.set_property("width", &format!("{}px", c.client_width()))?;
            s.set_property("height", &format!("{}px", c.client_height()))?;
            Ok(())
        }

        // a text field's tap area: the box drawn around it when that box is only its own (an outlined or filled field
        // whose label and padding are part of the field), so a tap anywhere in it focuses the field inside the tap, as
        // a web form's label and padding do; else the text row itself
        fn field_box(&self, ctx: &Context, id: u64, row: ::egui::Rect) -> ::egui::Rect {
            if !matches!(self.items.get(&id).map(|i| i.kind), Some(Kind::Line | Kind::Lines)) { return row; }
            // up through the containers around the text row (a field is often a row in a box with its label): the widest
            // that holds only this field, words, and nothing else to press, and is no more than a field's box
            let mut best = row;
            let mut cur = id;
            for _ in 0..6 {
                let Some(parent) = self.parents.get(&cur).copied() else { break };
                let Some(pnode) = self.nodes.get(&parent) else { break };
                if kind_of(pnode).is_some() { break; }
                let others = pnode.children().iter().filter(|c| c.0 != cur).filter_map(|c| self.nodes.get(c)).any(|n| match kind_of(n) { Some(Kind::Line | Kind::Lines) => true, Some(Kind::Other) => clickable(role_name(n.role())), None => !n.children().is_empty() });
                if others { break; }
                let pid = unsafe { ::egui::Id::from_high_entropy_bits(parent.0) };
                let boxed = match (ctx.read_response(pid), pnode.bounds()) {
                    (Some(r), _) => r.interact_rect,
                    (None, Some(b)) => ::egui::Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32)),
                    (None, None) => { cur = parent.0; continue; }
                };
                if !boxed.is_positive() || !boxed.contains_rect(row.shrink(0.5)) || boxed.height() > row.height().max(24.0) * 2.5 || boxed.width() > row.width() * 2.0 { break; }
                best = boxed;
                cur = parent.0;
            }
            best
        }

        fn update_item(&mut self, ctx: &Context, id: u64, node: &accesskit::Node, zoom: f32) {
            let egui_id = unsafe { ::egui::Id::from_high_entropy_bits(id) };
            let response = ctx.read_response(egui_id);
            // where it is on the canvas: the part of the widget its clip leaves showing, else AccessKit's bounds
            let (rect, shows) = match (&response, node.bounds()) {
                (Some(r), _) => (r.interact_rect, r.interact_rect.is_positive() && ctx.layer_id_at(r.interact_rect.center()).is_none_or(|l| l == r.layer_id)),
                (None, Some(b)) => (::egui::Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32)), true),
                (None, None) => (::egui::Rect::NOTHING, false),
            };
            // the text row's height sets the input's font (its caret and selection handles sit where egui's text is)
            let row_h = rect.height();
            let rect = if shows { self.field_box(ctx, id, rect) } else { rect };
            let hit = if shows && matches!(self.items.get(&id).map(|i| i.kind), Some(Kind::Line | Kind::Lines)) { Some(rect * zoom) } else { None };
            let kind0 = self.items.get(&id).map(|i| i.kind);
            let mut font = (row_h * zoom * 0.6).max(NO_ZOOM_FONT);
            // a field's text sits where egui draws it: the box's padding is the space around egui's first text row (its
            // AccessKit text run), the row's height is the line's, and the letters are spaced to egui's width
            let mut text_css = String::new();
            if matches!(kind0, Some(Kind::Line | Kind::Lines)) && rect.is_positive() {
                if let Some(run) = node.children().iter().filter_map(|c| self.nodes.get(c)).find(|n| n.role() == Role::TextRun) {
                    if let Some(b) = run.bounds() {
                        let z = zoom as f64;
                        let (left, top, right, bottom) = (b.x0 - rect.min.x as f64, b.y0 - rect.min.y as f64, b.x1 - rect.min.x as f64, rect.max.y as f64 - b.y1);
                        let line = (b.y1 - b.y0) * z;
                        if left >= 0.0 && top >= 0.0 && bottom >= 0.0 && line > 0.0 {
                            font = ((line / 1.2) as f32).max(NO_ZOOM_FONT);
                            let first: String = run.value().unwrap_or_default().trim_end_matches('\n').to_string();
                            let n = first.chars().count();
                            let page_w = self.measure(id, &first, font);
                            let spacing = if n > 0 && page_w > 0.0 { ((right - left) * z - page_w) / n as f64 } else { 0.0 };
                            text_css = format!(";padding:{}px 0 {}px {}px;line-height:{}px;letter-spacing:{:.3}px", top * z, if kind0 == Some(Kind::Line) { bottom * z } else { 0.0 }, left * z, line, spacing);
                        }
                    }
                }
            }
            let item = self.items.get_mut(&id).expect("made above");
            item.hit = hit;
            let el = item.el.clone();
            let kind = item.kind;
            let is_active = self.active == Some(id);
            let label = node.label().unwrap_or_default().to_string();
            let value = node.value().unwrap_or_default().to_string();
            // plain text (labels, errors, headings) can be selected and copied: it takes the press, which still reaches
            // egui (the root forwards it), and its words are laid out over egui's
            let words = el.tag_name() == "SPAN";
            let mut attrs: Vec<(&str, String)> = vec![
                ("style", if words && rect.is_positive() { format!("left:{}px;top:{}px;width:{}px;height:{}px;font-size:{}px;line-height:{}px;pointer-events:{}", rect.min.x * zoom, rect.min.y * zoom, rect.width() * zoom, rect.height() * zoom, words_font(rect.height() * zoom), rect.height() * zoom, if shows { "auto" } else { "none" }) } else if rect.is_positive() { format!("left:{}px;top:{}px;width:{}px;height:{}px;font-size:{}px;pointer-events:{}{text_css}", rect.min.x * zoom, rect.min.y * zoom, rect.width() * zoom, rect.height() * zoom, font, if shows { "auto" } else { "none" }) } else { "left:0;top:0;width:1px;height:1px;pointer-events:none".into() }),
            ];
            let ids = |list: &[NodeId]| list.iter().map(|n| format!("ao-n-{}", n.0)).collect::<Vec<_>>().join(" ");
            if !label.is_empty() { attrs.push(("aria-label", label.clone())); }
            if !node.labelled_by().is_empty() { attrs.push(("aria-labelledby", ids(node.labelled_by()))); }
            let mut described: Vec<NodeId> = node.described_by().to_vec();
            if let Some(e) = node.error_message() { if !described.contains(&e) { described.push(e); } }
            if !described.is_empty() { attrs.push(("aria-describedby", ids(&described))); }
            if let Some(d) = node.description() { attrs.push(("aria-description", d.to_string())); }
            if node.invalid().is_some() { attrs.push(("aria-invalid", "true".into())); }
            if node.is_required() { attrs.push(("aria-required", "true".into())); }
            if node.is_disabled() { attrs.push(("aria-disabled", "true".into())); }
            if node.is_read_only() && kind != Kind::Other { attrs.push(("readonly", String::new())); }
            if let Some(t) = node.toggled() { attrs.push(("aria-checked", match t { accesskit::Toggled::True => "true", accesskit::Toggled::False => "false", accesskit::Toggled::Mixed => "mixed" }.into())); }
            if let Some(x) = node.is_expanded() { attrs.push(("aria-expanded", x.to_string())); }
            if let Some(v) = node.numeric_value() { attrs.push(("aria-valuenow", v.to_string())); }
            if let Some(v) = node.min_numeric_value() { attrs.push(("aria-valuemin", v.to_string())); }
            if let Some(v) = node.max_numeric_value() { attrs.push(("aria-valuemax", v.to_string())); }
            if kind != Kind::Other { if let Some(p) = node.placeholder() { attrs.push(("placeholder", p.to_string())); } }
            if kind == Kind::Other {
                // what it reads: the label, else the value (a static text's words are its value)
                let says = if label.is_empty() { value.clone() } else { label.clone() };
                attrs.push(("text", says));
            }
            let sig = attrs.iter().map(|(k, v)| format!("{k}\u{1}{v}")).collect::<Vec<_>>().join("\u{2}");
            if sig != item.shown {
                for a in ["aria-label", "aria-labelledby", "aria-describedby", "aria-description", "aria-invalid", "aria-required", "aria-disabled", "readonly", "aria-checked", "aria-expanded", "aria-valuenow", "aria-valuemin", "aria-valuemax", "placeholder"] {
                    if !attrs.iter().any(|(k, _)| *k == a) { let _ = el.remove_attribute(a); }
                }
                for (k, v) in &attrs {
                    if *k == "text" { if el.text_content().as_deref() != Some(v) { el.set_text_content(Some(v)); } } else { let _ = el.set_attribute(k, v); }
                }
                if kind != Kind::Other {
                    if let Some(i) = el.dyn_ref::<HtmlInputElement>() { i.set_disabled(node.is_disabled()); }
                    if let Some(t) = el.dyn_ref::<HtmlTextAreaElement>() { t.set_disabled(node.is_disabled()); }
                }
                // one line of words stretched to egui's width, so a selection covers what egui drew
                if words && rect.is_positive() && rect.height() * zoom < 40.0 {
                    let _ = el.style().set_property("transform", "none");
                    let w = el.scroll_width() as f32;
                    if w > 0.0 { let _ = el.style().set_property("transform", &format!("scaleX({})", rect.width() * zoom / w)); }
                }
                item.shown = sig;
            }
            // the field's text: egui's, except while the page is the one editing it (focused and composing, or about
            // to send this same text); a password's AccessKit value is never its text, so it is never written back
            if kind != Kind::Other && node.role() != Role::PasswordInput {
                // (a value typed while the field was held waits until egui has it)
                if self.pending.as_ref().is_some_and(|(p, v)| *p == id && *v == value) { self.pending = None; }
                let waiting = self.pending.as_ref().is_some_and(|(p, _)| *p == id);
                if let Some(now) = text_value(&el) {
                    if now != value && !(is_active && self.composing) && !waiting {
                        let sel = selection(&el);
                        set_text_value(&el, &value);
                        if is_active { if let Some((a, b, back)) = sel { let n = value.encode_utf16().count() as u32; set_selection(&el, a.min(n), b.min(n), back); } }
                        if is_active && self.log_on { let line = format!("egui's text differs, written to the focused field: caret kept {:?} -> {}", sel.map(|s| (s.0, s.1)), caret_of(&el)); self.log(&line); }
                    }
                }
            }
        }

        // egui moved focus to a mirrored field itself (Tab inside egui, a field that asks for focus, Enter going on): the
        // page follows, so typing goes to the right input
        // the on-screen keyboard (or anything else shrinking the visual viewport) covers the focused field: egui scrolls just
        // enough to show it, as a web page does, never to the middle
        fn keep_above_keyboard(&mut self) {
            let Some(id) = self.active else { return };
            let Some(item) = self.items.get(&id) else { return };
            let Some(vv) = web_sys::window().and_then(|w| w.visual_viewport()) else { return };
            // only while a keyboard covers part of the page (the visible part, at its zoom, is shorter than the window):
            // a zoomed-in page is the browser's to pan, as any web page's is
            let inner = web_sys::window().and_then(|w| w.inner_height().ok()).and_then(|h| h.as_f64()).unwrap_or(0.0);
            let keyboard = inner - vv.height() * vv.scale();
            if keyboard < 80.0 { self.lifted = None; return; }
            // once for each field and keyboard, as a browser does when a field takes focus or the keyboard opens: after
            // that the form is the person's to scroll, and the field may go under the keyboard (pinning it there would
            // undo every swipe, and the next tap would land on it)
            let key = (id, keyboard.round() as i64);
            if self.lifted == Some(key) { return; }
            self.lifted = Some(key);
            let r = item.el.get_bounding_client_rect();
            let bottom = (vv.offset_top() + vv.height()) as f32;
            let covered = r.bottom() as f32 + 8.0 - bottom;
            if covered <= 1.0 || r.height() <= 1.0 || covered > bottom { return; }
            let zoom = self.ctx.zoom_factor();
            let c = self.canvas.get_bounding_client_rect();
            let at = Pos2::new((r.left() + r.width() / 2.0 - c.left()) as f32 / zoom, (r.top() - c.top()) as f32 / zoom);
            self.queue.push(Event::PointerMoved(at));
            self.queue.push(Event::MouseWheel { unit: ::egui::MouseWheelUnit::Point, delta: Vec2::new(0.0, -covered / zoom), modifiers: Default::default(), phase: ::egui::TouchPhase::Move, source: ::egui::MouseWheelSource::Unknown });
            self.ctx.request_repaint();
        }

        fn follow_egui_focus(&mut self, ctx: &Context) {
            // a field that has the page's focus keeps egui's too: egui lets a one-line field go on Enter, but a web form's
            // field keeps the keyboard and the typing (Enter still reaches the app)
            let Some(focused) = ctx.memory(|m| m.focused()) else {
                if let Some(active) = self.active { if self.focused_now() { self.queue.push(action(active, Action::Focus, None)); ctx.request_repaint(); } }
                return;
            };
            let id = focused.value();
            let Some(item) = self.items.get(&id) else { return };
            if item.kind == Kind::Other || self.active == Some(id) { return; }
            let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return };
            // the page's focus wins over egui's: a tap's press can reach egui a frame before the browser moves focus (a
            // finger rests ~100 ms on an iPad), so while a mirrored field has the page's focus egui is told that field
            if let Some(active) = self.active {
                if self.touching.start.is_none() && self.items.get(&active).is_some_and(|i| matches!(i.kind, Kind::Line | Kind::Lines)) { self.queue.push(action(active, Action::Focus, None)); ctx.request_repaint(); }
                return;
            }
            // otherwise only when the keyboard is with egui (the canvas or eframe's input)
            let with_egui = doc.active_element().is_some_and(|a| {
                let c: &Element = self.canvas.as_ref();
                a == *c || a.previous_element_sibling().as_ref() == Some(c)
            });
            // a tap on this field's own input: the browser is about to focus it and put the caret where the finger was
            // (iOS moves the focus at the lift, sometimes after egui's frame); a focus from here would be a script's,
            // which leaves WebKit's caret at the start, and the browser's own wouldn't place it again
            if with_egui && self.tapped.is_some_and(|(n, t)| n == id && js_sys::Date::now() - t < 700.0) { ctx.request_repaint(); return; }
            // otherwise (no tap on it: a label, a key in egui) the caret goes to the end, as when a label focuses its field
            if with_egui {
                let el = item.el.clone();
                let _ = focus_without_scroll(&el);
                if let Some(text) = text_value(&el) {
                    let n = text.encode_utf16().count() as u32;
                    set_selection(&el, n, n, false);
                    if self.log_on { self.log(&format!("egui took the focus with no tap on the field -> page focuses {}, caret set: end -> {}", describe(Some(el.clone().into())), caret_of(&el))); }
                }
            }
        }

        // the focused field's caret: after a tap or click egui placed it (from its own text layout) and the input takes
        // it; otherwise the input's selection (arrows, long press, handles, select all) is egui's
        // how wide the page draws a field's text in its font (a hidden span with the fields' font), remembered per field
        fn measure(&mut self, id: u64, text: &str, font: f32) -> f64 {
            let key = (text.to_string(), font.to_bits(), 0.0);
            if let Some(item) = self.items.get(&id) {
                if let Some(m) = &item.measured { if m.0 == key.0 && m.1 == key.1 { return m.2; } }
            }
            if text.is_empty() { return 0.0; }
            let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return 0.0 };
            let span = match doc.get_element_by_id("ao-web-page-measure") {
                Some(e) => e,
                None => {
                    let Ok(e) = doc.create_element("span") else { return 0.0 };
                    e.set_id("ao-web-page-measure");
                    let _ = e.set_attribute("aria-hidden", "true");
                    let _ = e.set_attribute("style", "position:absolute;left:-10000px;top:0;visibility:hidden;white-space:pre;padding:0;margin:0;border:0;letter-spacing:0;font-family:system-ui,sans-serif");
                    if let Some(body) = doc.body() { let _ = body.append_child(&e); }
                    e
                }
            };
            let Ok(span) = span.dyn_into::<HtmlElement>() else { return 0.0 };
            let _ = span.style().set_property("font-size", &format!("{font}px"));
            span.set_text_content(Some(text));
            let w = span.get_bounding_client_rect().width();
            if let Some(item) = self.items.get_mut(&id) { item.measured = Some((key.0, key.1, w)); }
            w
        }

        fn sync_selection(&mut self, ctx: &Context) {
            let Some(id) = self.active else { return };
            if self.composing { return; }
            let Some(item) = self.items.get(&id) else { return };
            let el = item.el.clone();
            let Some(text) = text_value(&el) else { return };
            let egui_id = unsafe { ::egui::Id::from_high_entropy_bits(id) };
            let Some(mut state) = ::egui::text_edit::TextEditState::load(ctx, egui_id) else { return };
            let ours = state.cursor.char_range();
            if self.pull_selection.take() == Some(id) {
                if let Some(r) = ours {
                    let (p, q) = (r.primary.index.0, r.secondary.index.0);
                    let (a, b) = (p.min(q), p.max(q));
                    set_selection(&el, char_to_utf16(&text, a), char_to_utf16(&text, b), p < q);
                }
                return;
            }
            let Some((a, b, back)) = selection(&el) else { return };
            let (a, b) = (utf16_to_char(&text, a), utf16_to_char(&text, b));
            // the page draws the selection; egui keeps only its caret, at the selection's moving end
            let primary = if back { a } else { b };
            let same = ours.is_some_and(|r| r.primary.index.0 == primary && r.secondary.index.0 == primary);
            if !same {
                if self.log_on { let line = format!("egui caret {:?} <- page caret {}", ours.map(|r| r.primary.index.0), primary); self.log(&line); }
                state.cursor.set_char_range(Some(::egui::text::CCursorRange::one(::egui::text::CCursor::new(primary))));
                state.store(ctx, egui_id);
                ctx.request_repaint();
            }
        }
    }

    // a font size whose line fits a one-line text's height (most fonts' line is about 1.2 of their size)
    fn words_font(height: f32) -> f32 { if height < 40.0 { (height / 1.25).max(6.0) } else { 14.0 } }

    fn zoom_by(ctx: &Context, factor: f32) {
        if !factor.is_finite() || factor <= 0.0 { return; }
        let z = (ctx.zoom_factor() * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        if (z - ctx.zoom_factor()).abs() > 1e-4 { ctx.set_zoom_factor(z); }
    }

    // scroll what holds the form (the nearest scrolling box around the canvas, else the page) by CSS pixels
    // a wheel turn from a finger's scroll (Start, Move by delta, End)
    fn wheel(delta: Vec2, phase: ::egui::TouchPhase) -> Event {
        Event::MouseWheel { unit: ::egui::MouseWheelUnit::Point, delta, modifiers: ::egui::Modifiers::NONE, phase, source: ::egui::MouseWheelSource::Unknown }
    }

    fn page_scroll(canvas: &HtmlCanvasElement, by: Vec2) {
        if by.length() == 0.0 { return; }
        let Some(w) = web_sys::window() else { return };
        let mut at = canvas.parent_element();
        while let Some(el) = at {
            let scrolls = w.get_computed_style(&el).ok().flatten().and_then(|st| st.get_property_value("overflow-y").ok()).is_some_and(|o| o == "auto" || o == "scroll");
            if scrolls && el.scroll_height() > el.client_height() { el.scroll_by_with_x_and_y(by.x as f64, by.y as f64); return; }
            at = el.parent_element();
        }
        w.scroll_by_with_x_and_y(by.x as f64, by.y as f64);
    }

    fn focus_without_scroll(el: &HtmlElement) -> Result<(), JsValue> {
        let opts = web_sys::FocusOptions::new();
        opts.set_prevent_scroll(true);
        el.focus_with_options(&opts)
    }

    // which page element a node becomes: a real text field, a readable part, or nothing (structure only)
    fn kind_of(node: &accesskit::Node) -> Option<Kind> {
        match node.role() {
            Role::TextInput | Role::SearchInput | Role::EmailInput | Role::UrlInput | Role::PhoneNumberInput | Role::PasswordInput | Role::NumberInput | Role::DateInput | Role::TimeInput | Role::DateTimeInput => Some(Kind::Line),
            Role::MultilineTextInput => Some(Kind::Lines),
            // a spin button egui draws with a text field (a number field) is typed into
            Role::SpinButton if node.value().is_some() && !node.is_read_only() => Some(Kind::Line),
            Role::Window | Role::GenericContainer | Role::TextRun | Role::Unknown | Role::ScrollView | Role::Pane | Role::Canvas => {
                if node.label().is_some() && node.role() == Role::GenericContainer { Some(Kind::Other) } else { None }
            }
            _ => Some(Kind::Other),
        }
    }

    fn role_name(role: Role) -> &'static str {
        match role {
            Role::Button | Role::DefaultButton => "button",
            Role::CheckBox => "checkbox",
            Role::Switch => "switch",
            Role::RadioButton => "radio",
            Role::ComboBox | Role::EditableComboBox => "combobox",
            Role::ListBox => "listbox",
            Role::ListBoxOption | Role::MenuListOption => "option",
            Role::Slider => "slider",
            Role::SpinButton => "spinbutton",
            Role::Link => "link",
            Role::Heading => "heading",
            Role::Image => "img",
            Role::ProgressIndicator => "progressbar",
            Role::Menu => "menu",
            Role::MenuItem => "menuitem",
            Role::Tab => "tab",
            Role::TabList => "tablist",
            Role::TabPanel => "tabpanel",
            Role::Dialog => "dialog",
            Role::Alert => "alert",
            Role::Group | Role::RadioGroup => "group",
            Role::List => "list",
            Role::ListItem => "listitem",
            Role::Table | Role::Grid => "table",
            Role::Row => "row",
            Role::Cell | Role::GridCell => "cell",
            Role::ColumnHeader => "columnheader",
            Role::Tooltip => "tooltip",
            Role::TextInput | Role::SearchInput | Role::EmailInput | Role::UrlInput | Role::PhoneNumberInput | Role::PasswordInput | Role::NumberInput | Role::DateInput | Role::TimeInput | Role::DateTimeInput | Role::MultilineTextInput => "textbox",
            _ => "text",
        }
    }

    fn make_element(doc: &Document, id: u64, kind: Kind, role: Role) -> Result<HtmlElement, JsValue> {
        let el: HtmlElement = match kind {
            Kind::Line => {
                let i: HtmlInputElement = doc.create_element("input")?.dyn_into()?;
                i.set_type(match role { Role::PasswordInput => "password", Role::EmailInput => "email", Role::UrlInput => "url", Role::PhoneNumberInput => "tel", Role::SearchInput => "search", _ => "text" });
                match role {
                    Role::EmailInput | Role::UrlInput => { i.set_attribute("autocapitalize", "off")?; i.set_attribute("autocorrect", "off")?; i.set_attribute("spellcheck", "false")?; }
                    Role::NumberInput | Role::SpinButton => i.set_attribute("inputmode", "decimal")?,
                    Role::PhoneNumberInput => i.set_attribute("inputmode", "tel")?,
                    _ => {}
                }
                i.dyn_into()?
            }
            Kind::Lines => doc.create_element("textarea")?.dyn_into()?,
            Kind::Other => {
                let name = role_name(role);
                let clickable = clickable(name);
                let el: HtmlElement = doc.create_element(if clickable { "button" } else { "span" })?.dyn_into()?;
                if clickable { el.set_attribute("type", "button")?; }
                if name != "text" && name != "button" { el.set_attribute("role", name)?; }
                if name == "heading" { el.set_attribute("aria-level", "2")?; }
                if name == "slider" || name == "spinbutton" { el.set_tab_index(0); }
                el
            }
        };
        el.set_attribute(MARK, &id.to_string())?;
        el.set_attribute("data-role", role_name(role))?;
        el.set_id(&format!("ao-n-{id}"));
        Ok(el)
    }
}
