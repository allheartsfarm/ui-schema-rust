// The rendered host tree (adapters/react.rs) drawn with egui (crate feature "ui-egui"; written with --ui egui): the
// HTML tags a UI Schema component renders become egui widgets, and a widget's change or click calls the element's own
// handler with an event shaped as the DOM's (target.value, target.checked), so the component's state changes and the
// next frame renders it again. Drawing is immediate: every frame renders the root and draws what it gives.
// The ao-* tags are the form parts a design system's components become (adapters/mui.rs answers Material UI's with
// them): a labelled field (ao-field, ao-label, ao-helper) with its required mark, error colour and what a screen reader
// hears; a checkbox, switch or radio with its label (ao-check, ao-control-label); a select over raw values (ao-select,
// ao-option); text in a type scale (ao-text); icons, tooltips, chips, alerts, sliders and collapsing parts.
// accessibility(): the AccessKit tree egui builds for a frame, as [role, text] rows, to hold the drawing to the DOM's.
use crate::adapters::design as material;
use crate::adapters::react::{render_mounted, Leaves, Node};
use crate::rt::*;
use egui::{Color32, Response, RichText};

// the tables being drawn (innermost last): each column's width this frame, the width its cells asked for (their content
// laid out on one line, read next frame), and the column the next cell of the current row starts at
struct TableAt { widths: Vec<f32>, want: Vec<f32>, col: usize, small: bool }
thread_local! { static TABLES: std::cell::RefCell<Vec<TableAt>> = const { std::cell::RefCell::new(Vec::new()) }; }
// CSS's automatic table layout, as browsers do it: each column as wide as its widest cell's content, the room left
// shared out in proportion to those widths (or, when they pass the room, each cut back in proportion)
fn table_widths(want: &[f32], n: usize, room: f32) -> Vec<f32> {
    let sum: f32 = want.iter().sum();
    if want.len() != n || sum <= 0.0 { return vec![room / n as f32; n]; }
    want.iter().map(|w| if sum <= room { w + (room - sum) * w / sum } else { w * room / sum }).collect()
}
// how many columns a table has: its widest row, counting colSpan (rows inside a nested table don't count)
fn table_columns(nodes: &[Node]) -> usize {
    let mut most = 0;
    for n in nodes {
        let Node::Tag { tag, kids, .. } = n else { continue };
        match tag.as_str() {
            "table" => {}
            "tr" => most = most.max(kids.iter().map(|c| match c {
                Node::Tag { tag, props, .. } if tag == "td" || tag == "th" => match prop(props, "colSpan").or(prop(props, "colspan")) { Some(V::Num(x)) if *x >= 1.0 => *x as usize, Some(V::Str(x)) => x.parse().unwrap_or(1), _ => 1 },
                _ => 0,
            }).sum()),
            _ => most = most.max(table_columns(kids)),
        }
    }
    most
}
thread_local! { static GRID_DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
const INLINE: &[&str] = &["button", "span", "a", "ao-icon", "b", "i", "em", "strong", "small", "code"];
const BLOCK: &[&str] = &["div", "section", "article", "form", "fieldset", "ul", "ol", "main", "header", "footer", "nav", "aside", "table", "tbody", "thead", "tfoot", "dialog"];
pub(crate) fn prop<'a>(props: &'a [(String, V)], k: &str) -> Option<&'a V> { props.iter().find(|(x, _)| x == k).map(|(_, v)| v) }
pub(crate) fn flag(props: &[(String, V)], k: &str) -> bool { prop(props, k).map(truthy).unwrap_or(false) }
pub(crate) fn text(props: &[(String, V)], k: &str) -> String { match prop(props, k) { None | Some(V::Undef) | Some(V::Null) => String::new(), Some(v) => to_str(v).unwrap_or_default() } }
// the text a person reads in these nodes (an icon's glyph is drawn, never read)
// (a tooltip's text is shown only while hovered: not part of what it wraps)
fn collect_text(nodes: &[Node], visible_only: bool, out: &mut String) {
    for node in nodes {
        match node {
            Node::Text(t) => out.push_str(t),
            Node::Tag { tag, props, kids } => {
                if tag != "ao-icon" && tag != "ao-tip" && !(visible_only && visually_hidden(props)) {
                    collect_text(kids, visible_only, out);
                }
            }
        }
    }
}
pub(crate) fn text_of(nodes: &[Node]) -> String {
    let mut out = String::new();
    collect_text(nodes, false, &mut out);
    out
}
pub(crate) fn visible_text_of(nodes: &[Node]) -> String {
    let mut out = String::new();
    collect_text(nodes, true, &mut out);
    out
}
pub(crate) fn glyphs_of(nodes: &[Node]) -> String { nodes.iter().map(|n| match n { Node::Tag { tag, props, .. } if tag == "ao-icon" => text(props, "glyph"), Node::Tag { kids, .. } => glyphs_of(kids), _ => String::new() }).collect() }
pub(crate) fn tag_is(n: &Node, t: &str) -> bool { matches!(n, Node::Tag { tag, .. } if tag == t) }
pub(crate) fn find<'a>(nodes: &'a [Node], t: &str) -> Option<&'a Node> { for n in nodes { if tag_is(n, t) { return Some(n); } if let Node::Tag { kids, .. } = n { if let Some(f) = find(kids, t) { return Some(f); } } } None }
pub(crate) fn all<'a>(nodes: &'a [Node], t: &str, out: &mut Vec<&'a Node>) { for n in nodes { if tag_is(n, t) { out.push(n); } else if let Node::Tag { kids, .. } = n { all(kids, t, out); } } }
pub(crate) fn event(target: Vec<(&str, V)>) -> V { let t = obj(target); obj(vec![("target", t.clone()), ("currentTarget", t), ("preventDefault", native(|_| Ok(V::Undef))), ("stopPropagation", native(|_| Ok(V::Undef)))]) }
// a form control's event target: what it says plus its name and a validity that holds (egui only makes valid input)
pub(crate) fn control_event(props: &[(String, V)], mut target: Vec<(&str, V)>) -> V {
    target.push(("name", prop(props, "name").cloned().unwrap_or(V::Undef)));
    target.push(("validity", obj(vec![("valid", V::Bool(true)), ("badInput", V::Bool(false))])));
    event(target)
}
// raise an event on the part being drawn (adapters/events.rs): capture, target and bubble phases over the drawn path,
// stopPropagation and preventDefault as the browser has them; answers whether a handler prevented the default
pub(crate) fn fire(props: &[(String, V)], name: &str, ev: V) -> Result<(), V> { fire_prevented(props, name, ev).map(|_| ()) }
pub(crate) fn fire_prevented(props: &[(String, V)], name: &str, ev: V) -> Result<bool, V> {
    if name == "onClick" { crate::adapters::events::clicked(); }
    if !crate::adapters::events::listening(name) && prop(props, name).is_none() && prop(props, &format!("{name}Capture")).is_none() { return Ok(false); }
    crate::adapters::events::dispatch(props, name, ev)
}
// two values a select compares as Material UI does (String(a) === String(b) for primitives)
pub(crate) fn same_option(a: &V, b: &V) -> bool { match (a, b) { (V::Obj(_) | V::Arr(_), _) | (_, V::Obj(_) | V::Arr(_)) => same_value(a, b), _ => to_str(a).ok() == to_str(b).ok() } }
// text a screen reader alone reads (Material UI's visuallyHidden style): in the tree, never drawn
// text runs as the browser shows them: a <br> is a line break, a visually hidden part shows nothing
// (a block element, a <div> in a cell, starts and ends its own line, as CSS's block layout puts it)
fn flow_text(nodes: &[Node]) -> String {
    fn runs(nodes: &[Node]) -> String {
        nodes.iter().map(|n| match n { Node::Text(t) => t.to_string(), Node::Tag { tag, .. } if tag == "br" => "\n".into(), Node::Tag { props, .. } if visually_hidden(props) => String::new(), Node::Tag { tag, kids, .. } if BLOCK.contains(&tag.as_str()) => format!("\u{1}{}\u{1}", runs(kids)), Node::Tag { kids, .. } => runs(kids) }).collect()
    }
    // a block's edges are one break however many meet (and none at the start or end of the text)
    let mut out = String::new();
    let mut pending = false;
    for c in runs(nodes).chars() {
        if c == '\u{1}' { pending = true; continue; }
        if pending && !out.is_empty() && !out.ends_with('\n') { out.push('\n'); }
        pending = false;
        // (white space at a line's start collapses, as CSS's does)
        if c == ' ' && (out.is_empty() || out.ends_with('\n')) { continue; }
        out.push(c);
    }
    out
}
// a part with style float: right, or holding one
fn floats_right(n: &Node) -> bool {
    match n { Node::Tag { props, kids, .. } => matches!(prop(props, "style").map(|st| property(st, &s("float"))), Some(Ok(V::Str(f))) if &*f == "right") || kids.iter().any(floats_right), _ => false }
}
// a CSS length in px ("6px", "2rem" at 16px, a bare number)
pub(crate) fn css_len(x: &str) -> Option<f32> {
    let x = x.trim();
    if let Some(r) = x.strip_suffix("rem") { return r.trim().parse::<f32>().ok().map(|v| v * 16.0); }
    x.trim_end_matches("px").trim().parse().ok()
}
// a style's top and bottom margin (margin shorthand of 1-4 parts, then marginTop / marginBottom), in px
pub(crate) fn css_block_margins(style: &V) -> (f32, f32) {
    let len = |v: Result<V, V>| match v { Ok(V::Num(x)) => Some(x as f32), Ok(V::Str(x)) => css_len(&x), _ => None };
    let (mut t, mut b) = (0.0, 0.0);
    if let Ok(V::Str(m)) = property(style, &s("margin")) {
        let parts: Vec<f32> = m.split_whitespace().map(|p| if p == "auto" { 0.0 } else { css_len(p).unwrap_or(0.0) }).collect();
        match parts.len() { 1 => { t = parts[0]; b = parts[0]; } 2 | 3 => { t = parts[0]; b = *parts.get(2).unwrap_or(&parts[0]); } 4 => { t = parts[0]; b = parts[2]; } _ => {} }
    } else if let Ok(V::Num(m)) = property(style, &s("margin")) { t = m as f32; b = m as f32; }
    if let Some(x) = len(property(style, &s("marginTop"))) { t = x; }
    if let Some(x) = len(property(style, &s("marginBottom"))) { b = x; }
    (t, b)
}
pub(crate) fn visually_hidden(props: &[(String, V)]) -> bool { prop(props, "style").map(|st| matches!(property(st, &s("clip")), Ok(V::Str(c)) if c.replace(' ', "") == "rect(0000)")).unwrap_or(false) }

// a number field (input type="number") is a spin button to a screen reader: its text, the number it holds, the bounds
// its min and max give
pub(crate) fn number_field(ui: &egui::Ui, id: egui::Id, input: &[(String, V)], shown: &str) {
    let bound = |k: &str| prop(input, k).and_then(|v| to_num(v).ok()).filter(|x| x.is_finite());
    let (min, max, value) = (bound("min"), bound("max"), shown.trim().parse::<f64>().ok().filter(|x| x.is_finite()));
    ui.ctx().accesskit_node_builder(id, |n| {
        n.set_role(egui::accesskit::Role::SpinButton);
        if let Some(x) = value { n.set_numeric_value(x); } else { n.clear_numeric_value(); }
        if let Some(x) = min { n.set_min_numeric_value(x); }
        if let Some(x) = max { n.set_max_numeric_value(x); }
    });
}
// ---- from the egui field helpers (commit babdd33f): required mark, what a
// field announces, Material UI's palette and type scale. Copied, not depended on. ----------
pub(crate) fn required_mark(label: &str, required: bool) -> String { if required { format!("{label}\u{2009}*") } else { label.to_owned() } }
thread_local! {
    // the character counters of this frame's fields, by widget: what a field says after its supporting text
    static COUNTERS: std::cell::RefCell<std::collections::HashMap<egui::Id, String>> = Default::default();
}
// a control's character counter ("3 / 5"): its description now, and after any helper or error text a field gives it
pub(crate) fn note_counter(ui: &egui::Ui, id: egui::Id, counter: String) {
    ui.ctx().accesskit_node_builder(id, |n| n.set_description(counter.clone()));
    COUNTERS.with(|c| c.borrow_mut().insert(id, counter));
}
pub(crate) fn announce_field(ui: &egui::Ui, response: &Response, required: bool, error: Option<&str>, helper: Option<&str>, error_widget: Option<egui::Id>) {
    let counter = COUNTERS.with(|c| c.borrow().get(&response.id).cloned());
    let said = |t: Option<&str>| match (t.filter(|t| !t.is_empty()), counter.as_deref()) { (Some(t), Some(c)) => Some(format!("{t} {c}")), (Some(t), None) => Some(t.to_owned()), (None, c) => c.map(str::to_owned) };
    let (error, helper) = (error.map(|e| said(Some(e)).unwrap_or_default()), said(helper));
    let (error, helper) = (error.as_deref(), helper.as_deref());
    ui.ctx().accesskit_node_builder(response.id, |node| {
        if required { node.set_required(); } else { node.clear_required(); }
        match error {
            Some(error) => {
                node.set_invalid(egui::accesskit::Invalid::True);
                node.set_description(error.to_owned());
                if let Some(w) = error_widget { node.set_error_message(w.accesskit_id()); node.push_described_by(w.accesskit_id()); }
            }
            None => { node.clear_invalid(); node.clear_error_message(); match helper { Some(h) => node.set_description(h.to_owned()), None => node.clear_description() } }
        }
    });
}
// a Material UI palette name as the colour both sides paint it: the theme's Material 3 role where one stands for it
// (material::look_theme, the JavaScript design's CSS variables), else the token set's own colour
// every colour role the frame was painted with, as #rrggbbaa (the token check compares it with the CSS variables the
// JavaScript page resolves)
fn theme_roles(ctx: &egui::Context) -> V { obj(material::theme_roles(ctx).iter().map(|(k, v)| (*k, s(v))).collect()) }
// a Material UI palette name as the colour both sides paint it: the design's colour role where one stands for it
// (material::role_color, the JavaScript design's CSS variables), else the token set's own colour
pub(crate) fn palette_color(name: &str) -> Option<Color32> {
    if let Some(c) = material::role_color(name) { return Some(c); }
    let rgb = |r, g, b| Some(Color32::from_rgb(r, g, b));
    match name {
        "primary" | "primary.main" => rgb(0x19, 0x76, 0xd2), "secondary" | "secondary.main" => rgb(0x9c, 0x27, 0xb0),
        "error" | "error.main" => rgb(0xd3, 0x2f, 0x2f), "warning" | "warning.main" => rgb(0xed, 0x6c, 0x02),
        "info" | "info.main" => rgb(0x02, 0x88, 0xd1), "success" | "success.main" => rgb(0x2e, 0x7d, 0x32),
        "text.primary" | "textPrimary" => Some(Color32::from_black_alpha(222)), "text.secondary" | "textSecondary" => Some(Color32::from_black_alpha(153)), "text.disabled" => Some(Color32::from_black_alpha(97)),
        _ => None,
    }
}
// Material UI's Typography variants (size in px, weight); the text keeps its letters (a CSS uppercase is a look the
// DOM's text doesn't carry, so egui's accessible text doesn't either)
fn typography(variant: &str, t: &str) -> RichText {
    let (rem, weight) = match variant { "h1" => (6.0, 300), "h2" => (3.75, 300), "h3" => (3.0, 400), "h4" => (2.125, 400), "h5" => (1.5, 400), "h6" => (1.25, 500),
        "subtitle1" => (1.0, 400), "subtitle2" => (0.875, 500), "body2" => (0.875, 400), "caption" => (0.75, 400), "button" => (0.875, 500), "overline" => (0.75, 400), _ => (1.0, 400) };
    let rt = RichText::new(t).size(rem * 16.0);
    if weight >= 500 { rt.strong() } else { rt }
}
// the line a Typography variant takes, in px (Material UI's lineHeight times its size): CSS gives a line its full
// height, egui a label only its glyphs' height
fn typography_line(variant: &str) -> (f32, f32) {
    let (rem, lh) = match variant { "h1" => (6.0, 1.167), "h2" => (3.75, 1.2), "h3" => (3.0, 1.167), "h4" => (2.125, 1.235), "h5" => (1.5, 1.334), "h6" => (1.25, 1.6),
        "subtitle1" => (1.0, 1.75), "subtitle2" => (0.875, 1.57), "body2" => (0.875, 1.43), "caption" => (0.75, 1.66), "button" => (0.875, 1.75), "overline" => (0.75, 2.66), _ => (1.0, 1.5) };
    (rem * 16.0, rem * 16.0 * lh)
}
// ----------------------------------------------------------------------------------------------------------------------

// One mounted tree per thread, matching react::SLOTS. Use an Rc so user
// handlers can invalidate the snapshot without borrowing TREE during a draw.
type HostTree = std::rc::Rc<Vec<Node>>;
struct Mounted {
    root: V,
    version: u64,
    nodes: HostTree,
    leaves: Leaves,
    labels: std::cell::OnceCell<LabelIndex>,
}
thread_local! {
    static TREE: std::cell::RefCell<Option<Mounted>> = const { std::cell::RefCell::new(None) };
}

/// where a portal's children draw: the page layer (or any host owning containers) answers Some for a container it
/// owns, drawing the children into that container's box in its paint order and clip; None draws them in place
pub type PortalHost = fn(&mut egui::Ui, &V, &[Node]) -> Option<Result<Option<Response>, V>>;
thread_local! { static PORTAL_HOST: std::cell::Cell<Option<PortalHost>> = const { std::cell::Cell::new(None) }; }
pub fn set_portal_host(host: Option<PortalHost>) { PORTAL_HOST.with(|h| h.set(host)); }
pub fn reset_tree() { TREE.with(|t| { t.take(); }); }
/// one tree's drawn host tree, parked while another tree is drawn (react::enter_root)
#[derive(Default)]
pub(crate) struct MountPart(Option<Mounted>);
pub(crate) fn exchange_mount(m: &mut MountPart) { TREE.with(|t| std::mem::swap(&mut *t.borrow_mut(), &mut m.0)); }

fn host_tree(root: &V) -> Result<HostTree, V> {
    let version = super::dnd::version();
    let (new_root, changed) = TREE.with(|t| t.borrow().as_ref()
        .map_or((true, true), |m| (!same_value(root, &m.root), m.version != version)));
    let phase = super::interaction::p_renderPhase(&[], &[
        V::Bool(new_root), V::Bool(super::react::dirty()), V::Bool(changed)
    ])?;
    match to_str(&phase)?.as_str() {
        "render" => {
            let mut labels = Default::default();
            let prior = TREE.with(|t| t.take()).filter(|_| !new_root && !changed)
                .map(|m| { labels = m.labels; (m.nodes, m.leaves) });
            let (nodes, leaves, keep_labels) = render_mounted(root, prior)?;
            if !keep_labels { labels = Default::default(); }
            let nodes = HostTree::new(nodes);
            TREE.with(|t| *t.borrow_mut() = Some(Mounted {
                root: root.clone(), version, leaves, nodes: nodes.clone(), labels,
            }));
            Ok(nodes)
        }
        "reuse" => TREE.with(|t| t.borrow().as_ref().map(|m| m.nodes.clone()))
            .ok_or_else(|| type_error("Cannot reuse an unmounted tree")),
        _ => Err(type_error("Unknown BPMN render phase")),
    }
}

/// Paint every egui frame. Use react::invalidate after external in-place changes.
pub fn draw(ui: &mut egui::Ui, root: &V) -> Result<(), V> {
    // fonts just installed count from the next pass: rerun this one at once, drawing nothing (see material::setup)
    if material::setup(ui.ctx()) { ui.ctx().request_discard("look fonts installed"); if ui.ctx().will_discard() { return Ok(()); } }
    // this root's own state (hooks, host tree, handlers): several roots can be drawn in one frame
    super::react::enter_root(super::react::root_key(root));
    // a browser page gets real text fields, words and roles over the canvas (web_page.rs; once per page)
    super::web_page::install(ui.ctx());
    // state cells render into this context's Memory (state_egui.rs)
    super::state_egui::attach(ui.ctx());
    ReaderPace::install(ui.ctx());
    // the timers JavaScript set that are due (bridge.rs runs them when no JavaScript host does), and a repaint when the
    // next comes due; a timer's state change is drawn this frame
    let (ran, next) = crate::bridge::run_due_timers()?;
    // a timer may change what the tree shows without a setter (a debounced store write): render it again
    if ran { super::react::invalidate(); ui.ctx().request_repaint(); } else if let Some(wait) = next { ui.ctx().request_repaint_after(std::time::Duration::from_millis(wait as u64)); }
    let rendered = TREE.with(|t| t.borrow().as_ref().map(|m| m.nodes.clone()));
    let nodes = host_tree(root)?;
    // what the screen reader reads may have changed (a render, a timer): a held-back update isn't held any longer
    if ran || rendered.is_none_or(|r| !std::rc::Rc::ptr_eq(&r, &nodes)) { ReaderPace::changed(ui.ctx()); }
    COUNTERS.with(|c| c.borrow_mut().clear());
    crate::adapters::dnd_egui::frame_start();
    crate::adapters::events::frame_start();
    // what the pointer and keys did to drag and drop this frame (adapters/dnd_egui.rs); the next frame draws it
    let result = draw_nodes(ui, &nodes).and_then(|_| crate::adapters::dnd_egui::frame_end(ui));
    match result {
        Ok(changed) => {
            let moved = TREE.with(|t| t.borrow().as_ref().map_or(true, |m| m.version != crate::adapters::dnd::version()));
            let again = changed || moved || crate::adapters::react::dirty();
            if again { ui.ctx().request_repaint(); }
            // the host's idle moment for the runtime's full cycle collection (rt::collect_when_idle; young collections run
            // as values are written, and a full one that waits too long runs at the runtime's own limit): a frame with no
            // input that changed nothing, QUIET_FOR after the last frame that had input or changed something. A frame
            // with no input can still be part of a keystroke (the render its change asked for, an effect's render after
            // it) or come between two keystrokes, so typing, clicks and drags never pay for it; a frame is asked for when
            // the idle moment comes
            const QUIET_FOR: f64 = 0.25;
            thread_local! { static BUSY_AT: std::cell::Cell<f64> = const { std::cell::Cell::new(f64::NEG_INFINITY) }; }
            let (now, input) = ui.ctx().input(|i| (i.time, !i.events.is_empty() || i.pointer.any_down()));
            if again || input { BUSY_AT.with(|b| b.set(now)); }
            if crate::rt::gc_full_due() {
                let left = BUSY_AT.with(|b| b.get()) + QUIET_FOR - now;
                if !again && !input && left <= 0.0 { crate::rt::collect_when_idle(); }
                else { ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(left.clamp(0.0, QUIET_FOR))); }
            }
            Ok(())
        }
        Err(e) => { reset_tree(); Err(e) }
    }
}
// Screen-reader updates while a wheel scrolls (an egui plugin `draw` adds once). egui builds the whole accessibility
// tree every pass and sends it whole, and a scroll moves every node's bounds, so in a long form each scroll frame pays
// for the whole tree (and the platform for reading it again). A pass whose input is only wheel turns and pointer moves,
// or none at all while a scroll is still moving (less than QUIET since the last held pass: egui's smooth scrolling),
// builds no tree (AccessKit off for that pass) and sends none: the screen reader keeps the last whole tree. Whole trees
// only, never part of one: a pass sends the whole tree or nothing. The whole tree is sent by the first pass after the
// scroll stops (asked for QUIET later), and at least every MOST while it goes on.
// Never held: the first tree after AccessKit comes on, any other input (keys, text, clicks, touches, focus, paste, and
// the screen reader's own requests, such as scrolling a node into view or focusing it), so focus and typing reach the
// screen reader the same pass; and a held pass that changed what is shown (a render, a timer) or moved the focus is
// followed at once by a whole tree. Text and value changes come from input or a render, menus and alerts from a render.
// Off with `reader_pace(ctx, false)`. A screen reader turned off in the middle of a held scroll leaves AccessKit on
// (egui says nothing about it to a plugin), costing time but changing nothing it reads.
#[derive(Default)]
pub struct ReaderPace { off: bool, on: bool, holding: bool, force: bool, held_at: f64, first_held: Option<f64>, focus: Option<egui::Id>, viewport: egui::ViewportId }
impl ReaderPace {
    const QUIET: f64 = 0.15;
    const MOST: f64 = 1.0;
    fn install(ctx: &egui::Context) { if ctx.plugin_opt::<ReaderPace>().is_none() { ctx.add_plugin(ReaderPace::default()); } }
    fn changed(ctx: &egui::Context) { ctx.with_plugin::<ReaderPace, _>(|p| p.force = true); }
    #[cfg(test)]
    fn held(ctx: &egui::Context) -> bool { ctx.with_plugin::<ReaderPace, _>(|p| p.holding).unwrap_or(false) }
}
/// Hold back screen-reader updates while a wheel scrolls (on by default once a form is drawn; see ReaderPace).
pub fn reader_pace(ctx: &egui::Context, on: bool) { ReaderPace::install(ctx); ctx.with_plugin::<ReaderPace, _>(|p| p.off = !on); }
impl egui::Plugin for ReaderPace {
    fn debug_name(&self) -> &'static str { "reader pace" }
    fn input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        self.holding = false;
        let now = input.time.unwrap_or_else(|| ctx.input(|i| i.time + i.predicted_dt as f64));
        let wheel = input.events.iter().any(|e| matches!(e, egui::Event::MouseWheel { .. }));
        let only_scroll = input.events.iter().all(|e| matches!(e, egui::Event::MouseWheel { .. } | egui::Event::PointerMoved(_) | egui::Event::MouseMoved(_)));
        let moving = self.first_held.is_some() && now - self.held_at < Self::QUIET;
        let hold = !self.off && self.on && !self.force && only_scroll && (wheel || moving)
            && self.first_held.is_none_or(|t| now - t < Self::MOST);
        self.force = false;
        if hold {
            self.holding = true; self.held_at = now; self.first_held.get_or_insert(now); self.viewport = input.viewport_id;
            self.focus = ctx.memory(|m| m.focused());
            ctx.disable_accesskit();
        } else {
            self.first_held = None;
        }
    }
    fn output_hook(&mut self, ctx: &egui::Context, out: &mut egui::FullOutput) {
        if !self.holding { self.on = out.platform_output.accesskit_update.is_some(); return; }
        ctx.enable_accesskit();
        if ctx.memory(|m| m.focused()) != self.focus { self.force = true; }
        // the pass that sends the whole tree: at once after a change, else once the scroll has been still for QUIET
        let wait = std::time::Duration::from_secs_f64(if self.force { 0.0 } else { Self::QUIET + 0.001 });
        if let Some(v) = out.viewport_output.get_mut(&self.viewport) { v.repaint_delay = v.repaint_delay.min(wait); }
    }
}
// Index once on the first ID reference. Paths belong to this immutable snapshot.
// Only extract text for referenced IDs (a container can span the whole form).
struct Label {
    path: Vec<usize>,
    name: std::cell::OnceCell<String>,
}
type LabelIndex = crate::adapters::reads::FxMap<String, Label>;

fn index_labels(nodes: &[Node], path: &mut Vec<usize>, index: &mut LabelIndex) {
    for (i, node) in nodes.iter().enumerate() {
        if let Node::Tag { props, kids, .. } = node {
            path.push(i);
            let id = text(props, "id");
            if !id.is_empty() {
                // The first match in document order wins, including nested duplicates.
                index.entry(id).or_insert_with(|| Label { path: path.clone(), name: Default::default() });
            }
            index_labels(kids, path, index);
            path.pop();
        }
    }
}

impl Label {
    fn resolve(&self, nodes: &[Node]) -> &str {
        self.name.get_or_init(|| {
            let mut level = nodes;
            let (&last, parents) = self.path.split_last().expect("indexed node");
            for &i in parents {
                let Node::Tag { kids, .. } = &level[i] else { unreachable!() };
                level = kids;
            }
            text_of(std::slice::from_ref(&level[last]))
        })
    }
}

/// Resolve aria-labelledby in token order, falling back to aria-label.
pub(crate) fn labelled_name(props: &[(String, V)]) -> String {
    let ids = text(props, "aria-labelledby");
    if ids.trim().is_empty() { return text(props, "aria-label"); }
    let by = TREE.with(|t| {
        let tree = t.borrow();
        let Some(m) = tree.as_ref() else { return String::new() };
        let index = m.labels.get_or_init(|| {
            let mut index = LabelIndex::default();
            index_labels(&m.nodes, &mut Vec::new(), &mut index);
            index
        });
        let mut name = String::new();
        let mut first = true;
        for label in ids.split_whitespace().filter_map(|id| index.get(id)) {
            if !first { name.push(' '); }
            first = false;
            name.push_str(label.resolve(&m.nodes));
        }
        name
    });
    if by.trim().is_empty() { text(props, "aria-label") } else { by }
}
/// a slider thumb to a screen reader: its name, number, the bounds it moves in and the value as text
pub(crate) fn announce_range(ui: &egui::Ui, id: egui::Id, name: &str, value: f64, bounds: (f64, f64), said: &str) {
    let (name, said) = (name.to_owned(), said.to_owned());
    ui.ctx().accesskit_node_builder(id, |n| {
        n.set_role(egui::accesskit::Role::Slider);
        if name.is_empty() { n.clear_label(); } else { n.set_label(name); }
        n.set_numeric_value(value); n.set_min_numeric_value(bounds.0); n.set_max_numeric_value(bounds.1); n.set_value(said);
    });
}
/// a slider's thumbs: its value's numbers (one, or one per thumb of a range), what each says (aria-valuetext) and the
/// change of thumb `i` to `x` as the new value (a range's numbers kept in order, as Material UI keeps them)
pub(crate) fn slider_thumbs(props: &[(String, V)]) -> (Vec<f64>, Vec<String>, bool) {
    let num = |v: &V| match v { V::Num(x) => *x, _ => 0.0 };
    let (values, many) = match prop(props, "value") { Some(V::Arr(xs)) => (xs.borrow().iter().map(num).collect::<Vec<_>>(), true), Some(v) => (vec![num(v)], false), None => (vec![0.0], false) };
    let said = match prop(props, "aria-valuetext") { Some(V::Arr(xs)) => xs.borrow().iter().map(|x| to_str(x).unwrap_or_default()).collect(), Some(V::Undef) | Some(V::Null) | None => vec![], Some(x) => vec![to_str(x).unwrap_or_default()] };
    let said = values.iter().enumerate().map(|(i, x)| said.get(i).cloned().filter(|t| !t.is_empty()).unwrap_or_else(|| to_str(&n(*x)).unwrap_or_default())).collect();
    (values, said, many)
}
pub(crate) fn slider_change(props: &[(String, V)], values: &[f64], many: bool, i: usize, x: f64) -> Result<(), V> {
    let next = if many { let mut xs = values.to_vec(); xs[i] = x; xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)); arr(xs.into_iter().map(n).collect()) } else { n(x) };
    fire(props, "onChange", control_event(props, vec![("value", next)]))
}
// Only rows with predictable layout and at most one focus target are eligible.
// Hash the primitive props that affect geometry. Never cache handlers or values.
fn row_key(nd: &Node) -> Option<egui::Id> {
    let Node::Tag { tag, props, kids } = nd else { return None };
    if !matches!(tag.as_str(), "input" | "span" | "ao-field" | "ao-label" | "ao-helper") { return None; }
    let mut key = egui::Id::unique(tag);
    for (name, value) in props {
        match name.as_str() {
            "ref" | "style" | "data-draw" | "component" => return None,
            "type" | "value" | "placeholder" | "aria-label" | "required" | "disabled" | "readOnly" | "checked" => {
                key = match value {
                    V::Str(s) => key.with((name, 0, s.as_ref())),
                    V::Num(n) => key.with((name, 1, n.to_bits())),
                    V::Bool(b) => key.with((name, 2, b)),
                    V::Null | V::Undef => key.with((name, 3)),
                    _ => return None,
                };
            }
            _ => {}
        }
    }
    if tag == "ao-field" {
        let mut inputs = 0;
        for kid in kids {
            if tag_is(kid, "input") { inputs += 1; }
            else if !tag_is(kid, "ao-label") && !tag_is(kid, "ao-helper") { return None; }
            key = key.with(row_key(kid)?);
        }
        if inputs != 1 { return None; }
    } else {
        for kid in kids {
            let Node::Text(t) = kid else { return None };
            key = key.with(t);
        }
    }
    Some(key)
}

#[derive(Clone)]
struct RowMeasure {
    key: egui::Id,
    size: egui::Vec2,
    control: Option<egui::Id>,
    // the row's accessibility subtree when last drawn (a screen reader is on): put back when the row is skipped
    ak: Option<std::sync::Arc<AkRow>>,
}

// A drawn row's AccessKit nodes, its own Ui's node first, each after its parent, and where the row stood. egui builds the
// accessibility tree each pass from the widgets drawn in it, so a row that isn't drawn would vanish for a screen reader;
// a skipped row adds these back, moved to where the row stands now.
// `made`: the row's parent Ui's id and next auto id when the row was drawn: while they are the same, the row's own Ui would
// get the same id again, so a skipped row can hang its nodes on the parent's node without making its Ui again
struct AkRow { at: egui::Pos2, made: (egui::Id, egui::Id), nodes: Vec<(egui::Id, egui::accesskit::Node)>, ids: Vec<egui::accesskit::NodeId> }

/// accesskit::NodeId -> egui::Id. egui names a node by its Id's number and offers no way back except its serde form
/// (`Id(NonZeroU64)`, written as that number); answers None when the number doesn't give back the same node.
/// The test `accesskit_node_ids_go_back_to_egui_ids` fails if an egui version changes this.
pub(crate) fn id_of_node(n: egui::accesskit::NodeId) -> Option<egui::Id> {
    struct Num(u64);
    impl<'de> serde::Deserializer<'de> for Num {
        type Error = serde::de::value::Error;
        fn deserialize_any<W: serde::de::Visitor<'de>>(self, w: W) -> Result<W::Value, Self::Error> { w.visit_u64(self.0) }
        fn deserialize_newtype_struct<W: serde::de::Visitor<'de>>(self, _: &'static str, w: W) -> Result<W::Value, Self::Error> { w.visit_newtype_struct(self) }
        serde::forward_to_deserialize_any! { bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit unit_struct seq tuple tuple_struct map struct enum identifier ignored_any }
    }
    let id: egui::Id = serde::Deserialize::deserialize(Num(n.0)).ok()?;
    (id.accesskit_id() == n).then_some(id)
}

impl AkRow {
    // the subtree under `top` as this pass built it, as a screen reader reads it (None: a node egui can't name again, or
    // no screen reader). Plain containers (see plain_container; egui makes one for every nested Ui) are left out and their
    // children take their place, in order: every AccessKit platform adapter reads the tree through AccessKit's common
    // filter, which passes over such a node and reads its children in its place, so names, roles, states and reading
    // order stay the same with about a quarter of the nodes to copy each pass. The row's own node (its parent names it)
    // is kept.
    fn capture(ctx: &egui::Context, top: egui::Id, at: egui::Pos2, made: (egui::Id, egui::Id)) -> Option<AkRow> {
        if !ctx.has_accesskit_node(top) { return None; }
        let mut row = AkRow { at, made, nodes: vec![], ids: vec![top.accesskit_id()] };
        let node = ctx.accesskit_node_builder(top, |n| n.clone())?;
        row.keep(ctx, top, node)?;
        Some(row)
    }
    // adds `node` and, after it, the nodes kept under it; its children become the nodes kept under it
    fn keep(&mut self, ctx: &egui::Context, id: egui::Id, mut node: egui::accesskit::Node) -> Option<()> {
        let at = self.nodes.len();
        let kids: Vec<egui::accesskit::NodeId> = node.children().to_vec();
        node.clear_children();
        self.nodes.push((id, node));
        let mut kept = Vec::with_capacity(kids.len());
        self.gather(ctx, &kids, &mut kept)?;
        self.nodes[at].1.set_children(kept);
        Some(())
    }
    // the nodes kept for `kids`: each one, or for a plain container the ones kept for its children
    fn gather(&mut self, ctx: &egui::Context, kids: &[egui::accesskit::NodeId], kept: &mut Vec<egui::accesskit::NodeId>) -> Option<()> {
        for c in kids {
            let cid = id_of_node(*c)?;
            let node = ctx.accesskit_node_builder(cid, |n| n.clone())?;
            self.ids.push(*c);
            if plain_container(&node) { self.gather(ctx, node.children(), kept)?; } else { kept.push(*c); self.keep(ctx, cid, node)?; }
        }
        Some(())
    }
    // adds the subtree back under the row's own Ui (made again with the same id), moved by `by`; answers the nodes
    // egui hung on the tree's root on the way (they belong to the row: their parents name them)
    // (`top_too`: the row's own node is hung on its parent by the caller, so it comes off the root too)
    fn replay(&self, ctx: &egui::Context, by: egui::Vec2, put_back: &mut Vec<egui::accesskit::NodeId>, top_too: bool) {
        for (k, (id, node)) in self.nodes.iter().enumerate() {
            let mut node = node.clone();
            if let Some(b) = node.bounds() {
                let (dx, dy) = (by.x as f64, by.y as f64);
                node.set_bounds(egui::accesskit::Rect { x0: b.x0 + dx, y0: b.y0 + dy, x1: b.x1 + dx, y1: b.y1 + dy });
            }
            ctx.accesskit_node_builder(*id, |n| *n = node);
            if k > 0 || top_too { put_back.push(id.accesskit_id()); }
        }
    }
    // a screen reader asks something of one of this row's nodes this pass (focus, click, a value): draw the row
    fn asked(&self, ui: &egui::Ui) -> bool {
        ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::AccessKitActionRequest(r) if self.ids.contains(&r.target_node))))
    }
}
/// A node a screen reader passes over, reading its children in its place: a GenericContainer that isn't hidden
/// (accesskit_consumer's common_filter excludes the node, not its subtree; egui makes one for every nested Ui).
pub(crate) fn plain_container(n: &egui::accesskit::Node) -> bool {
    n.role() == egui::accesskit::Role::GenericContainer && !n.is_hidden()
}
// the nodes egui hung on the root while rows were put back are each named by their row's nodes: take them off the root
fn ak_root_fix(ctx: &egui::Context, put_back: &[egui::accesskit::NodeId]) {
    if put_back.is_empty() { return; }
    let put: std::collections::HashSet<egui::accesskit::NodeId, crate::rt::KeyHash> = put_back.iter().copied().collect();
    ctx.accesskit_node_builder(egui::accesskit_root_id(), |r| {
        let keep: Vec<_> = r.children().iter().copied().filter(|c| !put.contains(c)).collect();
        r.set_children(keep);
    });
}
#[derive(Clone, Default)]
struct RowCache {
    style: Option<std::sync::Arc<egui::Style>>,
    metrics: [f32; 4],
    rows: Vec<Option<RowMeasure>>,
    // the row the focused widget was last seen drawn in, and that widget (SkipRows: seen for certain, never guessed)
    focus_row: Option<(usize, egui::Id)>,
}

#[cfg(test)]
thread_local! { static SKIPPED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

fn measured_rows(ui: &mut egui::Ui, nodes: &[Node]) -> Result<Option<Response>, V> {
    let id = ui.unique_id().with(("form-measures", ui.next_auto_id()));
    let mut cache = ui.data_mut(|d| d.remove_temp::<RowCache>(id)).unwrap_or_default();
    let metrics = [ui.available_width(), ui.ctx().pixels_per_point(),
        ui.text_style_height(&egui::TextStyle::Body), ui.text_style_height(&egui::TextStyle::Small)];
    if cache.metrics != metrics || cache.style.as_ref() != Some(ui.style()) {
        cache.rows.clear();
        cache.metrics = metrics;
        cache.style = Some(ui.style().clone());
    }
    cache.rows.resize(nodes.len(), None);
    let clip = ui.clip_rect().expand(32.0);
    let focus = ui.memory(|m| m.focused());
    // Tab forward: rows are drawn from where the focused widget gives the focus up until one takes it (SkipRows)
    let wait_next = focus_keys(ui, true) == Some(true);
    let mut first = None;
    for (i, nd) in nodes.iter().enumerate() {
        let key = row_key(nd);
        let pos = ui.next_widget_position();
        if let Some(row) = &cache.rows[i] {
            let rect = egui::Rect::from_min_size(pos, row.size);
            let needed = row.control.is_some() && (first.is_none() || row.control == focus);
            let waiting = wait_next && ui.memory(|m| m.focused()).is_none();
            if key == Some(row.key) && !needed && !waiting && (rect.bottom() < clip.top() || rect.top() > clip.bottom()) {
                // push_id consumes one auto ID. Advance by the identical extent and ID
                // so scrolling never reassigns the following field's edit buffer.
                ui.advance_cursor_after_rect(rect);
                #[cfg(test)]
                SKIPPED.with(|s| s.set(s.get()+1));
                continue;
            }
        }
        let scope = ui.push_id(i, |ui| draw_node(ui, nd));
        let r = scope.inner?;
        let rect = scope.response.rect;
        cache.rows[i] = key.filter(|_| rect.is_finite() && rect.min == pos).map(|key| RowMeasure {
            key, size: rect.size(), control: r.as_ref().map(|r| r.id), ak: None,
        });
        if first.is_none() { first = r; }
    }
    ui.data_mut(|d| d.insert_temp(id, cache));
    Ok(first)
}

// Rows off screen (egui's show_rows rule, for any stack of rows: a grid's rows, a list's items). A row is skipped, its
// last size taken as is, when it lies outside the visible area, its layout key (tags, texts and plain props: what its
// size depends on) is the one it had when last drawn, it doesn't hold the focused widget, and the caller has its
// first control already. With a screen reader on (AccessKit lists every row) a skipped row puts back the accessibility
// nodes it had when last drawn (AkRow), and is drawn when it has none or the screen reader asks one of them for something.
// Off in a sizing pass, while keys move focus or something is dragged: then every row is drawn.
// Tab (forward, with a widget focused) is the one key move that still skips rows: egui gives the focus to the first widget
// that asks for it after the focused one, in drawing order, in the same frame. From the moment the focused widget gives
// it up until another takes it, no row is skipped (`wait_next`), so the widget that takes it is the one a frame drawing
// every row gives it to. Shift+Tab and the arrows look back or around, so every row is drawn for them (and for Tab with a
// screen reader on).
struct SkipRows { id: egui::Id, cache: RowCache, clip: egui::Rect, focus: Option<egui::Rect>, ak: bool, put_back: Vec<egui::accesskit::NodeId>, wait_next: bool,
    // the focus, and the focused widget's rect as egui gives it, just before the row now drawn (see drew)
    pre: (Option<egui::Id>, Option<egui::Rect>),
    // the focus when the rows began
    start: Option<egui::Id> }
/// keys this frame that move the focus: None, Some(true) for Tab forward with a widget focused, Some(false) for any other
// `sideways`: Left and Right count too (draw_nodes' rows refused them; a grid's rows never did, and keep that)
fn focus_keys(ui: &egui::Ui, sideways: bool) -> Option<bool> {
    // read as egui's focus move reads them: a Tab key event with no modifiers moves forward, with Shift alone back
    let (forward, other) = ui.input(|i| {
        let tabs = |f: &dyn Fn(&egui::Modifiers) -> bool| i.events.iter().any(|e| matches!(e, egui::Event::Key { key: egui::Key::Tab, pressed: true, modifiers, .. } if f(modifiers)));
        (tabs(&|m| !m.any()), tabs(&|m| m.any()) || i.key_pressed(egui::Key::ArrowUp) || i.key_pressed(egui::Key::ArrowDown) || (sideways && (i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::ArrowRight))))
    });
    if !forward && !other { return None; }
    Some(forward && !other && ui.memory(|m| m.focused()).is_some())
}
impl SkipRows {
    fn start(ui: &egui::Ui, name: &str, n: usize) -> Option<SkipRows> {
        let keys = focus_keys(ui, false);
        let ak = ui.ctx().has_accesskit_node(egui::accesskit_root_id());
        // with a screen reader on, a Tab frame draws every row as before: the tree it sends then holds every row's nodes,
        // which a frame skipping rows leaves out, and the reader's tree stays the one a frame drawing every row sends
        if ui.is_sizing_pass() || super::dnd::is_dragging()
            || ui.ctx().dragged_id().is_some()
            || keys == Some(false) || (keys == Some(true) && ak) { return None; }
        #[cfg(test)]
        if NO_SKIP.with(|x| x.get()) { return None; }
        let id = ui.unique_id().with((name, ui.next_auto_id()));
        let mut cache = ui.data_mut(|d| d.remove_temp::<RowCache>(id)).unwrap_or_default();
        let metrics = [ui.available_width(), ui.ctx().pixels_per_point(),
            ui.text_style_height(&egui::TextStyle::Body), ui.text_style_height(&egui::TextStyle::Small)];
        if cache.metrics != metrics || cache.style.as_ref() != Some(ui.style()) {
            cache.rows.clear(); cache.metrics = metrics; cache.style = Some(ui.style().clone());
        }
        cache.rows.resize(n, None);
        let focus = ui.memory(|m| m.focused()).and_then(|f| ui.ctx().read_response(f)).map(|r| r.rect);
        Some(SkipRows { id, cache, clip: ui.clip_rect().expand(32.0), focus, ak, put_back: vec![], wait_next: keys == Some(true), pre: (None, None), start: ui.memory(|m| m.focused()) })
    }
    // `row_id`: the salt the row's own Ui is made with when drawn (its accessibility subtree hangs on that Ui)
    fn skip(&mut self, ui: &mut egui::Ui, i: usize, key: egui::Id, have_first: bool, row_id: impl egui::AsIdSalt) -> bool {
        let now = ui.memory(|m| m.focused());
        self.pre = (now, now.and_then(|f| ui.ctx().read_response(f)).map(|r| r.rect));
        let Some(row) = &self.cache.rows[i] else { return false };
        // the focused widget has given the focus up and no widget has taken it yet: this row may be the one to take it
        if self.wait_next && now.is_none() { return false; }
        // the row the focused widget was seen in (its rect from the last frame is stale once the rows move)
        let seen = self.cache.focus_row.filter(|(_, id)| Some(*id) == now).map(|(k, _)| k);
        // a Tab frame before the focus is given up: a row may be skipped only when the focused widget's row is known
        if self.wait_next && now == self.start && seen.is_none() { return false; }
        let rect = egui::Rect::from_min_size(ui.next_widget_position(), row.size);
        let off = rect.bottom() < self.clip.top() || rect.top() > self.clip.bottom();
        // (on a Tab frame also the row the focused widget was seen in; other frames keep the rect rule they always had)
        let holds_focus = self.focus.is_some_and(|f| f.intersects(rect)) || (self.wait_next && seen == Some(i));
        if row.key != key || !off || holds_focus || (row.control.is_some() && !have_first) { return false; }
        // a screen reader is on: the row's nodes are put back as they were, or the row is drawn
        if self.ak {
            let Some(ak) = row.ak.clone() else { return false };
            if ak.asked(ui) { return false; }
            let by = rect.min - ak.at;
            let put_back = &mut self.put_back;
            if ak.made == (ui.id(), ui.next_auto_id()) {
                // the row's Ui would get the id it had: take its room (one auto id, as a scope does), put its nodes back
                // and hang its own node on the parent's, where a drawn row's Ui hangs it, in the same order
                ui.advance_cursor_after_rect(rect);
                ak.replay(ui.ctx(), by, put_back, true);
                let top = ak.ids[0];
                ui.ctx().accesskit_node_builder(ui.unique_id(), |n| n.push_child(top));
            } else {
                // the row's Ui is made again as when drawn (same salt, same size), so its id, its place and the auto ids
                // after it are the ones a drawn row gives
                ui.push_id(row_id, |ui| { ui.set_min_size(rect.size()); ak.replay(ui.ctx(), by, put_back, false) });
            }
        } else {
            ui.advance_cursor_after_rect(rect);
        }
        #[cfg(test)]
        SKIPPED.with(|s| s.set(s.get() + 1));
        true
    }
    // `control`: the row gave the caller its first control (drawn again until the caller has one); `row_ui`: the unique id
    // of the Ui the row was drawn in (made again by the same salt when the row is skipped)
    // `made`: the Ui's id and next auto id just before the row was drawn in it
    fn drew(&mut self, ui: &egui::Ui, i: usize, key: egui::Id, pos: egui::Pos2, made: (egui::Id, egui::Id), row_ui: egui::Id, rect: egui::Rect, control: bool) {
        // where the focused widget is, seen for certain: on a Tab frame the focus left or arrived while this row was
        // drawn, or the focused widget's rect changed while it was drawn (it registered in this row, this frame)
        let now = ui.memory(|m| m.focused());
        let now_rect = now.and_then(|f| ui.ctx().read_response(f)).map(|r| r.rect);
        if now != self.pre.0 {
            if let Some(f) = now { self.cache.focus_row = Some((i, f)); }
            else if let Some(f) = self.pre.0 { self.cache.focus_row = Some((i, f)); }
        } else if let (Some(f), Some(r)) = (now, now_rect) {
            if Some(r) != self.pre.1 && r.intersects(rect) { self.cache.focus_row = Some((i, f)); }
        }
        // kept only from a row drawn off screen: egui gives text on screen nodes of its own (text runs) that it leaves out
        // for text out of sight, so a row's nodes are put back only as they were when it was last drawn out of sight
        // (nor from a row holding the focus: its nodes then carry the caret, which they lose when the focus leaves)
        let off = rect.bottom() < self.clip.top() || rect.top() > self.clip.bottom();
        let focused = ui.memory(|m| m.focused()).and_then(|f| ui.ctx().read_response(f)).is_some_and(|r| r.rect.intersects(rect));
        // (nor from a row drawn on a Tab frame: the row the focus left still carries its caret's nodes in that frame)
        let ak = if self.ak && off && !focused && !self.wait_next { AkRow::capture(ui.ctx(), row_ui, pos, made).map(std::sync::Arc::new) } else { None };
        self.cache.rows[i] = (rect.is_finite() && rect.min == pos).then(|| RowMeasure { key, size: rect.size(), control: control.then_some(key), ak });
    }
    fn finish(self, ui: &mut egui::Ui) { ak_root_fix(ui.ctx(), &self.put_back); ui.data_mut(|d| d.insert_temp(self.id, self.cache)); }
}
#[cfg(test)]
thread_local! { static NO_SKIP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
// what a row's size depends on: tags, texts, plain props (strings, numbers, booleans, and objects of them, a style's),
// and each cell's span; handlers and other functions don't change it. One level deep: layout props (a style) are
// flat, and deeper objects (a schema, a store) cost a hash walk every frame without changing a size
fn row_layout_key<'a>(cells: impl Iterator<Item = (&'a Node, f32)>) -> egui::Id {
    fn val(h: &mut crate::rt::FxHasher, v: &V, depth: usize) {
        use std::hash::Hash;
        match v {
            V::Str(x) => { 1u8.hash(h); x.as_ref().hash(h) }
            V::Num(x) => { 2u8.hash(h); x.to_bits().hash(h) }
            V::Bool(x) => { 3u8.hash(h); x.hash(h) }
            V::Null | V::Undef => 4u8.hash(h),
            V::Arr(a) if depth < 1 => { 5u8.hash(h); for x in a.borrow().iter() { val(h, x, depth + 1); } }
            V::Obj(o) if depth < 1 => { 6u8.hash(h); let o = o.borrow(); for (k, x) in o.keys.iter().zip(&o.vals) { k.hash(h); val(h, x, depth + 1); } }
            _ => 7u8.hash(h),
        }
    }
    fn node(h: &mut crate::rt::FxHasher, nd: &Node) {
        use std::hash::Hash;
        match nd {
            Node::Text(t) => { 0u8.hash(h); t.hash(h) }
            Node::Tag { tag, props, kids } => {
                1u8.hash(h); tag.hash(h);
                for (k, v) in props { k.hash(h); val(h, v, 0); }
                kids_key(kids).hash(h);
            }
        }
    }
    // A children list handed on by a count (a reused component's drawn nodes) is the list it was when its key was worked
    // out: a change to it makes a new list (copy on write). So the key is remembered by the list, held weakly; a list
    // changed or dropped reads as gone. This is React's own rule for a reused component (its props aren't looked into
    // again), and the key only decides whether a row off screen keeps its last size and nodes until it is drawn again.
    fn kids_key(kids: &super::react::Kids) -> u64 {
        use std::hash::{Hash, Hasher};
        let rc = kids.shared();
        let at = std::rc::Rc::as_ptr(rc) as usize;
        let known = |m: &KidsKeys| m.get(&at).filter(|(w, _)| w.upgrade().is_some_and(|x| std::rc::Rc::ptr_eq(&x, rc))).map(|(_, k)| *k);
        if let Some(k) = KIDS_KEYS.with(|m| known(&m.borrow())) { return k; }
        let mut h = { use std::hash::BuildHasher; crate::rt::KeyHash.build_hasher() };
        kids.len().hash(&mut h);
        for k in kids.iter() { node(&mut h, k); }
        let k = h.finish();
        if !kids.is_empty() {
            KIDS_KEYS.with(|m| {
                let mut m = m.borrow_mut();
                // lists dropped since are let go when the table has doubled since it was last cleared of them
                if m.len() >= KIDS_KEPT.with(|n| n.get()) { m.retain(|_, (w, _)| w.strong_count() > 0); KIDS_KEPT.with(|n| n.set((m.len() * 2).max(1024))); }
                m.insert(at, (std::rc::Rc::downgrade(rc), k));
            });
        }
        k
    }
    use std::hash::{Hash, Hasher};
    // FxHash, not SipHash: this key is hashed for every grid row on every frame (SipHash was 18% of a keystroke)
    let mut h = { use std::hash::BuildHasher; crate::rt::KeyHash.build_hasher() };
    for (nd, sp) in cells { sp.to_bits().hash(&mut h); node(&mut h, nd); }
    egui::Id::unique(h.finish())
}
type KidsKeys = std::collections::HashMap<usize, (std::rc::Weak<Vec<Node>>, u64), crate::rt::KeyHash>;
thread_local! {
    // a shared children list's layout key, by the list (see row_layout_key)
    static KIDS_KEYS: std::cell::RefCell<KidsKeys> = std::cell::RefCell::new(KidsKeys::default());
    static KIDS_KEPT: std::cell::Cell<usize> = const { std::cell::Cell::new(1024) };
}

// draws each node; answers the first control drawn (a field's label, helper text and screen-reader state go to it)
pub(crate) fn draw_nodes(ui: &mut egui::Ui, nodes: &[Node]) -> Result<Option<Response>, V> {
    // AccessKit, keyboard traversal, sizing and dragging require the complete list.
    if nodes.len() >= 16 && ui.layout().main_dir() == egui::Direction::TopDown
        && ui.layout().cross_align() == egui::Align::Min && !ui.layout().main_wrap()
        && !ui.is_sizing_pass() && !ui.ctx().has_accesskit_node(egui::accesskit_root_id())
        && focus_keys(ui, true) != Some(false)
        && !super::dnd::is_dragging() && ui.ctx().dragged_id().is_none() {
        return measured_rows(ui, nodes);
    }
    let mut first = None;
    for (i, nd) in nodes.iter().enumerate() {
        let r = ui.push_id(i, |ui| draw_node(ui, nd)).inner?;
        if first.is_none() { first = r; }
    }
    Ok(first)
}
// a flex column's gap (MUI's rowGap: a number counts 8px steps, a string is CSS pixels)
pub(crate) fn gap_of(props: &[(String, V)]) -> f32 {
    match prop(props, "gap") { Some(V::Num(x)) => *x as f32 * 8.0, Some(V::Str(x)) => x.trim_end_matches("px").trim().parse().unwrap_or(0.0), _ => 0.0 }
}
// children stacked with `gap` between the ones that show (blank text and visually hidden parts take no gap, as CSS
// leaves no gap for a node that isn't laid out)
pub(crate) fn draw_gapped(ui: &mut egui::Ui, nodes: &[Node], gap: f32) -> Result<Option<Response>, V> {
    let mut first = None;
    let mut shown = 0;
    for (i, nd) in nodes.iter().enumerate() {
        let blank = match nd { Node::Text(t) => t.trim().is_empty(), Node::Tag { props, .. } => visually_hidden(props) };
        if blank { continue; }
        if shown > 0 { ui.add_space(gap); }
        shown += 1;
        let r = ui.push_id(i, |ui| draw_node(ui, nd)).inner?;
        if first.is_none() { first = r; }
    }
    Ok(first)
}
pub(crate) fn draw_node(ui: &mut egui::Ui, nd: &Node) -> Result<Option<Response>, V> {
    let Node::Tag { tag, props, .. } = nd else { return draw_connected(ui, nd) };
    // the part joins the drawn path its events travel (adapters/events.rs); keys reach its handlers before its widget
    use crate::adapters::events as ev;
    ev::enter(tag, props);
    let at = ui.id();
    let seq = ev::next_seq();
    let held_by = HOLDER.with(|h| h.get());
    NEXT_HOLDER.with(|n| { let id = n.get() + 1; n.set(id); HOLDER.with(|h| h.set(id)); });
    let drawn = (|| {
        ev::keys_before(ui)?;
        // a part listening for the pointer itself (enter, leave, move, press, right-click, a click with no widget of its
        // own) is measured: drawn in a scope whose rectangle is the part's
        let container_click = prop(props, "onClick").is_some() && !matches!(tag.as_str(), "button" | "input" | "textarea" | "select") && !text(props, "data-draw").starts_with("Material");
        // a part a browser can focus with Tab though it is no control (tabIndex 0 or more on a div, a role="button" part):
        // focusable in egui's Tab order too, focused by a click on it, so its focus, blur and key handlers hear it
        let native = matches!(tag.as_str(), "button" | "input" | "textarea" | "select" | "a");
        let tab_index = match prop(props, "tabIndex") { Some(V::Num(x)) => Some(*x), Some(V::Str(t)) => t.trim().parse::<f64>().ok(), _ => None };
        let focusable = !native && tab_index.is_some_and(|t| t >= 0.0) && !text(props, "data-draw").starts_with("Material");
        // a part whose style lets its content scroll (overflow auto or scroll, with a height to scroll within) is an egui
        // scroll area that height; moving its content raises onScroll
        if let Some((height, vertical, horizontal)) = scroll_box(props) {
            let salt = ui.next_auto_id();
            let out = egui::ScrollArea::new([horizontal, vertical]).id_salt(salt).max_height(height).auto_shrink([!horizontal, true]).show(ui, |ui| draw_connected(ui, nd));
            let r = out.inner?;
            let offset = out.state.clamped_offset();
            if ev::scroll_moved(out.id, offset) { ev::scrolled(offset, out.content_size, out.inner_rect.size())?; }
            ev::after(ui, at, props, r.as_ref(), Some(out.inner_rect), seq)?;
            return Ok(r);
        }
        if ev::wants_rect(props) || container_click || focusable {
            let inner = ui.scope(|ui| draw_connected(ui, nd));
            let r = inner.inner?;
            let mut own = None;
            if focusable && r.is_none() {
                let f = ui.interact(inner.response.rect, inner.response.id.with("tab"), egui::Sense::focusable_noninteractive());
                if ui.input(|i| i.pointer.primary_clicked()) && f.contains_pointer() { f.request_focus(); }
                if f.has_focus() { ui.painter().rect_stroke(f.rect.expand(1.0), 2.0, ui.visuals().selection.stroke, egui::StrokeKind::Outside); }
                own = Some(f);
            }
            ev::after(ui, at, props, r.as_ref().or(own.as_ref()), Some(inner.response.rect), seq)?;
            Ok(r)
        } else {
            let r = draw_connected(ui, nd)?;
            if r.is_some() { ev::after(ui, at, props, r.as_ref(), None, seq)?; }
            Ok(r)
        }
    })();
    HOLDER.with(|h| h.set(held_by));
    let left = ev::leave();
    let drawn = drawn?;
    left?;
    Ok(drawn)
}
/// a style that scrolls: overflow (or overflowY / overflowX) auto or scroll, and a height or maxHeight in pixels to
/// scroll within -> (height, scrolls vertically, scrolls horizontally)
fn scroll_box(props: &[(String, V)]) -> Option<(f32, bool, bool)> {
    let st = prop(props, "style")?;
    let get = |k: &str| match property(st, &s(k)) { Ok(V::Str(t)) => Some(t.trim().to_string()), Ok(V::Num(x)) => Some(x.to_string()), _ => None };
    let scrolls = |v: Option<String>| v.is_some_and(|v| v == "auto" || v == "scroll");
    let all = get("overflow");
    let (y, x) = (scrolls(get("overflowY").or(all.clone())), scrolls(get("overflowX").or(all)));
    if !(x || y) { return None; }
    let px = |v: Option<String>| v.and_then(|v| v.strip_suffix("px").unwrap_or(&v).trim().parse::<f32>().ok());
    let h = px(get("maxHeight")).or(px(get("height")))?;
    Some((h, y, x))
}
fn draw_connected(ui: &mut egui::Ui, nd: &Node) -> Result<Option<Response>, V> {
    // (opacity, padding, then the part itself)
    // a style's opacity (react-dnd sources fade the item being dragged: opacity .4) dims everything drawn inside
    if let Node::Tag { props, .. } = nd {
        if let Some(o) = prop(props, "style").and_then(|st| property(st, &s("opacity")).ok()).and_then(|o| match o { V::Num(x) => Some(x), V::Str(x) => x.trim().parse().ok(), _ => None }) {
            if o < 1.0 { return ui.scope(|ui| { ui.multiply_opacity(o.max(0.0) as f32); draw_node_opaque(ui, nd) }).inner; }
        }
    }
    draw_node_opaque(ui, nd)
}
fn draw_node_opaque(ui: &mut egui::Ui, nd: &Node) -> Result<Option<Response>, V> {
    // a div's style padding (a number of pixels, or "Npx") around what it holds
    if let Node::Tag { tag, props, .. } = nd {
        if tag == "div" {
            let pad = prop(props, "style").and_then(|st| property(st, &s("padding")).ok()).and_then(|v| match v { V::Num(x) => Some(x), V::Str(x) => x.trim().strip_suffix("px").unwrap_or(x.trim()).trim().parse().ok(), _ => None }).unwrap_or(0.0);
            if pad > 0.0 { return egui::Frame::NONE.inner_margin(pad.min(127.0) as i8).show(ui, |ui| draw_node_inner(ui, nd)).inner; }
        }
    }
    draw_node_inner(ui, nd)
}
fn draw_node_inner(ui: &mut egui::Ui, nd: &Node) -> Result<Option<Response>, V> {
    // an element a drag and drop connector was given: a source or target (adapters/dnd_egui.rs)
    if let Node::Tag { props, .. } = nd { if crate::adapters::dnd_egui::connected(props) { return crate::adapters::dnd_egui::wrap(ui, props, |ui| draw_tag(ui, nd)); } }
    draw_tag(ui, nd)
}
/// a flex row: children side by side; one with flexGrow shares the room the others leave (their widths are the ones
/// they took last frame, egui's way of laying out by size not yet known; the next frame settles it). Takes the props
/// and children by reference, so a part that draws its children as a row (a Paper with display flex) needs no copy
pub(crate) fn flex_row(ui: &mut egui::Ui, props: &[(String, V)], kids: &[Node]) -> Result<Option<Response>, V> {
        let items: Vec<&Node> = kids.iter().filter(|k| !matches!(k, Node::Text(t) if t.trim().is_empty())).collect();
        // flexGrow as a prop (a Box's) or in its style (a div's style={{flexGrow: 2}})
        let grows = |k: &Node| match k {
            Node::Tag { props, .. } => [prop(props, "flexGrow").cloned(), prop(props, "style").and_then(|st| property(st, &s("flexGrow")).ok())].into_iter().flatten()
                .any(|g| match g { V::Num(x) => x > 0.0, V::Str(x) => x.parse::<f64>().map(|x| x > 0.0).unwrap_or(false), _ => false }),
            _ => false,
        };
        let gap = match prop(props, "gap") { Some(V::Num(x)) => *x as f32 * 8.0, _ => 0.0 };
        let base = ui.next_auto_id().with("ao-flex");
        let full = ui.available_width();
        let known: Vec<f32> = (0..items.len()).map(|i| ui.data(|d| d.get_temp::<f32>(base.with(i))).unwrap_or(0.0)).collect();
        // a child that took the whole row (a width of 100%, Material UI's slider) shrinks to leave its siblings their
        // room, as CSS's flex-shrink does an item whose width is a percentage: it shares the room as a grower would
        let filled: Vec<bool> = known.iter().map(|w| items.len() > 1 && *w >= full - 0.5).collect();
        let grows = |k: &Node| grows(k) || items.iter().position(|x| std::ptr::eq(*x, k)).map_or(false, |i| filled[i]);
        let n_grow = items.iter().filter(|k| grows(k)).count().max(1) as f32;
        let fixed: f32 = items.iter().zip(&known).filter(|(k, _)| !grows(k)).map(|(_, w)| *w).sum::<f32>() + gap * (items.len().saturating_sub(1)) as f32;
        let share = ((full - fixed) / n_grow).max(48.0);
        let center = matches!(prop(props, "alignItems"), Some(V::Str(a)) if &**a == "center");
        // a child's own margin: "auto" above and under centres it in the row (CSS's auto margins), and its sides in
        // px are kept beside it (margin: 'auto 6px', Material UI's list and slider buttons)
        let margins = |k: &Node| -> (bool, f32, f32) {
            let Node::Tag { props, .. } = k else { return (false, 0.0, 0.0) };
            let Some(Ok(V::Str(m))) = prop(props, "style").map(|st| property(st, &s("margin"))) else { return (false, 0.0, 0.0) };
            let parts: Vec<&str> = m.split_whitespace().collect();
            let side = |p: Option<&&str>| p.and_then(|x| css_len(x)).unwrap_or(0.0);
            match parts.len() { 1 => (parts[0] == "auto", side(parts.first()), side(parts.first())), 2 | 3 => (parts[0] == "auto", side(parts.get(1)), side(parts.get(1))), 4 => (parts[0] == "auto" && parts[2] == "auto", side(parts.get(3)), side(parts.get(1))), _ => (false, 0.0, 0.0) }
        };
        let known_h: Vec<f32> = (0..items.len()).map(|i| ui.data(|d| d.get_temp::<f32>(base.with(("h", i)))).unwrap_or(0.0)).collect();
        // (the tallest of the children whose height is kept: those centred; any other is measured now)
        let tallest = known_h.iter().cloned().fold(0.0, f32::max);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let mut first = None;
            for (i, k) in items.iter().enumerate() {
                let g = grows(k);
                // a fixed child is measured at its own width, not squeezed by a share that hasn't counted it yet
                let room = if g { share } else { ui.available_width().max(full) };
                // align-items center: each child moved down by half the room the tallest leaves it (heights from last frame)
                let (auto_v, left, right) = margins(k);
                let drop = if center || auto_v { ((tallest - known_h[i]) / 2.0).max(0.0) } else { 0.0 };
                if left > 0.0 { ui.add_space(left); }
                let inner = ui.push_id(("flex", i), |ui| ui.allocate_ui_with_layout(egui::vec2(room, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| { if g { ui.set_width(room); } ui.add_space(drop); draw_node(ui, k) })).inner;
                if right > 0.0 { ui.add_space(right); }
                let w = inner.response.rect.width() + left + right;
                let h = inner.response.rect.height() - drop;
                if (center || auto_v) && (h - known_h[i]).abs() > 0.5 { ui.data_mut(|d| d.insert_temp(base.with(("h", i)), h)); ui.ctx().request_repaint(); }
                if !g && (w - known[i]).abs() > 0.5 { ui.data_mut(|d| d.insert_temp(base.with(i), w)); ui.ctx().request_repaint(); }
                first = first.take().or(inner.inner?);
            }
            Ok(first)
        }).inner
}

fn draw_tag(ui: &mut egui::Ui, nd: &Node) -> Result<Option<Response>, V> {
    let Node::Tag { tag, props, kids } = nd else {
        // text under the pointer: the element holding it is the pointer events' target (adapters/events.rs)
        if let Node::Text(t) = nd { if !t.is_empty() {
            let r = ui.label(t.as_str());
            // a text node of the page, not a part's own label: what a test's text query joins inside its holder (own_texts)
            let holder = HOLDER.with(|h| h.get());
            ui.ctx().accesskit_node_builder(r.id, |n| n.set_author_id(format!("{TEXT_NODE} {holder}")));
            crate::adapters::events::pointer_over(&r);
        } }
        return Ok(None);
    };
    if visually_hidden(props) { return Ok(None); }
    // an Activity while hidden: its subtree keeps its state and draws nothing
    if tag == super::react::HIDDEN { return Ok(None); }
    // a portal (node.portal): its children are drawn in the container's region when a page host knows it, else in place
    if tag == super::react::PORTAL {
        let container = prop(props, "container").cloned().unwrap_or(V::Null);
        if let Some(host) = PORTAL_HOST.with(|h| h.get()) { if let Some(r) = host(ui, &container, kids) { return r; } }
        return draw_nodes(ui, kids);
    }
    // a part a design system's table gives an egui-material3 widget (data-draw, from adapters/mui.json): drawn by
    // adapters/material.rs, which answers None for a shape the widget can't take (then it is drawn here)
    let look = text(props, "data-draw");
    // a host element an editor was appended to (useCodeMirror's container): the code editor draws there
    #[cfg(feature = "code-editor")]
    if let Some(rf) = prop(props, "ref") { if let Some(r) = crate::adapters::codemirror::draw(ui, rf) { return r; } }
    if look.starts_with("Material") { if let Some(r) = material::draw(ui, tag, props, kids, &look) { return r; } }
    // ds-bootstrap's Bootstrap class names, drawn with Bootstrap's own values (adapters/bootstrap.rs); None for the rest
    if let Some(r) = crate::adapters::bootstrap::draw(ui, tag, props, kids) { return r; }
    let disabled = flag(props, "disabled");
    match tag.as_str() {
        "input" | "textarea" => {
            let kind = text(props, "type");
            if kind == "checkbox" || kind == "radio" {
                let mut on = flag(props, "checked");
                let r = ui.add_enabled(!disabled, egui::Checkbox::new(&mut on, text(props, "aria-label")));
                if r.changed() { fire(props, "onChange", control_event(props, vec![("checked", V::Bool(on)), ("type", s(&kind)), ("value", prop(props, "value").cloned().unwrap_or(s("on")))]))?; }
                Ok(Some(r))
            } else {
                let mut t = text(props, "value");
                let edit = if tag == "textarea" { egui::TextEdit::multiline(&mut t).desired_rows(prop(props, "rows").and_then(|r| to_str(r).ok()?.parse().ok()).unwrap_or(2)) } else { egui::TextEdit::singleline(&mut t) };
                // Material UI's InputBase as the design draws it: no frame, the font it inherits (a table cell's 14px on
                // its 1.43 line, else the page's 16px on 1.5), 4px above and 5px below, the whole width, and its style's
                // text-align (a number cell's text at the end)
                let align = match prop(props, "style").map(|st| property(st, &s("textAlign"))) { Some(Ok(V::Str(a))) if &*a == "right" || &*a == "end" => egui::Align::Max, Some(Ok(V::Str(a))) if &*a == "center" => egui::Align::Center, _ => egui::Align::Min };
                // (InputBase sets its own font, body1's 16px on a 1.4375em line, in a table cell too)
                let (size, line) = (16.0, 16.0 * 1.4375);
                // a date input as Chromium shows one: the value as month/day/year and the calendar button at its end; the
                // text a person edits (and a reader hears) stays the value's yyyy-mm-dd
                let date = kind == "date";
                let editing = date && ui.memory(|m| m.has_focus(ui.next_auto_id()));
                let edit = if date && !editing { edit.text_color(egui::Color32::TRANSPARENT) } else { edit };
                let edit = edit.frame(egui::Frame::NONE).margin(egui::Margin { left: 0, right: if date { 28 } else { 0 }, top: 4, bottom: 5 }).font(egui::FontId::proportional(size)).horizontal_align(align).vertical_align(egui::Align::Center).desired_width(f32::INFINITY).min_size(egui::vec2(0.0, (line + 9.0_f32).round()));
                let edit = edit.interactive(!flag(props, "readOnly")).password(kind == "password").hint_text(text(props, "placeholder"));
                let r = ui.add_enabled(!disabled, edit);
                let shown = text(props, "value");
                if kind == "number" { number_field(ui, r.id, props, &shown); }
                if date {
                    let ink = if disabled { egui::Color32::from_black_alpha(97) } else { egui::Color32::from_black_alpha(222) };
                    let parts: Vec<&str> = shown.split('-').collect();
                    if !editing {
                        let face = if parts.len() == 3 { format!("{}/{}/{}", parts[1], parts[2], parts[0]) } else if shown.is_empty() { "mm/dd/yyyy".into() } else { shown.clone() };
                        ui.painter().text(egui::pos2(r.rect.left(), r.rect.center().y), egui::Align2::LEFT_CENTER, face, egui::FontId::proportional(size), ink);
                    }
                    let at = egui::Rect::from_center_size(egui::pos2(r.rect.right() - 12.0, r.rect.center().y), egui::vec2(18.0, 18.0));
                    material::paint_mui_icon(ui.painter(), at, "CalendarToday", "calendar_today", ink);
                }
                // named by what its aria-labelledby points at, else its aria-label
                if ui.ctx().has_accesskit_node(egui::accesskit_root_id()) {
                    let name = squash(&labelled_name(props));
                    if !name.is_empty() { ui.ctx().accesskit_node_builder(r.id, |n| n.set_label(name.clone())); }
                }
                // one the element calls invalid (aria-invalid) is heard as invalid, as the DOM's input is
                if text(props, "aria-invalid") == "true" { ui.ctx().accesskit_node_builder(r.id, |n| n.set_invalid(egui::accesskit::Invalid::True)); }
                if r.changed() { fire(props, "onChange", control_event(props, vec![("value", s(&t)), ("type", s(&kind))]))?; }
                Ok(Some(r))
            }
        }
        "button" => {
            let (shown, said) = (visible_text_of(kids), text_of(kids));
            let icons = glyphs_of(kids);
            let face = [icons.as_str(), shown.as_str()].iter().filter(|x| !x.is_empty()).cloned().collect::<Vec<_>>().join(" ");
            let r = ui.add_enabled(!disabled, egui::Button::new(face));
            // the name a screen reader hears: the button's text (a visually hidden part too), else its aria-label or
            // title (an icon-only button)
            let name = if !said.is_empty() { said } else { [text(props, "aria-label"), text(props, "title")].into_iter().find(|x| !x.is_empty()).unwrap_or_default() };
            ui.ctx().accesskit_node_builder(r.id, |n| if name.is_empty() { n.clear_label() } else { n.set_label(name.clone()) });
            if r.clicked() { fire(props, "onClick", event(vec![]))?; }
            Ok(Some(r))
        }
        "select" => {
            let value = text(props, "value");
            let options: Vec<(String, String)> = kids.iter().filter_map(|k| if let Node::Tag { tag, props, kids } = k { if tag == "option" { let t = text_of(kids); Some((prop(props, "value").map(|v| to_str(v).unwrap_or_default()).unwrap_or_else(|| t.clone()), t)) } else { None } } else { None }).collect();
            let shown = options.iter().find(|(v, _)| *v == value).map(|(_, t)| t.clone()).unwrap_or_default();
            let mut picked = None;
            let r = egui::ComboBox::from_id_salt("select").selected_text(shown).show_ui(ui, |ui| { for (v, t) in &options { if ui.selectable_label(*v == value, t.as_str()).clicked() { picked = Some(v.clone()); ui.close(); } } }).response;
            if let Some(v) = picked { fire(props, "onChange", control_event(props, vec![("value", s(&v))]))?; }
            Ok(Some(r))
        }
        // a heading: its text, a heading to a screen reader (named by its text); one holding a control (an accordion's
        // summary button) is a heading around it
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
            let name = text_of(kids);
            if kids.iter().all(|k| matches!(k, Node::Text(_))) { let r = ui.heading(name.as_str()); as_heading(ui, r.id, &name); return Ok(None); }
            ui.vertical(|ui| { as_heading(ui, ui.unique_id(), &name); draw_nodes(ui, kids) }).inner
        }
        // Material UI's 12-column grid: items in rows, each as wide as its size at the viewport's breakpoint (a row
        // that would pass 12 columns starts the next), the container's spacing as 8px steps between them
        "ao-grid" => {
            let vw = ui.ctx().input(|i| i.content_rect().width());
            let span = |k: &Node| -> f32 {
                if let Node::Tag { tag, props, .. } = k { if tag == "ao-grid-item" {
                    match prop(props, "size") {
                        Some(V::Num(x)) => return *x as f32,
                        Some(o @ V::Obj(_)) => for (b, w) in [("xl", 1536.0), ("lg", 1200.0), ("md", 900.0), ("sm", 600.0), ("xs", 0.0)] {
                            if vw >= w { if let Ok(V::Num(x)) = property(o, &s(b)) { return x as f32; } }
                        },
                        _ => {}
                    }
                } }
                12.0
            };
            // Material UI's spacing: half of it pads each item, and the container's negative margin takes it back at the
            // grid's edges, so items sit flush with the grid's sides and `spacing` x 8 apart (drawn here as padding only
            // between items, which egui lays out without reaching past the room it gave)
            let gap = match prop(props, "spacing") { Some(V::Num(x)) => *x as f32 * 8.0, _ => 0.0 };
            let half = (gap / 2.0) as i8;
            let mut rows: Vec<Vec<(&Node, f32)>> = vec![];
            let mut used = 13.0;
            for k in kids.iter().filter(|k| !matches!(k, Node::Text(t) if t.trim().is_empty())) {
                let sp = span(k).clamp(1.0, 12.0);
                if used + sp > 12.0 { rows.push(vec![]); used = 0.0; }
                used += sp; rows.last_mut().unwrap().push((k, sp));
            }
            let area = ui.available_rect_before_wrap();
            let full = area.width();
            let mut first = None;
            GRID_DEPTH.with(|d| d.set(d.get() + 1));
            let drawn = ui.scope_builder(egui::UiBuilder::new().max_rect(area).layout(egui::Layout::top_down(egui::Align::Min)), |ui| ui.vertical(|ui| {
                // rows off screen that are unchanged since they were last drawn take their last size and are not drawn
                // (egui's show_rows rule; see skip_rows)
                let mut skip = SkipRows::start(ui, "ao-grid-rows", rows.len());
                for (ri, row) in rows.iter().enumerate() {
                    let key = skip.as_ref().map(|_| row_layout_key(row.iter().map(|(k, sp)| (*k, *sp))));
                    if let (Some(sk), Some(key)) = (skip.as_mut(), key) { if sk.skip(ui, ri, key, first.is_some(), ("grid-row", ri)) { continue; } }
                    let pos = ui.next_widget_position();
                    let made = (ui.id(), ui.next_auto_id());
                    let had_first = first.is_some();
                    let mut row_ui = None;
                    let drawn_row = ui.push_id(("grid-row", ri), |ui| { row_ui = Some(ui.unique_id()); ui }.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        for (ci, (k, sp)) in row.iter().enumerate() {
                            let w = (full * sp / 12.0).floor();
                            let r = ui.push_id(("cell", ri, ci), |ui| ui.allocate_ui_with_layout(egui::vec2(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                                ui.set_width(w);
                                egui::Frame::NONE.inner_margin(egui::Margin { left: if ci == 0 { 0 } else { half }, right: if row[..=ci].iter().map(|(_, sp)| sp).sum::<f32>() >= 12.0 { 0 } else { half }, top: if ri == 0 { 0 } else { half }, bottom: if ri + 1 == rows.len() { 0 } else { half } })
                                    .show(ui, |ui| draw_node(ui, k)).inner
                            }).inner).inner?;
                            first = first.take().or(r);
                        }
                        Ok::<(), V>(())
                    }));
                    drawn_row.inner.inner?;
                    if let (Some(sk), Some(key), Some(row_ui)) = (skip.as_mut(), key, row_ui) { sk.drew(ui, ri, key, pos, made, row_ui, drawn_row.response.rect, !had_first && first.is_some()); }
                }
                if let Some(sk) = skip { sk.finish(ui); }
                Ok::<(), V>(())
            }).inner).inner;
            GRID_DEPTH.with(|d| d.set(d.get() - 1));
            drawn?;
            Ok(first)
        }
        // text only (a fragment of several text parts, as UI Schema's NoWidget "missing-" scope "-" id): one line of text,
        // as the DOM runs inline text together
        // a row packed to the end (TablePagination's toolbar, justify-content: flex-end), its parts centred on one line:
        // the room before them is what is left after the width they took last frame
        // a row of parts centred on one line (CSS flex, align-items center), `gap` px apart, `pad` px at its sides,
        // packed to the end with justify "end": each part's size is the one it took last frame (egui lays out in one
        // pass, so the line's height and the parts' widths are only known after they are drawn; the next frame settles)
        "ao-row" if prop(props, "justify").is_some() => {
            let key = ui.next_auto_id().with("ao-row");
            let items: Vec<&Node> = kids.iter().filter(|k| !matches!(k, Node::Text(t) if t.trim().is_empty())).collect();
            let sizes: Vec<egui::Vec2> = ui.data(|d| d.get_temp::<Vec<egui::Vec2>>(key)).filter(|v| v.len() == items.len()).unwrap_or_default();
            let num = |k: &str| match prop(props, k) { Some(V::Num(x)) => *x as f32, _ => 0.0 };
            let (gap, pad) = (num("gap"), num("pad"));
            let tall = sizes.iter().map(|v| v.y).fold(0.0, f32::max);
            let wide = sizes.iter().map(|v| v.x).sum::<f32>() + gap * items.len().saturating_sub(1) as f32;
            let full = ui.available_width();
            // (a row in a cell with no width set has unbounded room: nothing to pack against; nothing is packed until the
            // parts' widths are known)
            let lead = if text(props, "justify") != "end" || sizes.is_empty() || !full.is_finite() { 0.0 } else { (full - 2.0 * pad - wide).max(0.0) };
            let mut seen = Vec::with_capacity(items.len());
            let r = ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(pad + lead);
                let mut first = None;
                for (i, k) in items.iter().enumerate() {
                    if i > 0 { ui.add_space(gap); }
                    let h = sizes.get(i).map(|v| v.y).unwrap_or(tall);
                    let part = ui.push_id(("part", i), |ui| ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), tall.max(h)), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.add_space(((tall - h) / 2.0).max(0.0));
                        let top = ui.cursor().min.y;
                        let r = ui.horizontal(|ui| draw_node(ui, k));
                        (r.response.rect.size(), top, r.inner)
                    }).inner).inner;
                    let (size, _, r) = part;
                    seen.push(size);
                    first = first.take().or(r?);
                }
                ui.add_space(pad);
                Ok(first)
            }).inner;
            let moved = seen.len() != sizes.len() || seen.iter().zip(&sizes).any(|(a, b)| (*a - *b).length() > 0.5);
            if moved { ui.data_mut(|d| d.insert_temp(key, seen)); ui.ctx().request_repaint(); }
            r
        }
        "ao-flex" if !kids.iter().any(|k| tag_is(k, "ao-chip")) => flex_row(ui, props, kids),
        "ao-grid-item" if kids.len() > 1 && kids.iter().all(|k| matches!(k, Node::Text(_))) => { ui.label(typography("body1", &text_of(kids)).color(palette_color("text.primary").unwrap_or(ui.visuals().text_color()))); Ok(None) }
        "ao-grid-item" => ui.vertical(|ui| draw_nodes(ui, kids)).inner,
        "hr" => { ui.separator(); Ok(None) }
        "br" => { ui.end_row(); Ok(None) }
        "ao-field" => draw_field(ui, props, kids),
        // the date pickers' and colour pickers' elements (adapters/widgets_egui.rs)
        "ao-date" => crate::adapters::widgets_egui::draw_date(ui, props, kids),
        "ao-color" => crate::adapters::widgets_egui::draw_color(ui, props),
        "ao-label" => {
            let (name, required) = (text_of(kids), flag(props, "required"));
            let t = required_mark(&name, required);
            let color = if flag(props, "error") { palette_color("error") } else if disabled { palette_color("text.disabled") } else { palette_color("text.secondary") };
            // a control inside the label (an info button beside a legend's text) is drawn beside it
            let controls: Vec<&Node> = kids.iter().filter(|k| holds_control(std::slice::from_ref(*k))).collect();
            ui.horizontal_wrapped(|ui| {
                // Material UI's FormLabel: body1, 16px on a 23px line (1.4375em)
                let r = ui.label(RichText::new(t).size(16.0).line_height(Some(23.0)).color(color.unwrap_or(ui.visuals().text_color())));
                // shown with the required mark (the label node's value), named without it (its label), as the DOM's
                // aria-hidden asterisk
                if required { ui.ctx().accesskit_node_builder(r.id, |n| n.set_label(name.clone())); }
                // (one floated right, an info button with align="right", sits at the line's end, as CSS floats it)
                for (i, c) in controls.iter().enumerate() {
                    // (its width is the one it took last frame: a right-to-left layout inside a wrapping row would claim
                    // the whole room and leave the parts after the label none)
                    if floats_right(c) {
                        let key = ui.next_auto_id().with(("float", i));
                        let w = ui.data(|d| d.get_temp::<f32>(key)).unwrap_or(40.0);
                        let room = ui.available_size_before_wrap().x;
                        if room.is_finite() && room > w { ui.add_space(room - w); }
                        let start = ui.cursor().min.x;
                        ui.push_id(("control", i), |ui| draw_node(ui, c)).inner?;
                        let took = ui.min_rect().right() - start;
                        if took > 0.0 && (took - w).abs() > 0.5 { ui.data_mut(|d| d.insert_temp(key, took)); ui.ctx().request_repaint(); }
                    } else { ui.push_id(("control", i), |ui| draw_node(ui, c)).inner?; }
                }
                Ok(Some(r))
            }).inner
        }
        "ao-helper" => {
            let t = text_of(kids);
            if t.is_empty() { return Ok(None); }
            let color = if flag(props, "error") { palette_color("error") } else { palette_color("text.secondary") };
            Ok(Some(ui.label(RichText::new(t).small().color(color.unwrap_or(ui.visuals().weak_text_color())))))
        }
        "ao-text" => {
            // its text runs as one line of text, as the browser flows them ("1" and "." are "1."): text, icons, and
            // inline parts holding only text; a visually hidden part takes no room
            let shown: Vec<Node> = kids.iter().filter(|k| !matches!(k, Node::Tag { props, .. } if visually_hidden(props))).cloned().collect();
            let inline_text = |k: &Node| match k { Node::Text(_) => true, Node::Tag { tag, kids, .. } => tag == "ao-icon" || (INLINE.contains(&tag.as_str()) && tag != "button" && kids.iter().all(|c| matches!(c, Node::Text(_)))) };
            if !shown.iter().all(inline_text) { return ui.horizontal_wrapped(|ui| draw_nodes(ui, kids)).inner; }
            let t = text_of(&shown);
            if t.is_empty() { return Ok(None); }
            // its style's vertical margins and minWidth, and its align (Typography's align="center")
            let style = prop(props, "style").cloned().unwrap_or(V::Undef);
            let (mt, mb) = css_block_margins(&style);
            let min_w = match property(&style, &s("minWidth")) { Ok(V::Num(x)) => x as f32, Ok(V::Str(x)) => css_len(&x).unwrap_or(0.0), _ => 0.0 };
            let centred = text(props, "align") == "center";
            let mut rt = typography(&text(props, "variant"), &t);
            // Material UI's text is text.primary unless it names a colour (egui's own label colour is a weaker grey)
            if let Some(c) = palette_color(&text(props, "color")).or_else(|| palette_color("text.primary")) { rt = rt.color(c); }
            // the label centred on its variant's line, then gutterBottom's 0.35em
            let (size, line) = typography_line(&text(props, "variant"));
            ui.add_space(mt);
            let r = if centred || min_w > 0.0 {
                // centred inside its own box (its minWidth, at least its text): taking the whole room would make the room
                // a flex parent measures it at its width, which then never settles
                let text_w = ui.fonts_mut(|f| f.layout_no_wrap(t.clone(), egui::FontId::proportional(size), Color32::WHITE).size().x);
                let w = min_w.max(text_w).max(1.0);
                let pad = if centred { ((w - text_w) / 2.0).max(0.0) } else { 0.0 };
                ui.allocate_ui_with_layout(egui::vec2(w, line), egui::Layout::left_to_right(egui::Align::Center), |ui| { ui.set_min_size(egui::vec2(w, line)); ui.add_space(pad); ui.label(rt) }).inner
            } else { ui.horizontal(|ui| { ui.set_min_height(line); ui.label(rt) }).inner };
            ui.add_space(mb);
            if flag(props, "gutterBottom") { ui.add_space(0.35 * size); }
            if text(props, "tag").len() == 2 && text(props, "tag").starts_with('h') { as_heading(ui, r.id, &t); }
            Ok(None)
        }
        "ao-check" => draw_check(ui, props, kids, None),
        "ao-control-label" => {
            // a checkbox, switch or radio with its label beside it: one widget, so clicking the label toggles it
            let name = kids.iter().filter(|k| find(std::slice::from_ref(*k), "ao-check").is_none()).map(|k| text_of(std::slice::from_ref(k))).collect::<String>();
            let label = required_mark(&name, flag(props, "required"));
            match find(kids, "ao-check") {
                Some(Node::Tag { props: cp, kids: ck, .. }) => {
                    let mut cp = cp.clone(); if disabled { cp.push(("disabled".into(), V::Bool(true))); }
                    let r = draw_check(ui, &cp, ck, Some(label))?;
                    // shown with the required mark, named without it (the DOM's aria-hidden asterisk)
                    if flag(props, "required") { if let Some(r) = &r { let name = name.clone(); ui.ctx().accesskit_node_builder(r.id, |n| n.set_label(name)); } }
                    Ok(r)
                }
                _ => ui.horizontal_wrapped(|ui| draw_nodes(ui, kids)).inner,
            }
        }
        "ao-select" => draw_select(ui, props, kids),
        "ao-option" | "ao-display" | "ao-tip" => Ok(None),
        "ao-icon" => {
            let h = ui.spacing().interact_size.y;
            let (rect, _) = ui.allocate_exact_size(egui::vec2(h, h), egui::Sense::hover());
            let color = palette_color(&text(props, "color")).unwrap_or(ui.visuals().text_color());
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text(props, "glyph"), egui::FontId::proportional(h * 0.8), color);
            Ok(None)
        }
        "ao-tooltip" => {
            let tip = find(kids, "ao-tip").map(|t| if let Node::Tag { kids, .. } = t { text_of(kids) } else { String::new() }).unwrap_or_default();
            let inner = ui.scope(|ui| draw_nodes(ui, kids));
            let r = inner.inner?;
            // styling hook: placed where Popper places Material UI's tooltip (adapters/egui_style.rs)
            crate::adapters::egui_style::tooltip(ui, &inner.response, &tip, &text(props, "placement"));
            Ok(r)
        }
        "ao-chip" => {
            let label = text_of(kids);
            let r = ui.horizontal(|ui| {
                let chip = ui.add_enabled(!disabled, egui::Button::new(label.as_str()).corner_radius(12.0).selected(text(props, "variant") != "outlined"));
                if chip.clicked() { fire(props, "onClick", event(vec![]))?; }
                if matches!(prop(props, "onDelete"), Some(V::Func(_))) {
                    let del = ui.add_enabled(!disabled, egui::Button::new("×").small().frame(false));
                    ui.ctx().accesskit_node_builder(del.id, |n| n.clear_label());
                    if del.clicked() { fire(props, "onDelete", event(vec![]))?; }
                }
                Ok::<_, V>(chip)
            }).inner?;
            Ok(Some(r))
        }
        "ao-alert" => {
            let c = palette_color(&{ let v = text(props, "severity"); if v.is_empty() { "success".into() } else { v } }).unwrap_or(Color32::GRAY);
            egui::Frame::group(ui.style()).stroke(egui::Stroke::new(1.0, c)).show(ui, |ui| ui.vertical(|ui| draw_nodes(ui, kids)).inner).inner
        }
        "ao-summary" => {
            let open = flag(props, "expanded");
            // Material's summary row: the whole width, 48 high, its text at the start and a chevron at the end (drawn, not a
            // font glyph), a rule under it
            let name = text_of(kids);
            let (rect, mut r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 48.0), if disabled { egui::Sense::hover() } else { egui::Sense::click() });
            let label = name.clone();
            r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, !disabled, label.clone()));
            if r.hovered() && !disabled { ui.painter().rect_filled(rect, 0.0, ui.visuals().widgets.hovered.weak_bg_fill.gamma_multiply(0.4)); }
            let color = if disabled { ui.visuals().weak_text_color() } else { palette_color("text.primary").unwrap_or(ui.visuals().text_color()) };
            ui.painter().text(rect.left_center() + egui::vec2(16.0, 0.0), egui::Align2::LEFT_CENTER, &name, egui::FontId::proportional(16.0), color);
            let c = rect.right_center() - egui::vec2(24.0, 0.0);
            let d = if open { -1.0 } else { 1.0 };
            ui.painter().line(vec![c + egui::vec2(-5.0, -2.5 * d), c + egui::vec2(0.0, 2.5 * d), c + egui::vec2(5.0, -2.5 * d)], egui::Stroke::new(1.8, color));
            ui.ctx().accesskit_node_builder(r.id, |n| { n.set_label(name.clone()); n.set_expanded(open); });
            if r.clicked() { fire(props, "onClick", event(vec![]))?; }
            Ok(Some(r))
        }
        // a box's margins above and below it (Material UI's mt / mb system props)
        "ao-margin" => {
            let num = |k: &str| match prop(props, k) { Some(V::Num(x)) => *x as f32, _ => 0.0 };
            let m = |k: &str| num(k).clamp(0.0, 127.0) as i8;
            egui::Frame::NONE.inner_margin(egui::Margin { left: m("left"), right: m("right"), top: m("top"), bottom: m("bottom") }).show(ui, |ui| ui.vertical(|ui| draw_nodes(ui, kids)).inner).inner
        }
        // a 1px rule the whole width, taking its own pixel (a CSS border under a box), not egui's separator with its spacing
        "ao-rule" => {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, 0.0, ui.visuals().widgets.noninteractive.bg_stroke.color);
            Ok(None)
        }
        "ao-collapse" => if flag(props, "in") { ui.vertical(|ui| draw_nodes(ui, kids)).inner } else { Ok(None) },
        "ao-slider" => {
            // one egui slider per thumb, each named by the slider's label and moving over the whole range
            let num = |k: &str, d: f64| match prop(props, k) { Some(V::Num(x)) => *x, _ => d };
            let (min, max, name) = (num("min", 0.0), num("max", 100.0), labelled_name(props));
            let (values, said, many) = slider_thumbs(props);
            let mut first = None;
            for (i, was) in values.iter().enumerate() {
                let mut x = *was;
                let mut slider = egui::Slider::new(&mut x, min..=max);
                if let Some(V::Num(st)) = prop(props, "step") { slider = slider.step_by(*st); }
                let r = ui.push_id(("thumb", i), |ui| ui.add_enabled(!disabled, slider)).inner;
                announce_range(ui, r.id, &name, *was, (min, max), &said[i]);
                if r.changed() { slider_change(props, &values, many, i, x)?; }
                first = first.or(Some(r));
            }
            Ok(first)
        }
        // a table's parts as a reader meets them: the table, its rows, and each row's cells (a th: a column header, or a
        // row header with scope="row"), each a node around what it holds
        t @ ("table" | "tr" | "td" | "th") => {
            use egui::accesskit::Role as R;
            let role = match t { "table" => R::Table, "tr" => R::Row, "td" => R::Cell, _ if text(props, "scope") == "row" => R::RowHeader, _ => R::ColumnHeader };
            // a cell of text only is named by its text as the DOM joins it (inline parts with no space put between)
            let named = if matches!(t, "td" | "th") && !holds_control(kids) { squash(&text_of(kids)) } else { String::new() };
            let inner = |ui: &mut egui::Ui| { let id = ui.unique_id(); ui.ctx().accesskit_node_builder(id, |n| { n.set_role(role); if !named.is_empty() { n.set_label(named.clone()); } }); draw_nodes(ui, kids) };
            // laid out as a table at 100% width with CSS's automatic layout (table_widths); a cell keeps Material's 16px
            // sides and row height and its align (numbers at the end), and a rule runs under each row
            let in_table = TABLES.with(|c| !c.borrow().is_empty());
            match (t, in_table) {
                ("table", _) => {
                    let n = table_columns(kids).max(1);
                    let key = ui.next_auto_id().with("ao-table");
                    let want = ui.data(|d| d.get_temp::<Vec<f32>>(key)).unwrap_or_default();
                    TABLES.with(|c| c.borrow_mut().push(TableAt { widths: table_widths(&want, n, ui.available_width()), want: vec![0.0; n], col: 0, small: text(props, "size") == "small" }));
                    let r = ui.vertical(|ui| { ui.spacing_mut().item_spacing.y = 0.0; inner(ui) }).inner;
                    let seen = TABLES.with(|c| c.borrow_mut().pop()).map(|t| t.want).unwrap_or_default();
                    let moved = seen.len() != want.len() || seen.iter().zip(&want).any(|(a, b)| (a - b).abs() > 0.5);
                    if moved { ui.data_mut(|d| d.insert_temp(key, seen)); ui.ctx().request_repaint(); }
                    r
                }
                ("tr", true) => {
                    TABLES.with(|c| if let Some(t) = c.borrow_mut().last_mut() { t.col = 0; });
                    let row = ui.horizontal_top(|ui| { ui.spacing_mut().item_spacing.x = 0.0; inner(ui) });
                    ui.painter().hline(row.response.rect.x_range(), row.response.rect.bottom() - 0.5, egui::Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color));
                    row.inner
                }
                (_, true) => {
                    let span = match prop(props, "colSpan").or(prop(props, "colspan")) { Some(V::Num(x)) if *x >= 1.0 => *x as usize, Some(V::Str(x)) => x.parse().unwrap_or(1), _ => 1 };
                    let (col, w) = TABLES.with(|c| c.borrow().last().map(|t| (t.col, t.widths.iter().skip(t.col).take(span).sum::<f32>())).unwrap_or((0, 0.0)));
                    TABLES.with(|c| if let Some(t) = c.borrow_mut().last_mut() { t.col += span; });
                    let w = w.floor().max(1.0);
                    // Material UI's row heights with the rule under them: 16 above and under (6 in a small table, size="small")
                    // and a 24 line for a header, 20 for a cell
                    let small = TABLES.with(|c| c.borrow().last().map(|t| t.small).unwrap_or(false));
                    // a padding of its own (CSS's "V H" or "T R B L" in px, or one number) instead of 16 and 6 (the content
                    // still sets the height: a 24 line for a header, 20 for a cell, with the padding above and under)
                    let own: Option<(f32, f32)> = match prop(props, "padding") {
                        Some(V::Num(x)) => Some((*x as f32, *x as f32)),
                        Some(V::Str(x)) => { let v: Vec<f32> = x.split_whitespace().filter_map(|w| w.trim_end_matches("px").parse().ok()).collect(); match v.len() { 1 => Some((v[0], v[0])), 2 | 3 => Some((v[0], v[1])), 4 => Some((v[0], v[3])), _ => None } }
                        _ => None,
                    };
                    let h = match (own, t == "th", small) { (Some((v, _)), th, _) => 2.0 * v + if th { 24.0 } else { 20.0 } + 1.0, (None, true, false) => 56.0, (None, false, false) => 52.0, (None, true, true) => 37.0, (None, false, true) => 33.0 };
                    let (mv, mh) = own.map(|(v, hz)| (v.clamp(0.0, 127.0) as i8, hz.clamp(0.0, 127.0) as i8)).unwrap_or((6, 16));
                    let end = matches!(text(props, "align").as_str(), "right" | "end");
                    let out = ui.allocate_ui_with_layout(egui::vec2(w, h), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_width(w);
                        egui::Frame::NONE.inner_margin(egui::Margin::symmetric(mh, mv)).show(ui, |ui| {
                            ui.set_min_height(h - 2.0 * mv as f32);
                            // its content on one line (a cell of text is its joined text), so its width is what it asks for
                            let layout = if end { egui::Layout::right_to_left(egui::Align::Center) } else { egui::Layout::left_to_right(egui::Align::Center) };
                            let body = ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), h - 2.0 * mv as f32), layout, |ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                if !named.is_empty() {
                                    // a cell of text: its runs as the browser flows them (a <br> breaks the line, a visually
                                    // hidden part shows nothing), Material UI's 14px, a column header in its 500 weight
                                    let id = ui.unique_id(); ui.ctx().accesskit_node_builder(id, |n| { n.set_role(role); n.set_label(named.clone()); });
                                    let color = palette_color("text.primary").unwrap_or(ui.visuals().text_color());
                                    let font = material::weight_font(ui.ctx(), 14.0, if t == "th" { 500 } else { 400 });
                                    // (its lines are Material UI's line height apart: 24 in a header, 20 in a body cell)
                                    ui.label(RichText::new(flow_text(kids)).font(font).color(color).line_height(Some(if t == "th" { 24.0 } else { 20.0 })));
                                    Ok(None)
                                } else { inner(ui) }
                            });
                            (body.response.rect.width(), body.inner)
                        }).inner
                    });
                    let (used, r) = out.inner;
                    // a cell spanning several columns asks nothing of them (as CSS's layout spreads only single cells first)
                    if span == 1 { TABLES.with(|c| if let Some(t) = c.borrow_mut().last_mut() { if let Some(x) = t.want.get_mut(col) { *x = x.max(used + 2.0 * mh as f32); } }); }
                    r
                }
                ("tr", false) => ui.horizontal(inner).inner,
                _ => ui.horizontal_wrapped(inner).inner,
            }
        }
        // a box an ARIA role names (a RadioGroup's div role="radiogroup" ...): a node of that role around what it holds
        t if BLOCK.contains(&t) && container_role(&text(props, "role")).is_some() => ui.vertical(|ui| {
            let role = container_role(&text(props, "role")).unwrap();
            let (id, name) = (ui.unique_id(), text(props, "aria-label"));
            ui.ctx().accesskit_node_builder(id, |n| { n.set_role(role); if !name.is_empty() { n.set_label(name.clone()); } });
            draw_nodes(ui, kids)
        }).inner,
        // a box of chips only (a select of chips, a Stack of them): they wrap along the line, as Material UI's flex-wrap row
        // (a chip is a row of its own, so the next is moved to a new line when the room left won't hold it)
        // (each chip keeps its style's right and bottom margin, as Material UI's flex row spaces them; nothing else)
        t if (BLOCK.contains(&t) || t == "ao-flex") && kids.iter().any(|k| tag_is(k, "ao-chip")) && kids.iter().all(|k| tag_is(k, "ao-chip") || matches!(k, Node::Text(x) if x.trim().is_empty())) => ui.horizontal_wrapped(|ui| {
            let mut first = None;
            let margin = |cp: &[(String, V)], k: &str| match prop(cp, "style").map(|st| property(st, &s(k))) { Some(Ok(V::Num(x))) => x as f32, Some(Ok(V::Str(x))) => css_len(&x).unwrap_or(0.0), _ => 0.0 };
            ui.spacing_mut().item_spacing = egui::vec2(0.0, kids.iter().find_map(|k| if let Node::Tag { props: cp, .. } = k { Some(margin(cp, "marginBottom")) } else { None }).unwrap_or(0.0));
            for (i, k) in kids.iter().filter(|k| tag_is(k, "ao-chip")).enumerate() {
                let Node::Tag { kids: ck, props: cp, .. } = k else { continue };
                let font = egui::TextStyle::Button.resolve(ui.style());
                let right = margin(cp, "marginRight");
                let wide = ui.fonts_mut(|f| f.layout_no_wrap(text_of(ck), font, Color32::WHITE).size().x) + 34.0 + right + if matches!(prop(cp, "onDelete"), Some(V::Func(_))) { 24.0 } else { 0.0 };
                if i > 0 && ui.available_size_before_wrap().x < wide { ui.end_row(); }
                let r = ui.push_id(("chip", i), |ui| draw_node(ui, k)).inner?;
                if right > 0.0 { ui.add_space(right); }
                first = first.take().or(r);
            }
            Ok(first)
        }).inner,
        // a div holding only inline parts (a pagination's page buttons): they flow along the line, as CSS lays inline
        // boxes in a block
        "div" if kids.len() > 1 && kids.iter().all(|k| match k { Node::Text(_) => true, Node::Tag { tag, .. } => INLINE.contains(&tag.as_str()) }) => ui.horizontal_wrapped(|ui| draw_nodes(ui, kids)).inner,
        t if BLOCK.contains(&t) && gap_of(props) > 0.0 => ui.vertical(|ui| draw_gapped(ui, kids, gap_of(props))).inner,
        t if BLOCK.contains(&t) || t == "p" || t == "label" => ui.vertical(|ui| draw_nodes(ui, kids)).inner,
        _ => ui.horizontal_wrapped(|ui| draw_nodes(ui, kids)).inner,
    }
}

/// whether these nodes hold a control anywhere (an input, a button, a design system's part other than an icon)
pub(crate) fn holds_control(nodes: &[Node]) -> bool { nodes.iter().any(|k| match k { Node::Tag { tag, kids, .. } => tag == "input" || tag == "button" || tag == "textarea" || tag == "select" || (tag.starts_with("ao-") && tag != "ao-icon" && tag != "ao-text") || holds_control(kids), _ => false }) }
// a node that is a heading, named by its text
fn as_heading(ui: &egui::Ui, id: egui::Id, name: &str) { let name = name.to_owned(); ui.ctx().accesskit_node_builder(id, |n| { n.set_role(egui::accesskit::Role::Heading); n.set_label(name); }); }
// the AccessKit role of a box's ARIA role attribute (the container roles a design system's parts set)
fn container_role(role: &str) -> Option<egui::accesskit::Role> {
    use egui::accesskit::Role as R;
    Some(match role { "radiogroup" => R::RadioGroup, "group" => R::Group, "list" => R::List, "listbox" => R::ListBox, "toolbar" => R::Toolbar, "tablist" => R::TabList, "region" => R::Region, "table" => R::Table, "row" => R::Row, _ => return None })
}
// a fieldset (FormControl component="fieldset"): a group named by its legend (the ao-label), its controls each named by
// their own labels, as the DOM's fieldset and legend are read
pub(crate) fn draw_fieldset(ui: &mut egui::Ui, kids: &[Node], gap: f32) -> Result<Option<Response>, V> {
    ui.vertical(|ui| {
        let group = ui.unique_id();
        let (mut legend, mut first) = (None::<Response>, None::<Response>);
        let mut shown = 0;
        for (i, k) in kids.iter().enumerate() {
            if matches!(k, Node::Text(t) if t.trim().is_empty()) { continue; }
            if shown > 0 { ui.add_space(gap); }
            shown += 1;
            let r = ui.push_id(i, |ui| draw_node(ui, k)).inner?;
            if tag_is(k, "ao-label") { legend = legend.or(r); } else if first.is_none() { first = r; }
        }
        let by = legend.map(|l| l.id.accesskit_id());
        ui.ctx().accesskit_node_builder(group, |n| { n.set_role(egui::accesskit::Role::Group); if let Some(by) = by { n.push_labelled_by(by); } });
        Ok(first)
    }).inner
}
// a labelled field: label (with the required mark), the control, helper or error text; the control is labelled by the
// label and tells a screen reader it is required, invalid and why (egui-field-helpers' announce_field)
pub(crate) fn draw_field(ui: &mut egui::Ui, props: &[(String, V)], kids: &[Node]) -> Result<Option<Response>, V> {
    if text(props, "component") == "fieldset" { return draw_fieldset(ui, kids, gap_of(props)); }
    ui.vertical(|ui| {
        let (mut label, mut control, mut helper) = (None::<Response>, None::<Response>, None::<(Response, String)>);
        for (i, k) in kids.iter().enumerate() {
            let r = ui.push_id(i, |ui| draw_node(ui, k)).inner?;
            match k {
                Node::Tag { tag, .. } if tag == "ao-label" => label = label.or(r),
                Node::Tag { tag, kids: hk, .. } if tag == "ao-helper" => { if let Some(r) = r { helper = Some((r, text_of(hk))); } }
                _ => if control.is_none() { control = r; },
            }
        }
        if let Some(c) = &control {
            if let Some(l) = &label { c.clone().labelled_by(l.id); }
            let help = helper.as_ref().map(|(_, t)| t.as_str());
            let error = flag(props, "error");
            announce_field(ui, c, flag(props, "required"), if error { Some(help.unwrap_or("")) } else { None }, help, if error { helper.as_ref().map(|(r, _)| r.id) } else { None });
        }
        Ok(control)
    }).inner
}

// a checkbox, switch or radio; `label` (from an ao-control-label) stands for its own text
pub(crate) fn draw_check(ui: &mut egui::Ui, props: &[(String, V)], kids: &[Node], label: Option<String>) -> Result<Option<Response>, V> {
    let kind = text(props, "kind");
    let label = label.unwrap_or_else(|| { let t = text_of(kids); if t.is_empty() { text(props, "aria-label") } else { t } });
    let enabled = !flag(props, "disabled");
    let was = flag(props, "checked");
    let mut on = was;
    let r = match kind.as_str() {
        "radio" => { let r = ui.add_enabled(enabled, egui::RadioButton::new(on, label.as_str())); if r.clicked() && !was { on = true; } r }
        "switch" => switch(ui, &mut on, &label, enabled),
        _ => ui.add_enabled(enabled, egui::Checkbox::new(&mut on, label.as_str())),
    };
    check_validity(ui, &r, props, was);
    if on != was { fire(props, "onChange", control_event(props, vec![("checked", V::Bool(on)), ("type", s(if kind == "radio" { "radio" } else { "checkbox" })), ("value", prop(props, "value").cloned().unwrap_or(s("on")))]))?; }
    Ok(Some(r))
}
// a required checkbox or switch that isn't checked is invalid, as the DOM's constraint validation says (a required
// checkbox must be checked); so is one the element calls invalid (aria-invalid)
pub(crate) fn check_validity(ui: &egui::Ui, r: &Response, props: &[(String, V)], checked: bool) {
    let invalid = (flag(props, "required") && !checked && text(props, "kind") != "radio") || text(props, "aria-invalid") == "true";
    if invalid { ui.ctx().accesskit_node_builder(r.id, |n| n.set_invalid(egui::accesskit::Invalid::True)); }
}

// a switch: a track and thumb, then the label, as one widget a screen reader hears as a checkbox
fn switch(ui: &mut egui::Ui, on: &mut bool, label: &str, enabled: bool) -> Response {
    let galley = egui::WidgetText::from(label).into_galley(ui, None, f32::INFINITY, egui::TextStyle::Button);
    let h = ui.spacing().interact_size.y;
    let track = egui::vec2(h * 1.8, h * 0.6);
    let size = egui::vec2(track.x + if label.is_empty() { 0.0 } else { ui.spacing().item_spacing.x + galley.size().x }, h.max(galley.size().y));
    let (rect, mut r) = ui.allocate_exact_size(size, if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    if enabled && r.clicked() { *on = !*on; r.mark_changed(); }
    let (on_now, lab) = (*on, label.to_owned());
    r.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::CheckBox, enabled, on_now, &lab));
    if ui.is_rect_visible(rect) {
        let t = ui.ctx().animate_bool(r.id, *on);
        let track_rect = egui::Rect::from_min_size(egui::pos2(rect.left(), rect.center().y - track.y / 2.0), track);
        let primary = palette_color("primary").unwrap_or(Color32::LIGHT_BLUE);
        let fill = if *on { primary.gamma_multiply(0.5) } else { ui.visuals().widgets.inactive.bg_fill };
        ui.painter().rect_filled(track_rect, track.y / 2.0, fill);
        let x = egui::lerp(track_rect.left() + track.y / 2.0..=track_rect.right() - track.y / 2.0, t);
        ui.painter().circle_filled(egui::pos2(x, track_rect.center().y), h * 0.4, if *on { primary } else { ui.visuals().widgets.inactive.fg_stroke.color });
        let color = if enabled { ui.visuals().text_color() } else { ui.visuals().weak_text_color() };
        ui.painter().galley(egui::pos2(track_rect.right() + ui.spacing().item_spacing.x, rect.center().y - galley.size().y / 2.0), galley, color);
    }
    r
}

// a select over raw values: shows the chosen option's text (or what ao-display renders), lists the ao-option nodes;
// a pick fires onChange with target.value the option's own value (an array of them when multiple)
pub(crate) fn draw_select(ui: &mut egui::Ui, props: &[(String, V)], kids: &[Node]) -> Result<Option<Response>, V> {
    let value = prop(props, "value").cloned().unwrap_or(V::Undef);
    let multiple = flag(props, "multiple");
    let chosen: Vec<V> = match &value { V::Arr(a) if multiple => a.borrow().clone(), _ => vec![] };
    let mut opts = vec![]; all(kids, "ao-option", &mut opts);
    let options: Vec<(V, String, bool)> = opts.iter().filter_map(|o| if let Node::Tag { props, kids, .. } = o { Some((prop(props, "value").cloned().unwrap_or(V::Undef), text_of(kids), flag(props, "disabled"))) } else { None }).collect();
    let is_on = |v: &V| if multiple { chosen.iter().any(|c| same_option(c, v)) } else { same_option(&value, v) };
    let shown = match find(kids, "ao-display") {
        Some(Node::Tag { kids, .. }) => text_of(kids),
        _ => options.iter().filter(|(v, _, _)| is_on(v)).map(|(_, t, _)| t.clone()).collect::<Vec<_>>().join(", "),
    };
    let mut picked = None;
    let enabled = !flag(props, "disabled");
    let r = ui.add_enabled_ui(enabled, |ui| egui::ComboBox::from_id_salt("ao-select").selected_text(shown).show_ui(ui, |ui| {
        // a pick closes the list (an assistive technology's click too, which isn't a pointer click), but for a multiple
        // select, which stays open as Material UI's does
        for (v, t, off) in &options { if ui.add_enabled(!off, egui::Button::selectable(is_on(v), t.as_str())).clicked() { picked = Some(v.clone()); if !multiple { ui.close(); } } }
    }).response).inner;
    if let Some(v) = picked {
        let next = if multiple { let mut xs = chosen.clone(); match xs.iter().position(|c| same_option(c, &v)) { Some(i) => { xs.remove(i); } None => xs.push(v) } arr(xs) } else { v };
        fire(props, "onChange", control_event(props, vec![("value", next)]))?;
    }
    Ok(Some(r))
}


// ---- what a screen reader hears: the AccessKit tree of a frame -----------------------------------------------------
// Two readings of one tree. The text rows ([role, text, states]: the text a person sees, for holding the drawing to the
// DOM's shown text) and the ARIA rows (the shape a browser's accessibility tree gives, one per control: role, name,
// value, description, checked, required, invalid, disabled, expanded, selected, valuemin, valuemax, valuetext), so the
// same screen read in Chromium and drawn by egui compares field by field.
use egui::accesskit::{self as ak, NodeId, Role};
type Nodes = std::collections::HashMap<NodeId, ak::Node>;
type Row = (NodeId, String, String, String);
// one frame's tree: the nodes and the order a reader walks them (depth first from the root)
struct Tree { nodes: Nodes, order: Vec<NodeId> }
fn frame(ctx: &egui::Context, root: &V, events: Vec<egui::Event>) -> Result<Tree, V> { frame_again(ctx, root, events).map(|(t, _)| t) }
// frames with no input until the screen stops asking for one at once (an area sizes itself on the frame it opens, a
// menu shows its items on the next), at most SETTLE_FRAMES: the tree a person sees once the screen is still
const SETTLE_FRAMES: usize = 4;
fn settle(ctx: &egui::Context, root: &V) -> Result<Tree, V> {
    let (mut tree, mut again) = frame_again(ctx, root, vec![])?;
    for _ in 1..SETTLE_FRAMES { if !again { break; } (tree, again) = frame_again(ctx, root, vec![])?; }
    Ok(tree)
}
// one frame's tree, and whether egui asked for the next frame at once
fn frame_again(ctx: &egui::Context, root: &V, events: Vec<egui::Event>) -> Result<(Tree, bool), V> {
    let mut err = None;
    let screen = PICTURE.with(|p| p.borrow().as_ref().map(|p| egui::Rect::from_min_size(egui::Pos2::ZERO, p.size)));
    let input = egui::RawInput { events, screen_rect: screen, ..Default::default() };
    // the comparison page's body margin (16px, adapters/gates/material3/build.mjs), so the drawing sits where the page's does
    // (the page in a Ui of its own, hidden from assistive technology while a modal overlay is open: adapters/overlay.rs)
    crate::adapters::overlay::begin_frame();
    let mut out = ctx.run_ui(input, |ui| { egui::Frame::NONE.inner_margin(16).show(ui, |ui| { ui.scope(|ui| { crate::adapters::overlay::hide_page(ui); if let Err(e) = draw(ui, root) { err = Some(e); } }); }); });
    if let Some(e) = err { return Err(e); }
    let again = out.viewport_output.values().any(|v| v.repaint_delay.is_zero());
    PICTURE.with(|p| if let Some(p) = p.borrow_mut().as_mut() { p.keep(&out); });
    out.textures_delta.clear(); // headless frames have no renderer to free textures
    let tree = tree_of(out);
    Ok((tree, again))
}
// the first node in reading order that `ok` accepts
fn t_order_first(t: &Tree, ok: impl Fn(&ak::Node) -> bool) -> Option<NodeId> { t.order.iter().copied().find(|id| ok(&t.nodes[id])) }
fn tree_of(out: egui::FullOutput) -> Tree {
    let mut tree = Tree { nodes: Nodes::new(), order: vec![] };
    let Some(update) = out.platform_output.accesskit_update else { return tree };
    tree.nodes = update.nodes.iter().cloned().collect();
    fn walk(id: NodeId, nodes: &Nodes, order: &mut Vec<NodeId>) {
        let Some(nd) = nodes.get(&id) else { return };
        // a hidden node hides what it holds (aria-hidden), as a modal overlay hides the page
        if nd.is_hidden() { return; }
        order.push(id);
        for c in nd.children() { walk(*c, nodes, order); }
    }
    if let Some(t) = update.tree.as_ref() { walk(t.root, &tree.nodes, &mut tree.order); }
    tree
}
// the text rows: a TextRun repeats its label's text (the label row stands for both); an empty text shows nothing (an
// empty field, a checkbox with its label elsewhere), as a DOM's empty text shows nothing
const TEXT_NODE: &str = "text node";
thread_local! {
    // the element whose children are being drawn (0: the screen's root), and the last number given one
    static HOLDER: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static NEXT_HOLDER: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}
// each element's own text as testing-library's text queries read it: its text nodes joined (`missing-{scope}` is the
// texts "missing-" and "type", read as "missing-type"), or a part's own label or a control's name. Text nodes are
// marked with the element holding them when drawn, so they are joined by holder and never found alone
fn own_texts(t: &Tree) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = vec![];
    let mut by_holder: Vec<(String, usize)> = vec![];
    for id in &t.order {
        let nd = &t.nodes[id];
        if nd.role() == Role::TextRun { continue; }
        let shown = if nd.role() == Role::Label { nd.value().or(nd.label()) } else { nd.label().or(nd.value()) }.map(|x| x.to_string()).unwrap_or_default();
        if let Some(holder) = nd.author_id().and_then(|a| a.strip_prefix(TEXT_NODE)) {
            match by_holder.iter().find(|(h, _)| h == holder) {
                Some((_, at)) => out[*at].1.push_str(&shown),
                None => { by_holder.push((holder.to_string(), out.len())); out.push(("Label".into(), shown)); }
            }
            continue;
        }
        if !shown.is_empty() { out.push((format!("{:?}", nd.role()), shown)); }
    }
    out.retain(|(_, t)| !t.is_empty());
    out
}
fn text_rows(t: &Tree) -> Vec<Row> {
    t.order.iter().filter_map(|id| {
        let nd = &t.nodes[id];
        if nd.role() == Role::TextRun { return None; }
        // a label node's shown text is its value (its label, when set, is the name it gives what it labels)
        let (label, value) = (nd.label().map(|x| x.to_string()), nd.value().map(|x| x.to_string()));
        let text = if nd.role() == Role::Label { value.or(label) } else { label.or(value) }.filter(|x| !x.is_empty())?;
        Some((*id, format!("{:?}", nd.role()), text, states(nd)))
    }).collect()
}
// what a screen reader hears beside the text: required, invalid, disabled, checked (space-separated, in that order)
fn states(nd: &ak::Node) -> String {
    let mut st = vec![];
    if nd.is_required() { st.push("required"); }
    if nd.invalid().is_some() { st.push("invalid"); }
    if nd.is_disabled() { st.push("disabled"); }
    if nd.toggled() == Some(ak::Toggled::True) { st.push("checked"); }
    st.join(" ")
}
fn rows_value(rows: &[Row]) -> V { arr(rows.iter().map(|(_, r, t, st)| arr(vec![s(r), s(t), s(st)])).collect()) }

/// The ARIA role a browser gives the control AccessKit calls `role`; None: not a row (text, layout, an image ...),
/// as Chromium's tree is read (adapters/gates/material3/run.mjs rowsFromAxTree: only controls and fields are rows)
pub fn aria_role(role: Role) -> Option<&'static str> {
    Some(match role {
        Role::TextInput | Role::MultilineTextInput | Role::EmailInput | Role::PasswordInput | Role::PhoneNumberInput | Role::UrlInput => "textbox",
        Role::SearchInput => "searchbox",
        Role::NumberInput | Role::SpinButton => "spinbutton",
        Role::ComboBox | Role::EditableComboBox => "combobox",
        Role::ListBox => "listbox",
        Role::ListBoxOption | Role::MenuListOption => "option",
        Role::CheckBox => "checkbox",
        Role::Switch => "switch",
        Role::RadioButton => "radio",
        Role::RadioGroup => "radiogroup",
        Role::Slider => "slider",
        Role::Button | Role::DefaultButton => "button",
        Role::Tab => "tab",
        Role::Dialog | Role::AlertDialog => "dialog",
        Role::Alert => "alert",
        Role::Tooltip => "tooltip",
        Role::Table | Role::Grid | Role::TreeGrid => "table",
        Role::ColumnHeader => "columnheader",
        Role::RowHeader => "rowheader",
        Role::Cell | Role::GridCell => "cell",
        Role::Row => "row",
        Role::Group => "group",
        Role::Heading => "heading",
        _ => return None,
    })
}
// the text a node stands for when another names or describes it by reference: its label, else its value, else its
// children's text
fn text_by(id: NodeId, nodes: &Nodes, depth: usize) -> String {
    let Some(nd) = nodes.get(&id) else { return String::new() };
    // a control that holds a value stands for its value, not its name (accessible name computation, step 2E)
    if matches!(aria_role(nd.role()), Some("textbox" | "searchbox" | "combobox" | "listbox" | "spinbutton" | "slider")) && depth > 0 {
        return match nd.role() { Role::Slider => nd.numeric_value().map(num_text).unwrap_or_default(), _ => nd.value().map(|v| v.to_string()).unwrap_or_default() };
    }
    if let Some(l) = nd.label().filter(|x| !x.is_empty()) { return l.to_string(); }
    if let Some(v) = nd.value().filter(|x| !x.is_empty()) { return v.to_string(); }
    // deep enough for a design system's nested boxes (a cell holding a grid of fields); only a guard against cycles
    if depth > 64 { return String::new(); }
    nd.children().iter().map(|c| text_by(*c, nodes, depth + 1)).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ")
}
fn joined(ids: &[NodeId], nodes: &Nodes) -> String { ids.iter().map(|i| text_by(*i, nodes, 0)).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ") }
fn squash(t: &str) -> String { t.split_whitespace().collect::<Vec<_>>().join(" ") }
// the accessible name: its own label, else the nodes labelling it
fn aria_name(nd: &ak::Node, nodes: &Nodes) -> String { squash(&match nd.label().filter(|x| !x.is_empty()) { Some(l) => l.to_string(), None => joined(nd.labelled_by(), nodes) }) }
// a number as JavaScript writes it (String(x))
fn num_text(x: f64) -> String { to_str(&n(x)).unwrap_or_default() }

/// one ARIA row per control of the frame, in tree order: [{role, name, value?, description?, checked?, required?,
/// invalid?, disabled?, expanded?, selected?, valuemin?, valuemax?, valuetext?}]; a state is there only when it holds
fn aria_rows(t: &Tree) -> Vec<(NodeId, V)> {
    let mut out = vec![];
    for id in &t.order {
        let nd = &t.nodes[id];
        if nd.is_hidden() { continue; }
        let Some(role) = aria_role(nd.role()) else { continue };
        // a cell or header with no name of its own is named by what it holds (ARIA's name from contents)
        let name = match aria_name(nd, &t.nodes) { x if x.is_empty() && matches!(role, "cell" | "columnheader" | "rowheader") => squash(&text_by(*id, &t.nodes, 0)), x => x };
        if matches!(role, "group" | "row" | "cell") && name.is_empty() { continue; }
        let mut row: Vec<(&str, V)> = vec![("role", s(role)), ("name", s(&name))];
        let ranged = matches!(role, "slider" | "spinbutton");
        let text = nd.value().map(|v| v.to_string()).filter(|v| !v.is_empty());
        // a slider's value is its number; a spin button's, like a field's, its text (Chromium's value for both)
        let value = match (role, nd.numeric_value()) { ("slider", Some(x)) => Some(num_text(x)), _ => text.clone() };
        if let Some(v) = value.filter(|_| role != "checkbox" && role != "radio" && role != "switch" && role != "button") { row.push(("value", s(&v))); }
        let described = joined(nd.described_by(), &t.nodes);
        let description = if described.is_empty() { nd.description().map(|d| d.to_string()).unwrap_or_default() } else { described };
        if !squash(&description).is_empty() { row.push(("description", s(&squash(&description)))); }
        // a picked option is selected, not checked (aria-selected; egui-material3 marks it as toggled)
        let picks = matches!(role, "option" | "tab" | "treeitem");
        match nd.toggled() { Some(ak::Toggled::True) if picks => if nd.is_selected() != Some(true) { row.push(("selected", V::Bool(true))) }, Some(ak::Toggled::True) => row.push(("checked", V::Bool(true))), Some(ak::Toggled::Mixed) => row.push(("checked", s("mixed"))), _ => {} }
        if nd.is_required() { row.push(("required", V::Bool(true))); }
        if nd.invalid().is_some() { row.push(("invalid", V::Bool(true))); }
        if nd.is_disabled() { row.push(("disabled", V::Bool(true))); }
        if nd.is_expanded() == Some(true) { row.push(("expanded", V::Bool(true))); }
        if nd.is_selected() == Some(true) { row.push(("selected", V::Bool(true))); }
        if ranged {
            if let Some(x) = nd.min_numeric_value() { row.push(("valuemin", n(x))); }
            if let Some(x) = nd.max_numeric_value() { row.push(("valuemax", n(x))); }
            // the value as text: a spin button's text (empty when it holds none), a slider's text else its number
            let said = text.clone().or_else(|| nd.numeric_value().map(num_text));
            if role == "spinbutton" { row.push(("valuetext", s(&said.unwrap_or_default()))); } else if let Some(v) = said { row.push(("valuetext", s(&v))); }
        }
        out.push((*id, obj(row)));
    }
    out
}
fn aria_value(rows: &[(NodeId, V)]) -> V { arr(rows.iter().map(|(_, r)| r.clone()).collect()) }
// the control a person means: by its ARIA role and exact name, else the first of that role whose name starts with it
// the nth control (from 0, in reading order) with exactly this ARIA role and name
fn find_aria_nth(t: &Tree, role: &str, name: &str, nth: usize) -> Result<NodeId, V> {
    let rows = aria_rows(t);
    let field_of = |r: &V, k: &str| to_str(&property(r, &s(k)).unwrap_or(V::Undef)).unwrap_or_default();
    let same: Vec<NodeId> = rows.iter().filter(|(_, r)| field_of(r, "role") == role && field_of(r, "name") == name).map(|(id, _)| *id).collect();
    same.get(nth).copied().ok_or_else(|| s(&format!("no {role} named {name:?} number {nth} ({} of them)", same.len())))
}
fn find_aria(t: &Tree, role: &str, name: &str) -> Result<NodeId, V> {
    let rows = aria_rows(t);
    let name_of = |r: &V| to_str(&property(r, &s("name")).unwrap_or(V::Undef)).unwrap_or_default();
    let role_of = |r: &V| to_str(&property(r, &s("role")).unwrap_or(V::Undef)).unwrap_or_default();
    let of_role: Vec<&(NodeId, V)> = rows.iter().filter(|(_, r)| role_of(r) == role).collect();
    of_role.iter().find(|(_, r)| name_of(r) == name).or_else(|| of_role.iter().find(|(_, r)| name_of(r).starts_with(name))).map(|(id, _)| *id)
        .ok_or_else(|| s(&format!("no {role} named {name:?} (of that role: {:?})", of_role.iter().map(|(_, r)| name_of(r)).collect::<Vec<_>>())))
}

/// the AccessKit tree of one frame drawing `root`, in tree order, as [role, text, states] rows (text: label or value)
pub fn accessibility(root: &V) -> Result<V, V> { drive(root, &[]) }

// ---- what a person sees: the frame's drawing, for pictures -----------------------------------------------------------
// The last settled frame's shapes, tessellated as egui's own painters do, and the textures egui handed out (the font
// atlas, images), kept up to date from every frame's delta. A host paints the meshes (premultiplied sRGBA vertices,
// textures by id) to get the same picture an egui backend shows; nothing here draws pixels itself.
fn num_of(v: Option<&V>) -> f64 { match v { Some(V::Num(x)) => *x, _ => 0.0 } }
struct Picture { size: egui::Vec2, shapes: Vec<egui::epaint::ClippedShape>, ppp: f32, textures: std::collections::HashMap<egui::TextureId, egui::ColorImage>, changed: std::collections::HashSet<egui::TextureId> }
thread_local! { static PICTURE: std::cell::RefCell<Option<Picture>> = const { std::cell::RefCell::new(None) }; }
impl Picture {
    fn new(w: f32, h: f32) -> Self { Picture { size: egui::vec2(w, h), shapes: vec![], ppp: 1.0, textures: Default::default(), changed: Default::default() } }
    fn keep(&mut self, out: &egui::FullOutput) {
        for (id, deltas) in &out.textures_delta.set {
            for d in deltas {
                let egui::epaint::ImageData::Color(img) = &d.image;
                match d.pos {
                    None => { self.textures.insert(*id, (**img).clone()); }
                    Some([x, y]) => if let Some(t) = self.textures.get_mut(id) {
                        let (tw, th) = (t.width(), t.height()); for row in 0..img.height() { for col in 0..img.width() { if x + col < tw && y + row < th { t[(x + col, y + row)] = img[(col, row)]; } } }
                    },
                }
                self.changed.insert(*id);
            }
        }
        self.shapes = out.shapes.clone();
        self.ppp = out.pixels_per_point;
    }
    // {w, h, ppp, meshes: [{clip: [x0, y0, x1, y1], texture, indices (u32 LE, base64), vertices (x, y, u, v as f32 LE
    // then rgba bytes, base64)}], textures: {<id>: {w, h, rgba (base64)}} (only those changed since the last answer)}
    fn value(&mut self, ctx: &egui::Context) -> V {
        let prims = ctx.tessellate(self.shapes.clone(), self.ppp);
        let meshes = prims.into_iter().filter_map(|p| match p.primitive {
            egui::epaint::Primitive::Mesh(m) => {
                let mut idx = Vec::with_capacity(m.indices.len() * 4); for i in &m.indices { idx.extend_from_slice(&i.to_le_bytes()); }
                let mut vx = Vec::with_capacity(m.vertices.len() * 20);
                for v in &m.vertices { for f in [v.pos.x, v.pos.y, v.uv.x, v.uv.y] { vx.extend_from_slice(&f.to_le_bytes()); } vx.extend_from_slice(&v.color.to_array()); }
                let r = p.clip_rect;
                Some(obj(vec![("clip", arr(vec![n(r.min.x as f64), n(r.min.y as f64), n(r.max.x as f64), n(r.max.y as f64)])), ("texture", s(&texture_key(m.texture_id))), ("indices", s(&base64(&idx))), ("vertices", s(&base64(&vx)))]))
            }
            _ => None,
        }).collect();
        let mut textures = Obj::default();
        for id in std::mem::take(&mut self.changed) {
            if let Some(t) = self.textures.get(&id) {
                // width/height and (x, y) indexing read a ColorImage the same way in egui 0.37 and 0.38 (0.38 made its fields private)
                let (w, h) = (t.width(), t.height());
                let bytes: Vec<u8> = (0..h).flat_map(|y| (0..w).flat_map(move |x| t[(x, y)].to_array())).collect();
                textures.set(&texture_key(id), obj(vec![("w", n(w as f64)), ("h", n(h as f64)), ("rgba", s(&base64(&bytes)))]));
            }
        }
        obj(vec![("w", n(self.size.x as f64)), ("h", n(self.size.y as f64)), ("ppp", n(self.ppp as f64)), ("meshes", arr(meshes)), ("textures", V::Obj(std::rc::Rc::new(crate::rt::Marked::new(textures))))])
    }
}
/// a picture of what `draw` paints on a w x h screen after at least `frames` frames and then until egui asks for no
/// next frame at once (animations settled; at most SETTLE_FRAMES more), answered as pictures are answered here (shells
/// other than the React one use it: adapters/page_egui.rs)
pub fn picture_of(w: f32, h: f32, frames: usize, mut draw: impl FnMut(&mut egui::Ui)) -> Result<V, V> {
    let ctx = egui::Context::default();
    let mut pic = Picture::new(w, h);
    for i in 0..frames.max(1) + SETTLE_FRAMES {
        // half a second a frame, so fades and other animations finish
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, pic.size)), time: Some(i as f64 * 0.5), ..Default::default() };
        let out = ctx.run_ui(input, |ui| draw(ui));
        pic.keep(&out);
        if i + 1 >= frames.max(1) && !out.viewport_output.values().any(|v| v.repaint_delay.is_zero()) { break; }
    }
    Ok(pic.value(&ctx))
}
fn texture_key(id: egui::TextureId) -> String { match id { egui::TextureId::Managed(i) => format!("m{i}"), egui::TextureId::User(i) => format!("u{i}") } }
fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let b = [c[0], *c.get(1).unwrap_or(&0), *c.get(2).unwrap_or(&0)];
        let x = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        for i in 0..4 { out.push(if i <= c.len() { T[((x >> (18 - 6 * i)) & 63) as usize] as char } else { '=' }); }
    }
    out
}

/// Draw `root`, then do each step as a person would through the accessibility tree; answers the rows after the first
/// frame and after each step (one frame per step, then frames until the screen is still, so the handler's state change
/// is drawn).
/// Steps by what a control shows (text rows): ["click", text] clicks the widget showing text, ["type", text, typed]
/// focuses it and types (a field showing text first; "" finds the first empty field), ["pick", text, option] opens the
/// select showing text and clicks the option showing option.
/// Steps by role and name (a screen file's steps, as a screen reader finds a control): ["click", role, name],
/// ["type", role, name, text] (replaces the text; "" empties it), ["key", role, name, key] (focuses it and presses a
/// key named as egui names keys: ArrowRight, Enter, Space ...).
/// Drag and drop (adapters/dnd_egui.rs): ["drag", text] presses on what shows text and moves past the drag distance,
/// ["over", text] moves the pointer onto it, ["drop", text] releases there, ["key", text, key] focuses the drag source
/// showing text and presses key (Space, Enter, ArrowDown, Escape ...: keyboard sorting). Areas with no name of their own
/// (a colour area) are found by the id their widget gives them: ["slide", part, x, y] presses at (x, y) from its top
/// left corner and lets go, ["press", part, key] focuses it and presses key.
/// A leading step that is an object sets how the rows read: {rows: "aria"} answers ARIA rows (aria_rows) for each frame.
pub fn drive(root: &V, steps: &[V]) -> Result<V, V> {
    crate::adapters::dnd::reset();
    let answer = drive_frames(root, steps);
    PICTURE.with(|p| *p.borrow_mut() = None);
    crate::adapters::react::unmount_root(crate::adapters::react::root_key(root))?;
    crate::adapters::dnd::reset();
    crate::adapters::dnd_egui::reset();
    answer
}
/// test.find (convert/src/package/test-lowering.mjs): what a test looks for on the drawn screen, by meaning: the element
/// drawn to rest as a screen reader reads it (the ARIA rows drive answers), each row that holds the meaning
/// {role?, state?, named?, labelled?}: that role, that state ("invalid", "checked", "disabled", "required", ...), a name
/// that isn't empty, a shown label naming it (labelled by another node, not a label of its own). In reading order.
pub fn find_by_meaning(root: &V, meaning: &V) -> Result<Vec<V>, V> {
    let field = |o: &V, k: &str| property(o, &s(k)).unwrap_or(V::Undef);
    let (role, state) = (field(meaning, "role"), field(meaning, "state"));
    let (named, labelled) = (crate::rt::truthy(&field(meaning, "named")), crate::rt::truthy(&field(meaning, "labelled")));
    crate::adapters::dnd::reset();
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    material::setup(&ctx);
    let found = settle(&ctx, root).map(|tree| aria_rows(&tree).into_iter().filter(|(id, r)| {
        (matches!(role, V::Undef) || to_str(&field(r, "role")).ok() == to_str(&role).ok())
            && (matches!(state, V::Undef) || to_str(&state).map(|k| crate::rt::truthy(&field(r, &k))).unwrap_or(false))
            && (!named || !to_str(&field(r, "name")).unwrap_or_default().is_empty())
            && (!labelled || !tree.nodes[id].labelled_by().is_empty())
    }).map(|(_, r)| r).collect());
    crate::adapters::react::unmount()?;
    crate::adapters::dnd::reset();
    crate::adapters::dnd_egui::reset();
    found
}
/// test.find-text (convert/src/package/test-lowering.mjs): what a test finds on the drawn screen by its text, as
/// testing-library's text queries find an element by its own text: each node a screen reader reads that text from (a
/// label's shown text, a control's name or value), spaces squashed and the ends trimmed on both sides. Each is
/// {role, name} (AccessKit's role, the text), in reading order.
pub fn find_by_text(root: &V, text: &V) -> Result<Vec<V>, V> {
    let want = squash(&to_str(text)?);
    crate::adapters::dnd::reset();
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    material::setup(&ctx);
    let found = settle(&ctx, root).map(|tree| own_texts(&tree).into_iter().filter(|(_, t)| squash(t) == want)
        .map(|(role, t)| obj(vec![("role", s(&role)), ("name", s(&t))])).collect());
    crate::adapters::react::unmount()?;
    crate::adapters::dnd::reset();
    crate::adapters::dnd_egui::reset();
    found
}
fn action(id: NodeId, action: ak::Action) -> egui::Event { egui::Event::AccessKitActionRequest(ak::ActionRequest { action, target_tree: ak::TreeId::ROOT, target_node: id, data: None }) }
fn key(key: egui::Key, modifiers: egui::Modifiers) -> Vec<egui::Event> {
    vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }, egui::Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers }]
}
fn center(nodes: &Nodes, id: NodeId) -> Option<(egui::Pos2, f32)> {
    let b = nodes.get(&id)?.bounds()?;
    Some((egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32), ((b.x1 - b.x0) / 2.0) as f32))
}
fn drive_frames(root: &V, steps: &[V]) -> Result<V, V> {
    let (aria, picture, steps) = match steps.first() {
        Some(o @ V::Obj(_)) => (to_str(&property(o, &s("rows")).unwrap_or(V::Undef)).unwrap_or_default() == "aria", match property(o, &s("picture")).unwrap_or(V::Undef) { V::Arr(a) => { let a = a.borrow(); Some((num_of(a.first()), num_of(a.get(1)))) } V::Bool(true) => Some((1000.0, 900.0)), _ => None }, &steps[1..]),
        _ => (false, None, steps),
    };
    // {picture: [w, h]} (or true: 1000 x 900) draws on a screen that size and answers {rows, picture} per frame
    PICTURE.with(|p| *p.borrow_mut() = picture.map(|(w, h)| Picture::new(w as f32, h as f32)));
    let answer_rows = |t: &Tree| if aria { aria_value(&aria_rows(t)) } else { rows_value(&text_rows(t)) };
    let ctx = egui::Context::default();
    // with a picture: each ARIA row's box on the screen too ([x, y, w, h] in points), for holding layout to the DOM's
    let boxes = |t: &Tree| arr(aria_rows(t).iter().map(|(id, _)| match t.nodes[id].bounds() { Some(b) => { let ppp = ctx.pixels_per_point() as f64; arr(vec![n(b.x0 / ppp), n(b.y0 / ppp), n((b.x1 - b.x0) / ppp), n((b.y1 - b.y0) / ppp)]) } None => V::Null }).collect());
    let answer = |t: &Tree| if picture.is_some() { obj(vec![("rows", answer_rows(t)), ("boxes", if aria { boxes(t) } else { V::Null }), ("theme", theme_roles(&ctx)), ("picture", PICTURE.with(|p| p.borrow_mut().as_mut().map(|p| p.value(&ctx)).unwrap_or(V::Undef)))]) } else { answer_rows(t) };
    ctx.enable_accesskit();
    material::setup(&ctx);
    let mut tree = settle(&ctx, root)?;
    let mut answers = vec![answer(&tree)];
    let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let pressed = |key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
    for step in steps {
        let parts = match step { V::Arr(a) => a.borrow().iter().cloned().collect::<Vec<_>>(), _ => vec![] };
        let part = |i: usize| parts.get(i).map(|v| to_str(v).unwrap_or_default()).unwrap_or_default();
        let kind = part(0);
        // drag and drop by role and name too: ["drag" | "over" | "glide" | "drop", role, name, n?] (n: which of the controls with that
        // role and name, from 0, in reading order: a list's unnamed drag handles)
        let pointer = matches!(kind.as_str(), "drag" | "over" | "glide" | "drop") && parts.len() >= 3;
        let by_role = (kind == "click" && parts.len() >= 3) || (kind == "type" && parts.len() >= 4) || (kind == "key" && parts.len() >= 4) || pointer;
        let nodes = &tree.nodes;
        let no_target = matches!(kind.as_str(), "leave" | "blur" | "wait" | "tab" | "typenow");
        let id = if no_target { NodeId(0) } else if pointer { find_aria_nth(&tree, &part(1), &part(2), parts.get(3).map(|v| to_num(v).unwrap_or(0.0) as usize).unwrap_or(0))? } else if by_role { find_aria(&tree, &part(1), &part(2))? } else {
            let rows = text_rows(&tree);
            let text = part(1);
            let is_input = |id: &NodeId| nodes.get(id).map_or(false, |nd| nd.role() == Role::TextInput);
            // typing goes to a field showing the text before anything else showing it (a swatch named the same)
            let field = || if kind == "type" { rows.iter().find(|(rid, _, t, _)| *t == text && is_input(rid)).map(|r| r.0) } else { None };
            // an empty field shows no text: ["type", "", typed] finds the first empty text input
            let empty = || if kind == "type" && text.is_empty() { t_order_first(&tree, |nd| nd.role() == Role::TextInput && nd.value().map_or(true, |v| v.is_empty())) } else { None };
            // a part with no name of its own (a colour area, an unnamed toggle) is found by the id its widget gives it
            let by_author = || tree.order.iter().copied().find(|id| nodes[id].author_id() == Some(text.as_str()));
            // a text shown in capitals by the look (Material UI's buttons) is still found by its words
            let any_case = || rows.iter().find(|(_, _, t, _)| t.to_lowercase() == text.to_lowercase()).map(|r| r.0);
            match field().or_else(|| rows.iter().find(|(_, _, t, _)| *t == text).map(|r| r.0)).or_else(any_case).or_else(empty).or_else(by_author) {
                Some(id) => id,
                None => return Err(s(&format!("no widget shows {text:?} (shown: {:?})", rows.iter().map(|r| r.2.as_str()).collect::<Vec<_>>()))),
            }
        };
        let at = || center(nodes, id).ok_or_else(|| s(&format!("{:?} has no place on screen", part(1))));
        let key_named = |name: String| egui::Key::from_name(&name).ok_or_else(|| s(&format!("no key named {name:?}")));
        let events = match kind.as_str() {
            "click" => vec![action(id, ak::Action::Click)],
            "pick" => {
                // open the list, let it draw (a menu in an area of its own may take a frame or two to size itself), then
                // click the option
                frame(&ctx, root, vec![action(id, ak::Action::Click)])?;
                let option = part(2);
                let mut open = text_rows(&frame(&ctx, root, vec![])?);
                for _ in 0..3 { if open.iter().any(|(_, _, t, _)| *t == option) { break; } open = text_rows(&frame(&ctx, root, vec![])?); }
                let Some((oid, ..)) = open.iter().rev().find(|(_, _, t, _)| *t == option).cloned() else { return Err(s(&format!("no option shows {option:?} (shown: {:?})", open.iter().map(|r| r.2.as_str()).collect::<Vec<_>>()))) };
                vec![action(oid, ak::Action::Click)]
            }
            "type" => {
                frame(&ctx, root, vec![action(id, ak::Action::Focus)])?;
                let typed = part(if by_role { 3 } else { 2 });
                // select all, then the typed text replaces it (nothing typed: the selection is deleted)
                let mut evs = key(egui::Key::A, egui::Modifiers::COMMAND);
                if typed.is_empty() { evs.extend(key(egui::Key::Backspace, egui::Modifiers::NONE)); } else { evs.push(egui::Event::Text(typed)); }
                evs
            }
            "key" if by_role => {
                frame(&ctx, root, vec![action(id, ak::Action::Focus)])?;
                key(key_named(part(3))?, egui::Modifiers::NONE)
            }
            "drag" => {
                // past the drag distance (6 points), staying on the element
                let (c, half) = at()?;
                // a row named by its label is dragged by its handle (dnd_egui::source_for)
                let c = crate::adapters::dnd_egui::source_for(c).map_or(c, |(p, _)| p);
                frame(&ctx, root, vec![egui::Event::PointerMoved(c), button(c, true)])?;
                vec![egui::Event::PointerMoved(c + egui::vec2(7.0_f32.min(half.max(7.0)), 0.0))]
            }
            // "over": onto the element in one move (a point off its centre when the pointer is there already), so each
            // step hovers once, as one dragover does. "glide": onto it as a hand moves a pointer, in 12 steps of one
            // frame each (a drop target's hover sees the pointer travel, as a browser's repeated dragover events show
            // it; kit-dnd's intent is the direction moved)
            "over" | "glide" => {
                let (c, _) = at()?;
                let now = ctx.input(|i| i.pointer.latest_pos());
                if kind == "glide" { if let Some(from) = now { for i in 1..12 { frame(&ctx, root, vec![egui::Event::PointerMoved(from + (c - from) * (i as f32 / 12.0))])?; } } }
                vec![egui::Event::PointerMoved(if now == Some(c) { c + egui::vec2(1.0, 0.0) } else { c })]
            }
            "drop" => { let (c, _) = at()?; vec![egui::Event::PointerMoved(c), button(c, false)] }
            // ["press", part, key]: focus the element, then press the key
            "press" => {
                let k = key_named(part(2))?;
                frame(&ctx, root, vec![action(id, ak::Action::Focus)])?;
                vec![pressed(k)]
            }
            // ["slide", part, x, y]: press at (x, y) from the element's top left corner, then let go (a second frame)
            "slide" => {
                let rect = nodes.get(&id).and_then(|nd| nd.bounds()).ok_or_else(|| s(&format!("{:?} has no place on screen", part(1))))?;
                let off = |i: usize| parts.get(i).map(|v| to_num(v).unwrap_or(0.0)).unwrap_or(0.0) as f32;
                let at = egui::pos2(rect.x0 as f32 + off(2), rect.y0 as f32 + off(3));
                // press inside the element (a point on its edge may belong to the widget drawn next to it), then move
                // to the point while pressed, so the element keeps the pointer as a browser's pointer capture does
                let inside = egui::pos2(at.x.min(rect.x1 as f32 - 0.5), at.y.min(rect.y1 as f32 - 0.5));
                frame(&ctx, root, vec![egui::Event::PointerMoved(inside), button(inside, true)])?;
                if inside != at { frame(&ctx, root, vec![egui::Event::PointerMoved(at)])?; }
                vec![button(at, false)]
            }
            // ["key", text, key]: keyboard drag and drop (the drag source holding text is focused unless a drag is on)
            "key" => {
                let k = key_named(part(2))?;
                if !crate::adapters::dnd::is_dragging() {
                    let Some(src) = crate::adapters::dnd_egui::source_containing(nodes, id) else { return Err(s(&format!("{:?} is in no drag source", part(1)))) };
                    frame(&ctx, root, vec![action(src, ak::Action::Focus)])?;
                }
                vec![pressed(k)]
            }
            // the pointer onto the element ("hover"), away from everything ("leave"), a secondary click on it
            // ("rightclick"), a double click ("dblclick"); focus on it, or focus taken away ("blur")
            "hover" => { let (c, _) = at()?; vec![egui::Event::PointerMoved(c)] }
            // a pointer click on what shows the text (a part with no widget of its own hears it, as a DOM click on it)
            "tap" => { let (c, _) = at()?; frame(&ctx, root, vec![egui::Event::PointerMoved(c), button(c, true)])?; vec![button(c, false)] }
            "leave" => vec![egui::Event::PointerGone],
            "rightclick" => { let (c, _) = at()?; frame(&ctx, root, vec![egui::Event::PointerMoved(c), egui::Event::PointerButton { pos: c, button: egui::PointerButton::Secondary, pressed: true, modifiers: egui::Modifiers::NONE }])?; vec![egui::Event::PointerButton { pos: c, button: egui::PointerButton::Secondary, pressed: false, modifiers: egui::Modifiers::NONE }] }
            "dblclick" => { let (c, _) = at()?; frame(&ctx, root, vec![egui::Event::PointerMoved(c), button(c, true), button(c, false)])?; vec![button(c, true), button(c, false)] }
            "focus" => vec![action(id, ak::Action::Focus)],
            "blur" => { ctx.memory_mut(|m| if let Some(f) = m.focused() { m.surrender_focus(f); }); vec![] }
            // ["tab"] / ["tab", "back"]: the Tab key (Shift+Tab), moving focus as the browser's Tab order does
            "tab" => { let m = if part(1) == "back" { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE }; vec![egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: m }, egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: false, repeat: false, modifiers: m }] }
            // ["typenow", text]: keys typed into whatever has focus now
            "typenow" => {
                let mut evs = vec![];
                for c in part(1).chars() {
                    let Some(k) = egui::Key::from_name(&c.to_ascii_uppercase().to_string()) else { continue };
                    evs.push(egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE });
                    evs.push(egui::Event::Text(c.to_string()));
                    evs.push(egui::Event::Key { key: k, physical_key: None, pressed: false, repeat: false, modifiers: egui::Modifiers::NONE });
                }
                evs
            }
            // ["keys", part, text]: focus the element and press each character's key, as a person types it (keydown,
            // the text, keyup: what keydown and keypress handlers hear and may prevent)
            "keys" => {
                frame(&ctx, root, vec![action(id, ak::Action::Focus)])?;
                let mut evs = vec![];
                for c in part(2).chars() {
                    // a newline is Enter (a key with no text)
                    if c == '\n' { for p in [true, false] { evs.push(egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: p, repeat: false, modifiers: egui::Modifiers::NONE }); } continue; }
                    let name = if c == ' ' { "Space".to_string() } else { c.to_ascii_uppercase().to_string() };
                    let k = egui::Key::from_name(&name).or_else(|| egui::Key::from_name(match c { '-' => "Minus", '.' => "Period", ',' => "Comma", _ => "" }));
                    let m = if c.is_ascii_uppercase() { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE };
                    if let Some(k) = k { evs.push(egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: m }); }
                    evs.push(egui::Event::Text(c.to_string()));
                    if let Some(k) = k { evs.push(egui::Event::Key { key: k, physical_key: None, pressed: false, repeat: false, modifiers: m }); }
                }
                evs
            }
            // ["paste", part, text]: focus the element and paste the text into it
            "paste" => { frame(&ctx, root, vec![action(id, ak::Action::Focus)])?; vec![egui::Event::Paste(part(2).to_string())] }
            // ["wheel", part, dy]: the pointer onto the element, then the wheel turned by dy pixels (positive: down, as the DOM's deltaY)
            "wheel" => {
                let (c, _) = at()?;
                frame(&ctx, root, vec![egui::Event::PointerMoved(c)])?;
                let dy = to_num(&parts.get(2).cloned().unwrap_or(V::Undef)).unwrap_or(0.0) as f32;
                vec![egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, -dy), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown, modifiers: egui::Modifiers::NONE }]
            }
            // ["wait", ms]: time passes (timers JavaScript set come due and run)
            "wait" => {
                #[cfg(not(target_arch = "wasm32"))]
                std::thread::sleep(std::time::Duration::from_millis(to_num(&parts.get(1).cloned().unwrap_or(V::Undef)).unwrap_or(0.0) as u64));
                #[cfg(target_arch = "wasm32")]
                return Err(s("a wait step needs a native run (WebAssembly's timers are the host's, which run after the drive)"));
                #[allow(unreachable_code)]
                vec![]
            }
            _ => return Err(s(&format!("unknown step {kind:?}"))),
        };
        frame(&ctx, root, events)?;
        tree = settle(&ctx, root)?;
        answers.push(answer(&tree));
    }
    // the last picture shows the screen at rest: no focus ring and no pointer over anything (a step's focus and hover
    // are left from driving it, not part of the screen's look); its rows stay the ones the last step answered
    if picture.is_some() && !steps.is_empty() {
        ctx.memory_mut(|m| if let Some(f) = m.focused() { m.surrender_focus(f); });
        frame(&ctx, root, vec![egui::Event::PointerGone])?;
        let rest = settle(&ctx, root)?;
        let shown = answer(&rest);
        if let (Some(V::Obj(last)), V::Obj(now)) = (answers.last(), &shown) {
            for k in ["picture", "boxes", "theme"] { if let Some(v) = now.borrow().get(k) { last.borrow_mut().set(k, v.clone()); } }
        }
    }
    Ok(arr(answers))
}

#[cfg(test)]
mod redraw_tests {
    use super::*;
    use crate::adapters::react::{element, port, render, unmount};
    use std::{cell::Cell, rc::Rc};

    // a context's first draw installs the look's fonts, which egui uses from the next pass: the pass is rerun at once
    // with nothing drawn, so the first frame lays its text out once, in the look's fonts, and the component renders
    // once (before, frame 1 was laid out in egui's default fonts and frame 2 laid everything out again)
    #[cfg(feature = "material3")]
    #[test]
    fn the_first_frame_installs_the_look_then_draws_once() {
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        let component = native(move |_| { count.set(count.get() + 1); element(&[s("span"), V::Null, s("hello")]) });
        let root = element(&[component, V::Null]).ok().unwrap();
        let ctx = egui::Context::default();
        let run = || ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(480.0, 320.0))), ..Default::default() },
            |ui| { assert!(draw(ui, &root).is_ok()); });
        // (a test has no painter: the font atlas uploads are let go of, as egui asks)
        let mut first = run(); first.textures_delta.clear();
        assert_eq!(first.platform_output.num_completed_passes, 2, "the pass that installed the fonts is rerun");
        assert_eq!(calls.get(), 1, "the discarded pass renders nothing");
        assert!(ctx.fonts(|f| f.definitions().families.contains_key(&egui::FontFamily::Name("plain-400".into()))), "the look's fonts are in");
        let mut next = run(); next.textures_delta.clear();
        assert_eq!(next.platform_output.num_completed_passes, 1, "the next frame has nothing to redo");
        assert_eq!(calls.get(), 1);
        unmount().ok().unwrap();
    }

    #[test]
    fn stable_frames_skip_components_but_draw_the_controls() {
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        let component = native(move |_| {
            count.set(count.get() + 1);
            let state = port("react.useState", &[s("start")]).unwrap()?;
            let setter = property(&state, &s("1"))?;
            let click = native(move |_| call(&setter, &[s("updated")]));
            element(&[s("button"), obj(vec![("onClick", click)]), property(&state, &s("0"))?])
        });
        let root = element(&[component, V::Null]).ok().unwrap();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        for _ in 0..5 {
            let tree = frame(&ctx, &root, vec![]).ok().unwrap();
            assert!(text_rows(&tree).iter().any(|row| row.2 == "start"));
        }
        assert_eq!(calls.get(), 1);
        // The second click can only find its target if the first committed the
        // new label. Setting the same value again reruns the component once, as
        // React does while the update still marks the other copy (react.rs LANES),
        // and then bails out.
        let steps = ["start", "updated"].map(|name| arr(vec![s("click"), s(name)]));
        assert!(drive(&root, &steps).is_ok());
        assert_eq!(calls.get(), 3);
        assert!(host_tree(&root).is_ok());
        assert_eq!(calls.get(), 4, "unmount must release the prior snapshot");
        assert!(unmount().is_ok());
    }

    #[test]
    fn external_changes_and_root_replacement_refresh_accessible_names() {
        let label = |name| element(&[s("span"), obj(vec![("id", s("title"))]), s(name)]).ok().unwrap();
        let props = [("aria-labelledby".to_owned(), s("title"))];
        let root = label("old");
        assert!(host_tree(&root).is_ok());
        assert_eq!(labelled_name(&props), "old");
        let data = property(&root, &s("props")).ok().unwrap();
        assert!(put(&data, &s("children"), s("edited")).is_ok());
        super::super::react::invalidate();
        assert!(host_tree(&root).is_ok());
        assert_eq!(labelled_name(&props), "edited");
        assert!(host_tree(&label("new")).is_ok());
        assert_eq!(labelled_name(&props), "new");
        assert!(unmount().is_ok());
        assert_eq!(labelled_name(&props), "");
    }

    #[test]
    fn labels_are_lazy_and_preserve_document_and_reference_order() {
        let span = |id, child| element(&[s("span"), obj(vec![("id", s(id))]), child]).ok().unwrap();
        let tip = element(&[s("ao-tip"), V::Null, s("tooltip")]).ok().unwrap();
        let root = arr(vec![
            span("group", arr(vec![span("a", s("First")), tip])),
            span("a", s("Later")), span("b", s("Second")), span("blank", s(" ")),
        ]);
        assert!(host_tree(&root).is_ok());
        let name = |ids| labelled_name(&[("aria-labelledby".to_owned(), s(ids)), ("aria-label".to_owned(), s("Fallback"))]);
        assert_eq!(name("  "), "Fallback");
        TREE.with(|t| assert!(t.borrow().as_ref().unwrap().labels.get().is_none()));
        assert_eq!(name("b missing a a"), "Second First First");
        assert_eq!(name("group"), "First");
        assert_eq!(name("missing blank"), "Fallback");
        assert!(unmount().is_ok());
    }

    #[test]
    fn typing_commits_before_the_next_field_event() {
        let input = native(|_| {
            let state = port("react.useState", &[s("old")]).unwrap()?;
            let setter = property(&state, &s("1"))?;
            let change = native(move |args| {
                let target = property(&args[0], &s("target"))?;
                call(&setter, &[property(&target, &s("value"))?])
            });
            element(&[s("input"), obj(vec![("onChange", change), ("value", property(&state, &s("0"))?)])])
        });
        let root = element(&[input, V::Null]).ok().unwrap();
        let steps = [("old", "alpha"), ("alpha", "beta")].map(|(from, to)| arr(vec![s("type"), s(from), s(to)]));
        if let Err(e) = drive(&root, &steps) { panic!("{}", to_str(&e).unwrap_or_default()); }
    }

    #[test]
    fn a_separate_render_or_failure_cannot_restore_stale_handlers() {
        let root = element(&[s("span"), V::Null, s("first")]).ok().unwrap();
        let first = host_tree(&root).ok().unwrap();
        assert!(render(&s("another renderer")).is_ok());
        let second = host_tree(&root).ok().unwrap();
        assert!(!Rc::ptr_eq(&first, &second));
        let bad = element(&[native(|_| Err(s("bad"))), V::Null]).ok().unwrap();
        assert!(host_tree(&bad).is_err());
        assert!(TREE.with(|t| t.borrow().is_none()));
        assert!(host_tree(&root).is_ok());
        assert!(unmount().is_ok());
    }

    #[test]
    fn keyed_reorder_keeps_state_and_removal_cleans_up_once() {
        let removed = Rc::new(Cell::new(0));
        let count = removed.clone();
        let field = native(move |args| {
            let init = property(&args[0], &s("initial"))?;
            let state = port("react.useState", &[init]).unwrap()?;
            let n = count.clone();
            let mount = native(move |_| {
                let n = n.clone();
                Ok(native(move |_| { n.set(n.get() + 1); Ok(V::Undef) }))
            });
            port("react.useEffect", &[mount, arr(vec![])]).unwrap()?;
            property(&state, &s("0"))
        });
        let item = |k, name| element(&[field.clone(), obj(vec![("key", s(k)), ("initial", s(name))])]).ok().unwrap();
        let show = |items| text_of(&host_tree(&arr(items)).ok().unwrap());
        assert_eq!(show(vec![item("a", "A"), item("b", "B")]), "AB");
        assert_eq!(show(vec![item("b", "x"), item("a", "x")]), "BA");
        assert_eq!(removed.get(), 0);
        assert_eq!(show(vec![item("b", "x")]), "B");
        assert_eq!(removed.get(), 1);
        assert!(unmount().is_ok());
        assert_eq!(removed.get(), 2);
    }
}

#[cfg(test)]
// Run with cargo test --release --lib label_benchmark -- --ignored --nocapture
#[test]
#[ignore = "manual timing of generated egui forms"]
fn label_benchmark() {
    use crate::adapters::react::{element, unmount};
    for count in [30, 100, 500] {
        let mut fields = vec![];
        let mut refs = vec![];
        for i in 0..count {
            let id = s(&format!("label{i}"));
            fields.push(element(&[s("span"), obj(vec![("id", id.clone())]), s("Name")]).ok().unwrap());
            fields.push(element(&[s("input"), obj(vec![("aria-labelledby", id.clone())])]).ok().unwrap());
            refs.push([("aria-labelledby".to_owned(), id)]);
        }
        let root = arr(fields);
        let mut cold = vec![];
        let mut warm = vec![];
        for _ in 0..21 {
            reset_tree();
            let start = std::time::Instant::now();
            let _tree = host_tree(&root).ok().unwrap();
            for p in &refs { assert_eq!(labelled_name(p), "Name"); }
            cold.push(start.elapsed().as_micros());
            let start = std::time::Instant::now();
            for p in &refs { assert_eq!(labelled_name(p), "Name"); }
            warm.push(start.elapsed().as_micros());
        }
        cold.sort(); warm.sort();
        eprintln!("fields {count} build+names {}us names {}us", cold[10], warm[10]);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        // First input is controlled. Leave the other inputs mounted as siblings.
        let controlled = native(|_| {
            let state = super::react::port("react.useState", &[s("")]).unwrap()?;
            let setter = property(&state, &s("1"))?;
            let change = native(move |args| {
                let target = property(&args[0], &s("target"))?;
                call(&setter, &[property(&target, &s("value"))?])
            });
            element(&[s("input"), obj(vec![("aria-labelledby", s("label0")),
                ("value", property(&state, &s("0"))?), ("onChange", change)])])
        });
        let V::Arr(items) = &root else { unreachable!() };
        items.borrow_mut()[1] = element(&[controlled, V::Null]).ok().unwrap();
        super::react::invalidate();
        let tree = settle(&ctx, &root).ok().unwrap();
        let id = tree.order.iter().copied().find(|id| tree.nodes[id].role() == Role::TextInput).unwrap();
        assert!(frame(&ctx, &root, vec![action(id, ak::Action::Focus)]).is_ok());
        let mut edits = vec![];
        for i in 1..=21 {
            let start = std::time::Instant::now();
            assert!(frame(&ctx, &root, vec![egui::Event::Text("a".into())]).is_ok());
            assert!(super::react::dirty());
            let result = frame(&ctx, &root, vec![]).ok().unwrap();
            edits.push(start.elapsed().as_micros());
            assert_eq!(result.nodes[&id].value().unwrap(), "a".repeat(i));
        }
        edits.sort();
        eprintln!("fields {count} character + redraw {}us", edits[10]);
        assert!(unmount().is_ok());
    }
}

#[cfg(test)]
mod field_updates {
    use super::*;
    use crate::adapters::react::{element, port, unmount, invalidate};
    use std::{cell::{Cell, RefCell}, rc::Rc};

    // Each field has a separate hook slot. Measure the component-to-host pass
    // without the immediate-mode draw, which still visits every visible widget.
    fn fields(count: usize, samples: usize, check_calls: bool) {
        let calls = Rc::new(Cell::new(0));
        let edits = Rc::new(RefCell::new(Vec::new()));
        let field = {
            let (calls, edits) = (calls.clone(), edits.clone());
            native(move |_| {
                calls.set(calls.get() + 1);
                let pair = port("react.useState", &[s("")]).unwrap()?;
                if edits.borrow().len() < count {
                    edits.borrow_mut().push(property(&pair, &s("1"))?);
                }
                element(&[s("input"), obj(vec![("value", property(&pair, &s("0"))?)])])
            })
        };
        let children = (0..count).map(|i| element(&[field.clone(), obj(vec![("key", n(i as f64))])]).ok().unwrap()).collect();
        let root = element(&[s("form"), V::Null, arr(children)]).ok().unwrap();
        assert!(host_tree(&root).is_ok());
        assert_eq!(calls.get(), count);
        let mid = count / 2;
        let mut times = Vec::new();
        for i in 1..=samples {
            let typed = "x".repeat(i);
            let setter = edits.borrow()[mid].clone();
            let start = std::time::Instant::now();
            assert!(call(&setter, &[s(&typed)]).is_ok());
            let tree = host_tree(&root).ok().unwrap();
            times.push(start.elapsed().as_nanos());
            let Node::Tag { kids, .. } = &tree[0] else { panic!() };
            for (j, node) in kids.iter().enumerate() {
                let Node::Tag { props, .. } = node else { panic!() };
                assert_eq!(text(props, "value"), if j == mid { typed.as_str() } else { "" });
            }
        }
        times.sort();
        eprintln!("{count} fields, {} calls per edit, median {} ns", (calls.get()-count)/samples, times[samples/2]);
        if check_calls { assert_eq!(calls.get(), count + samples); }
        assert!(unmount().is_ok());
    }

    #[test]
    fn typing_only_runs_the_edited_field() { fields(500, 3, true); }

    #[test]
    #[ignore = "manual component timing"]
    fn field_pass_benchmark() {
        for n in [30, 100, 500] { fields(n, 51, false); }
    }
    #[test]
    fn reducer_restores_context_and_batched_changes_reconcile() {
        let ctx = port("react.createContext", &[s("default")]).unwrap().ok().unwrap();
        let provider = property(&ctx, &s("Provider")).ok().unwrap();
        let setters = Rc::new(RefCell::new(Vec::new()));
        let calls = Rc::new(Cell::new(0));
        let cleanups = Rc::new(Cell::new(0));
        let field = {
            let (setters, calls, cleanups) = (setters.clone(), calls.clone(), cleanups.clone());
            native(move |_| {
                calls.set(calls.get() + 1);
                let prefix = port("react.useContext", std::slice::from_ref(&ctx)).unwrap()?;
                let state = port("react.useReducer", &[native(|a| Ok(a[1].clone())), s("0")]).unwrap()?;
                if setters.borrow().len() < 2 { setters.borrow_mut().push(property(&state, &s("1"))?); }
                let value = property(&state, &s("0"))?;
                let done = cleanups.clone();
                let effect = native(move |_| {
                    let done = done.clone();
                    Ok(native(move |_| { done.set(done.get()+1); Ok(V::Undef) }))
                });
                port("react.useEffect", &[effect, arr(vec![value.clone()])]).unwrap()?;
                element(&[s("span"), V::Null, prefix, value])
            })
        };
        let item = || element(&[field.clone(), V::Null]).ok().unwrap();
        let root = element(&[provider, obj(vec![("value", s("P"))]), item(), item()]).ok().unwrap();
        let show = || text_of(&host_tree(&root).ok().unwrap());
        let edit = |i: usize, v| assert!(call(&setters.borrow()[i], &[s(v)]).is_ok());
        assert_eq!(show(), "P0P0");
        edit(0, "1"); edit(0, "2");
        assert_eq!(show(), "P2P0");
        assert_eq!((calls.get(), cleanups.get()), (3, 1));
        edit(0, "3"); edit(1, "4");
        assert_eq!(show(), "P3P4");
        assert_eq!((calls.get(), cleanups.get()), (5, 3));
        edit(1, "5"); invalidate();
        assert_eq!(show(), "P3P5");
        assert_eq!(calls.get(), 7);
        assert!(unmount().is_ok());
        assert_eq!(cleanups.get(), 6);
    }

    #[test]
    fn changing_output_width_discards_old_indices() {
        let setters = Rc::new(RefCell::new(Vec::new()));
        let field = {
            let setters = setters.clone();
            native(move |_| {
                let pair = port("react.useState", &[s("one")]).unwrap()?;
                if setters.borrow().len() < 2 { setters.borrow_mut().push(property(&pair, &s("1"))?); }
                let v = property(&pair, &s("0"))?;
                Ok(if to_str(&v)? == "two" { arr(vec![s("a"), s("b")]) } else { v })
            })
        };
        let item = || element(&[field.clone(), V::Null]).ok().unwrap();
        let root = arr(vec![item(), item()]);
        let show = || text_of(&host_tree(&root).ok().unwrap());
        assert_eq!(show(), "oneone");
        assert!(call(&setters.borrow()[0], &[s("two")]).is_ok());
        assert_eq!(show(), "abone");
        assert!(call(&setters.borrow()[1], &[s("end")]).is_ok());
        assert_eq!(show(), "abend");
        assert!(unmount().is_ok());
    }
}

#[cfg(test)]
#[test]
#[ignore = "manual clipped viewport timing"]
fn viewport_benchmark() {
    use super::react::{element, unmount};
    for count in [30, 100, 500] {
        let field = native(|_| {
            let state = super::react::port("react.useState", &[s("")]).unwrap()?;
            let setter = property(&state, &s("1"))?;
            let change = native(move |args| {
                let target = property(&args[0], &s("target"))?;
                call(&setter, &[property(&target, &s("value"))?])
            });
            element(&[s("input"), obj(vec![("onChange", change), ("value", property(&state, &s("0"))?)])])
        });
        let root = arr((0..count).map(|_| element(&[field.clone(), V::Null]).ok().unwrap()).collect());
        let ctx = egui::Context::default();
        let run = |events| {
            let input = egui::RawInput { events, screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO, egui::vec2(480.0, 320.0))), ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| { assert!(draw(ui, &root).is_ok()); });
            });
            output.textures_delta.clear();
        };
        run(vec![]);
        run(vec![]);
        let pos = egui::pos2(24.0, 8.0);
        for pressed in [true, false] {
            run(vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton {
                pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default()
            }]);
        }
        let mut edits = Vec::new();
        for i in 1..=31 {
            let start = std::time::Instant::now();
            run(vec![egui::Event::Text("x".into())]);
            assert!(super::react::dirty());
            run(vec![]);
            edits.push(start.elapsed().as_micros());
            let tree = host_tree(&root).ok().unwrap();
            let Node::Tag { props, .. } = &tree[0] else { panic!() };
            assert_eq!(text(props, "value"), "x".repeat(i));
        }
        edits.sort();
        eprintln!("{count} fields viewport edit {} us", edits[15]);
        assert!(unmount().is_ok());
    }
}

#[cfg(test)]
#[test]
fn scrolling_reuses_geometry_and_keeps_focus() {
    use super::react::{element, unmount};
    let root = arr((0..100).map(|_| element(&[s("input"), V::Null]).ok().unwrap()).collect());
    let ctx = egui::Context::default();
    let run = |width, offset| {
        let mut height = 0.0;
        let mut target = None;
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO, egui::vec2(width, 300.0))), ..Default::default() };
        let mut output = ctx.run_ui(input, |ui| {
            SKIPPED.with(|s| s.set(0));
            let area = egui::ScrollArea::vertical().vertical_scroll_offset(offset).show(ui, |ui| {
                let id = ui.unique_id().with(("form-measures", ui.next_auto_id()));
                assert!(draw(ui, &root).is_ok());
                target = ui.data(|d| d.get_temp::<RowCache>(id)).and_then(|c| c.rows[50].as_ref()?.control);
            });
            height = area.content_size.y;
        });
        output.textures_delta.clear();
        (height, target, SKIPPED.with(|s| s.get()))
    };
    run(480.0, 0.0);
    let (height, id, _) = run(480.0, 0.0);
    let id = id.unwrap();
    let (scrolled, middle, skipped) = run(480.0, height * 0.5);
    assert!(skipped > 65, "only {skipped} skipped");
    assert_eq!(height, scrolled);
    assert_eq!(middle, Some(id));
    ctx.memory_mut(|m| m.request_focus(id));
    let (_, _, focused_skips) = run(480.0, 0.0);
    assert!(ctx.memory(|m| m.has_focus(id)));
    assert!(focused_skips > 65);
    assert_eq!(run(360.0, 0.0).2, 0);
    ctx.enable_accesskit();
    assert_eq!(run(360.0, 0.0).2, 0);
    assert!(unmount().is_ok());
}

#[cfg(test)]
#[test]
fn grid_rows_off_screen_are_skipped_until_they_change() {
    use super::react::{element, unmount};
    let item = |i: usize| element(&[s("ao-grid-item"), obj(vec![("size", n(6.0))]),
        element(&[s("span"), V::Null, s(&format!("cell {i}"))]).ok().unwrap()]).ok().unwrap();
    let grid = |last: &str| element(&[s("ao-grid"), obj(vec![("spacing", n(2.0))]), arr((0..200).map(|i| if i == 199 {
        element(&[s("ao-grid-item"), obj(vec![("size", n(6.0))]), element(&[s("span"), V::Null, s(last)]).ok().unwrap()]).ok().unwrap()
    } else { item(i) }).collect())]).ok().unwrap();
    let ctx = egui::Context::default();
    let run = |root: &V, offset: f32| {
        let mut height = 0.0;
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(480.0, 300.0))), ..Default::default() };
        let mut shown = vec![];
        let mut output = ctx.run_ui(input, |ui| {
            SKIPPED.with(|s| s.set(0));
            height = egui::ScrollArea::vertical().vertical_scroll_offset(offset).show(ui, |ui| { assert!(draw(ui, root).is_ok()); }).content_size.y;
        });
        if let Some(u) = &output.platform_output.accesskit_update { shown = u.nodes.iter().filter_map(|(_, n)| n.value().map(|v| v.to_string())).collect(); }
        output.textures_delta.clear();
        (height, SKIPPED.with(|s| s.get()), shown)
    };
    let root = grid("cell 199");
    // (a design's fonts arrive on the first frame and change every row's size on the second)
    run(&root, 0.0);
    run(&root, 0.0);
    let (height, skipped, _) = run(&root, 0.0);
    assert!(skipped > 80, "only {skipped} of 100 rows skipped");
    // the same total height whether rows are drawn or skipped, and a row drawn again once scrolled to
    let (scrolled, at_end, _) = run(&root, height - 300.0);
    assert!(at_end > 80, "only {at_end} skipped at the end");
    assert_eq!(height, scrolled);
    // a row that changed off screen is drawn again (its size may have changed)
    let changed = grid("cell 199 with a much longer text that wraps onto a second line in a half-width cell of the grid");
    let (_, skipped_after_change, _) = run(&changed, 0.0);
    assert_eq!(skipped_after_change, skipped - 1);
    // with a screen reader on, the first frame draws every row (none has its nodes yet), later ones skip rows and put
    // their nodes back: every row stays in the AccessKit tree
    ctx.enable_accesskit();
    let (_, none, shown) = run(&changed, 0.0);
    assert_eq!(none, 0);
    assert!(shown.iter().any(|t| t.starts_with("cell 150")), "row 75 missing from the AccessKit tree");
    let (_, some, shown) = run(&changed, 0.0);
    assert!(some > 80, "only {some} skipped with a screen reader on");
    assert!(shown.iter().any(|t| t.starts_with("cell 150")), "row 75 missing from the AccessKit tree");
    assert!(unmount().is_ok());
}

#[cfg(test)]
#[test]
fn accesskit_node_ids_go_back_to_egui_ids() {
    // id_of_node rests on egui's serde form of Id; a new egui that changes it must fail here (rows are then always drawn)
    for id in [egui::Id::new("a"), egui::Id::new(("grid-row", 7)), egui::accesskit_root_id(), egui::Id::new(1u64).with("x")] {
        assert_eq!(id_of_node(id.accesskit_id()), Some(id));
    }
}

#[cfg(test)]
#[test]
fn row_keys_follow_a_shared_list_through_copy_on_write() {
    // a shared children list's key is remembered by the list; changing the list (in place or through a copy) gives a new
    // list and a new key, and a list dropped is let go
    use super::react::Kids;
    let leaf = |t: &str| Node::Tag { tag: "span".into(), props: vec![("title".into(), s(t)), ("style".into(), obj(vec![("width", n(3.0))]))], kids: Kids::from(vec![Node::Text(t.into())]) };
    let row = |kids: &Kids| Node::Tag { tag: "ao-grid-item".into(), props: vec![("size".into(), n(12.0))], kids: kids.clone() };
    let key = |kids: &Kids| row_layout_key(std::iter::once((&row(kids), 12.0)));
    let mut kids = Kids::from(vec![leaf("a"), leaf("b")]);
    let first = key(&kids);
    let at = std::rc::Rc::as_ptr(kids.shared()) as usize;
    assert!(KIDS_KEYS.with(|m| m.borrow().contains_key(&at)), "the list's key is remembered");
    assert_eq!(key(&kids), first);
    assert_eq!(key(&Kids::from(vec![leaf("a"), leaf("b")])), first, "the same nodes in another list give the same key");
    // changed in place while only this tree holds it: make_mut moves it off the weak hold, so the key is worked out again
    if let Node::Tag { props, .. } = &mut kids[1] { props[0].1 = s("c"); }
    assert_ne!(std::rc::Rc::as_ptr(kids.shared()) as usize, at);
    let second = key(&kids);
    assert_ne!(second, first);
    // changed while another tree shares it: the copy is changed, the shared list keeps its key
    let held = kids.clone();
    kids.push(leaf("d"));
    assert_eq!(key(&held), second);
    assert_ne!(key(&kids), second);
    drop(held); drop(kids);
    KIDS_KEYS.with(|m| m.borrow_mut().retain(|_, (w, _)| w.strong_count() > 0));
    assert!(KIDS_KEYS.with(|m| m.borrow().is_empty()), "dropped lists are let go");
}

// What a screen reader reads from one AccessKit update (which egui always sends whole): the nodes from the root down in
// reading order, every node but plain containers (passed over by AccessKit's common filter, their children read in their
// place) as it is, with its children the nodes read under it. Fails when the update isn't a whole tree: a child or a
// labelled_by naming a node that isn't in it (a platform adapter panics on such an initial tree).
#[cfg(test)]
fn reader_view(nodes: Vec<(egui::accesskit::NodeId, egui::accesskit::Node)>) -> Vec<(egui::accesskit::NodeId, egui::accesskit::Node)> {
    use egui::accesskit::NodeId;
    let all: std::collections::HashMap<NodeId, &egui::accesskit::Node> = nodes.iter().map(|(i, n)| (*i, n)).collect();
    for (id, n) in &nodes {
        for c in n.children().iter().chain(n.labelled_by()) { assert!(all.contains_key(c), "node {id:?} names {c:?}, which isn't in the update"); }
    }
    fn read(all: &std::collections::HashMap<NodeId, &egui::accesskit::Node>, kids: &[NodeId], out: &mut Vec<(NodeId, egui::accesskit::Node)>, kept: &mut Vec<NodeId>) {
        for c in kids {
            let n = all[c];
            if plain_container(n) { read(all, n.children(), out, kept); continue; }
            kept.push(*c);
            let at = out.len();
            out.push((*c, n.clone()));
            let mut mine = vec![];
            read(all, n.children(), out, &mut mine);
            out[at].1.set_children(mine);
        }
    }
    let root = egui::accesskit_root_id().accesskit_id();
    let mut out = vec![(root, all[&root].clone())];
    let mut kept = vec![];
    read(&all, all[&root].children(), &mut out, &mut kept);
    out[0].1.set_children(kept);
    out
}

#[cfg(test)]
#[test]
fn reader_pace_holds_wheel_scrolls_and_sends_the_whole_tree_after() {
    // the same passes (times, wheel turns, a typed key, a changed value, a screen reader's request) drawn with screen-reader
    // updates held back while a wheel scrolls and without: wheel passes send nothing; the pass after the scroll stops
    // sends the whole tree, read the same as without holding; a key, a screen reader's request, and the pass after a
    // changed value send a tree read the same, with the same focus, in the same pass
    use super::react::{element, unmount};
    use egui::accesskit as ak;
    let row = |label: &str, value: &str| element(&[s("ao-grid-item"), obj(vec![("size", n(12.0))]), element(&[s("ao-field"), V::Null,
        element(&[s("ao-label"), V::Null, s(label)]).ok().unwrap(),
        element(&[s("input"), obj(vec![("value", s(value)), ("aria-label", s(label))])]).ok().unwrap()]).ok().unwrap()]).ok().unwrap();
    let grid = |rows: &[(String, String)]| element(&[s("ao-grid"), obj(vec![("spacing", n(2.0))]), arr(rows.iter().map(|(l, v)| row(l, v)).collect())]).ok().unwrap();
    let base: Vec<(String, String)> = (0..120).map(|i| (format!("Field {i}"), format!("v{i}"))).collect();
    let mut changed = base.clone(); changed[3].1 = "new value".into();
    let base: &'static [(String, String)] = Box::leak(base.into_boxed_slice());
    let changed: &'static [(String, String)] = Box::leak(changed.into_boxed_slice());
    let wheel = |dy: f32| egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, dy), modifiers: egui::Modifiers::NONE, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel };
    let key = |k: egui::Key| egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
    // (time, rows, events): what an app's loop gives egui, one pass each
    let mut steps: Vec<(f64, &[(String, String)], Vec<egui::Event>)> = vec![(0.0, base, vec![egui::Event::PointerMoved(egui::pos2(200.0, 150.0))])];
    let mut t: f64 = 0.0;
    let mut scroll = |steps: &mut Vec<(f64, &[(String, String)], Vec<egui::Event>)>, dy: f32, rows: &'static [(String, String)]| { for k in 0..20 { t = t.max(steps.last().map_or(0.0, |s| s.0)) + 1.0 / 60.0; steps.push((t, rows, if k % 4 == 0 { vec![wheel(dy)] } else { vec![] })); } t };
    let t1 = scroll(&mut steps, -240.0, base);
    steps.push((t1 + 0.2, base, vec![]));                                  // still: the whole tree
    let t2 = scroll(&mut steps, -240.0, base);
    steps.push((t2 + 0.01, base, vec![key(egui::Key::Tab)]));              // a key while it scrolls: sent at once
    let t3 = scroll(&mut steps, 240.0, base);
    steps.push((t3 + 0.01, changed, vec![wheel(-60.0)]));                  // a value changes in a held pass
    steps.push((t3 + 0.02, changed, vec![]));                              // sent the pass after
    let t4 = scroll(&mut steps, -120.0, changed);
    let target_label = "v9";
    steps.push((t4 + 0.01, changed, vec![]));                              // placeholder: the screen reader's request (filled below)
    steps.push((t4 + 0.3, changed, vec![]));
    type Out = (Option<Vec<(ak::NodeId, ak::Node)>>, Option<ak::NodeId>, bool);
    let frames = |pace: bool, steps: &[(f64, &[(String, String)], Vec<egui::Event>)]| -> Vec<Out> {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        reader_pace(&ctx, pace);
        let mut outs = vec![];
        // one root per list of rows, as an app holds its root between passes (a new root is a render)
        let roots = [(base.as_ptr(), grid(base)), (changed.as_ptr(), grid(changed))];
        for (time, rows, events) in steps {
            let input = egui::RawInput { events: events.clone(), time: Some(*time), screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(480.0, 300.0))), ..Default::default() };
            let root = roots.iter().find(|r| r.0 == rows.as_ptr()).map(|r| r.1.clone()).unwrap();
            let mut out = ctx.run_ui(input, |ui| { egui::ScrollArea::vertical().show(ui, |ui| { assert!(draw(ui, &root).is_ok()); }); });
            let held = ReaderPace::held(&ctx);
            let u = out.platform_output.accesskit_update.take();
            outs.push((u.as_ref().map(|u| reader_view(u.nodes.clone())), u.map(|u| u.focus), held));
            out.textures_delta.clear();
        }
        assert!(unmount().is_ok());
        outs
    };
    // the screen reader asks to focus a row's input that is off screen
    let probe = frames(false, &steps);
    let ask_at = steps.len() - 2;
    let target = probe[ask_at - 1].0.as_ref().unwrap().iter().find(|(_, n)| n.role() == ak::Role::TextInput && n.value().as_deref() == Some(target_label)).map(|(id, _)| *id).expect("the input of row 9");
    steps[ask_at].2 = vec![egui::Event::AccessKitActionRequest(ak::ActionRequest { action: ak::Action::Focus, target_tree: ak::TreeId::ROOT, target_node: target, data: None })];
    let whole = frames(false, &steps);
    let paced = frames(true, &steps);
    assert!(whole.iter().all(|o| o.0.is_some() && !o.2), "without holding every pass sends a tree");
    let held = paced.iter().filter(|o| o.2).count();
    assert!(held >= 60, "only {held} of {} passes held", steps.len());
    for (k, (a, b)) in whole.iter().zip(&paced).enumerate() {
        // a held pass sends nothing; any other sends a whole tree (reader_view checks every node it names is in it)
        assert_eq!(b.2, b.0.is_none(), "pass {k}: held {} but sent {}", b.2, b.0.is_some());
        let must_send = !steps[k].2.iter().all(|e| matches!(e, egui::Event::MouseWheel { .. } | egui::Event::PointerMoved(_)));
        if must_send { assert!(b.0.is_some(), "pass {k}: a key or a screen reader's request was held back"); }
        if let Some(t) = &b.0 {
            assert_eq!(a.1, b.1, "pass {k}: focus differs");
            if a.0.as_ref() != Some(t) {
                let a = a.0.as_ref().unwrap();
                let first = a.iter().zip(t).find(|(x, y)| x != y);
                panic!("pass {k}: what a screen reader reads differs ({} vs {} nodes); first: {first:?}", a.len(), t.len());
            }
        }
    }
    // the still pass, the pass after the change and the last pass send a tree; the change is read there
    let after_change = steps.iter().position(|s| s.1.as_ptr() == changed.as_ptr()).unwrap() + 1;
    for k in [steps.iter().position(|s| s.0 == t1 + 0.2).unwrap(), after_change, steps.len() - 1] {
        assert!(paced[k].0.is_some(), "pass {k} sent no tree");
    }
    assert!(paced[after_change].0.as_ref().unwrap().iter().any(|(_, n)| n.value().as_deref() == Some("new value")));
    assert!(paced[ask_at].1 == Some(target) || whole[ask_at].1 != Some(target), "the screen reader's focus request");
}

#[cfg(test)]
#[test]
fn tab_frames_skip_only_rows_wholly_off_screen() {
    // with the screen reader off a Tab frame skips rows (the Tab rule): at scroll offsets where rows lie partly inside
    // the clip, each frame must paint what a frame drawing every row paints (every triangle egui tessellates, in the
    // order it is drawn; how they are batched into primitives may differ), and the focus must land on the same widget,
    // through Tab, Shift+Tab, typing and arrows
    use super::react::{element, unmount};
    let row = |label: &str, value: &str| element(&[s("ao-grid-item"), obj(vec![("size", n(12.0))]), element(&[s("ao-field"), V::Null,
        element(&[s("ao-label"), V::Null, s(label)]).ok().unwrap(),
        element(&[s("input"), obj(vec![("value", s(value)), ("aria-label", s(label))])]).ok().unwrap()]).ok().unwrap()]).ok().unwrap();
    let rows: Vec<V> = (0..120).map(|i| row(&format!("Field {i}"), &format!("v{i}"))).collect();
    let root = element(&[s("ao-grid"), obj(vec![("spacing", n(2.0))]), arr(rows)]).ok().unwrap();
    let key = |k: egui::Key, m: egui::Modifiers| vec![egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: m }, egui::Event::Key { key: k, physical_key: None, pressed: false, repeat: false, modifiers: m }];
    let none = egui::Modifiers::NONE;
    let mut steps: Vec<(f32, Vec<egui::Event>)> = vec![(0.0, vec![]), (0.0, vec![])];
    // offsets that leave a row cut by the clip's top or bottom edge (rows are some tens of points tall)
    for off in [37.0, 113.0, 251.0, 389.0] {
        for _ in 0..6 { steps.push((off, key(egui::Key::Tab, none))); steps.push((off, vec![])); }
        steps.push((off, key(egui::Key::Tab, egui::Modifiers::SHIFT))); steps.push((off, vec![]));
        steps.push((off, vec![egui::Event::Text("q".into())])); steps.push((off, vec![]));
        steps.push((off, key(egui::Key::ArrowDown, none))); steps.push((off, vec![]));
    }
    type Frame = (String, Option<egui::Id>);
    let run = |skip: bool| -> (Vec<Frame>, usize) {
        NO_SKIP.with(|x| x.set(!skip));
        let ctx = egui::Context::default();
        let mut out = vec![]; let mut skipped = 0;
        for (i, (offset, events)) in steps.iter().enumerate() {
            let input = egui::RawInput { events: events.clone(), screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(480.0, 300.0))), ..Default::default() };
            let mut o = ctx.run_ui(input, |ui| {
                // the first field takes the focus once rows are measured
                if i == 1 { ui.memory_mut(|m| m.move_focus(egui::FocusDirection::Next)); }
                SKIPPED.with(|s| s.set(0));
                egui::ScrollArea::vertical().vertical_scroll_offset(*offset).show(ui, |ui| { assert!(draw(ui, &root).is_ok()); });
                skipped += SKIPPED.with(|s| s.get());
            });
            // each triangle as drawn: its primitive's clip and texture, then its three vertices
            let mut seen = String::new();
            for p in ctx.tessellate(o.shapes.clone(), o.pixels_per_point) {
                if let egui::epaint::Primitive::Mesh(m) = &p.primitive {
                    for tri in m.indices.chunks(3) { seen += &format!("{:?}{:?}{:?};", p.clip_rect, m.texture_id, tri.iter().map(|&i| m.vertices[i as usize]).collect::<Vec<_>>()); }
                }
            }
            out.push((seen, ctx.memory(|m| m.focused())));
            o.textures_delta.clear();
        }
        assert!(unmount().is_ok());
        NO_SKIP.with(|x| x.set(false));
        (out, skipped)
    };
    let (drawn, none_skipped) = run(false);
    let (skipping, skipped) = run(true);
    assert_eq!(none_skipped, 0);
    assert!(skipped > 0, "no row skipped");
    assert!(drawn.iter().any(|f| f.1.is_some()), "no field took the focus");
    for (k, (a, b)) in drawn.iter().zip(&skipping).enumerate() {
        assert_eq!(a.1, b.1, "frame {k}: the focus differs");
        assert!(a.0 == b.0, "frame {k}: the triangles drawn differ");
    }
}

#[cfg(test)]
#[test]
fn skipped_rows_keep_the_accesskit_tree_as_drawn() {
    // the same frames drawn twice, once drawing every row and once skipping rows off screen (putting their nodes back):
    // what a screen reader reads must be the same after each (every node but plain containers, with its names, role,
    // states, bounds and actions, in reading order; see reader_view), and each update a whole tree, through scrolling, an off-screen row's value and text
    // changing, rows added, removed and reordered, a screen reader's action on a skipped row, and Tab
    use super::react::{element, unmount};
    let row = |label: &str, value: &str| element(&[s("ao-grid-item"), obj(vec![("size", n(12.0))]), element(&[s("ao-field"), V::Null,
        element(&[s("ao-label"), V::Null, s(label)]).ok().unwrap(),
        element(&[s("input"), obj(vec![("value", s(value)), ("aria-label", s(label))])]).ok().unwrap()]).ok().unwrap()]).ok().unwrap();
    let grid = |rows: Vec<(String, String)>| element(&[s("ao-grid"), obj(vec![("spacing", n(2.0))]), arr(rows.iter().map(|(l, v)| row(l, v)).collect())]).ok().unwrap();
    let base: Vec<(String, String)> = (0..120).map(|i| (format!("Field {i}"), format!("v{i}"))).collect();
    type Tree = Vec<(egui::accesskit::NodeId, egui::accesskit::Node)>;
    let frames = |skip: bool, steps: &[(V, f32, Vec<egui::Event>)]| -> (Vec<Tree>, usize) {
        NO_SKIP.with(|x| x.set(!skip));
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut trees = vec![]; let mut skipped = 0;
        for (root, offset, events) in steps {
            let input = egui::RawInput { events: events.clone(), screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(480.0, 300.0))), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                SKIPPED.with(|s| s.set(0));
                egui::ScrollArea::vertical().vertical_scroll_offset(*offset).show(ui, |ui| { assert!(draw(ui, root).is_ok()); });
                skipped += SKIPPED.with(|s| s.get());
            });
            trees.push(reader_view(out.platform_output.accesskit_update.take().unwrap().nodes));
            out.textures_delta.clear();
        }
        assert!(unmount().is_ok());
        NO_SKIP.with(|x| x.set(false));
        (trees, skipped)
    };
    let mut changed = base.clone(); changed[100].1 = "new value".into(); changed[101].0 = "Renamed field".into();
    let mut added = changed.clone(); added.insert(90, ("Inserted".into(), "x".into()));
    let mut removed = added.clone(); removed.remove(95);
    let mut reordered = removed.clone(); reordered.swap(97, 110);
    // a screen reader focuses the input of a row that is off screen (its node id comes from a drawn frame)
    let target = { let (t, _) = frames(false, &[(grid(reordered.clone()), 0.0, vec![])]);
        t[0].iter().find(|(_, n)| n.role() == egui::accesskit::Role::TextInput && n.value().as_deref() == Some("v110")).map(|(id, _)| *id).unwrap() };
    let focus = egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest { action: egui::accesskit::Action::Focus, target_tree: egui::accesskit::TreeId::ROOT, target_node: target, data: None });
    let tab = egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
    let steps = vec![
        (grid(base.clone()), 0.0, vec![]), (grid(base.clone()), 0.0, vec![]), (grid(base.clone()), 0.0, vec![]),
        (grid(base.clone()), 1500.0, vec![]), (grid(base.clone()), 1500.0, vec![]), (grid(base.clone()), 0.0, vec![]),
        (grid(changed.clone()), 0.0, vec![]), (grid(changed), 0.0, vec![]),
        (grid(added.clone()), 0.0, vec![]), (grid(added), 0.0, vec![]),
        (grid(removed.clone()), 0.0, vec![]), (grid(removed), 0.0, vec![]),
        (grid(reordered.clone()), 0.0, vec![]), (grid(reordered.clone()), 0.0, vec![]),
        (grid(reordered.clone()), 0.0, vec![focus]), (grid(reordered.clone()), 0.0, vec![]), (grid(reordered.clone()), 0.0, vec![]),
        (grid(reordered.clone()), 0.0, vec![tab]), (grid(reordered.clone()), 0.0, vec![]), (grid(reordered), 0.0, vec![]),
    ];
    let (drawn, none) = frames(false, &steps);
    let (skipping, skipped) = frames(true, &steps);
    assert_eq!(none, 0);
    assert!(skipped > 500, "only {skipped} rows skipped in {} frames", steps.len());
    for (k, (a, b)) in drawn.iter().zip(&skipping).enumerate() {
        if a != b {
            let ids: std::collections::BTreeSet<_> = a.iter().map(|x| x.0).chain(b.iter().map(|x| x.0)).collect();
            let first = ids.into_iter().find(|id| a.iter().find(|x| x.0 == *id).map(|x| &x.1) != b.iter().find(|x| x.0 == *id).map(|x| &x.1));
            panic!("frame {k}: what a screen reader reads differs ({} vs {} nodes); first: {first:?}\ndrawn: {:?}\nskipping: {:?}", a.len(), b.len(),
                first.and_then(|id| a.iter().find(|x| x.0 == id)), first.and_then(|id| b.iter().find(|x| x.0 == id)));
        }
    }
}

#[cfg(test)]
#[test]
fn shared_reducer_skips_unchanged_memo_fields_but_refreshes_context() {
    use super::react::{element, port, unmount};
    use std::{cell::{Cell, RefCell}, rc::Rc};
    let calls = Rc::new(Cell::new(0));
    let dispatch = Rc::new(RefCell::new(V::Null));
    let ctx = port("react.createContext", &[s("default")]).unwrap().ok().unwrap();
    let provider = property(&ctx, &s("Provider")).ok().unwrap();
    let counter = calls.clone();
    let field = native(move |args| {
        counter.set(counter.get()+1);
        let prefix = port("react.useContext", std::slice::from_ref(&ctx)).unwrap()?;
        element(&[s("span"), V::Null, prefix, property(&args[0], &s("value"))?])
    });
    let memo = port("react.memo", &[field]).unwrap().ok().unwrap();
    let save = dispatch.clone();
    let form = native(move |_| {
        let pair = port("react.useReducer", &[native(|a| Ok(a[1].clone())), s("a")]).unwrap()?;
        save.replace(property(&pair, &s("1"))?);
        let value = property(&pair, &s("0"))?;
        let prefix = if same_value(&value, &s("c")) { "Q" } else { "P" };
        let item = |v| element(&[memo.clone(), obj(vec![("value", v)])]);
        element(&[provider.clone(), obj(vec![("value", s(prefix))]), item(value)?, item(s("fixed"))?])
    });
    let root = element(&[form, V::Null]).ok().unwrap();
    let show = || text_of(&host_tree(&root).ok().unwrap());
    assert_eq!(show(), "PaPfixed");
    assert_eq!(calls.get(), 2);
    assert!(call(&dispatch.borrow(), &[s("b")]).is_ok());
    assert_eq!(show(), "PbPfixed");
    assert_eq!(calls.get(), 3);
    assert!(call(&dispatch.borrow(), &[s("c")]).is_ok());
    assert_eq!(show(), "QcQfixed");
    assert_eq!(calls.get(), 5);
    assert!(unmount().is_ok());
}

#[cfg(test)]
#[test]
fn untouched_fields_under_an_error_boundary_do_not_render_again() {
    // a form's fields are keyed list items under a class component (an error boundary wraps every widget): editing one
    // field renders that field again, never its untouched siblings
    use super::react::{element, port, unmount};
    use std::{cell::{Cell, RefCell}, rc::Rc};
    fn boundary_render(_: &[V], args: &[V]) -> R { property(&property(&args[0], &s("props"))?, &s("children")) }
    let boundary = crate::rt::class_value(&Rc::new(crate::rt::Class {
        id: "TestBoundary", name: "TestBoundary", extends: Some("react.Component"), parent: None, super_args: None, init: None,
        methods: &[("render", boundary_render)], callable: false, no_super: false, statics: &[], static_init: None,
    }));
    let calls = Rc::new(RefCell::new(Vec::<String>::new()));
    let dispatch = Rc::new(RefCell::new(V::Null));
    let ctx = port("react.createContext", &[s("store")]).unwrap().ok().unwrap();
    let provider = property(&ctx, &s("Provider")).ok().unwrap();
    let seen = calls.clone();
    let field_fn = native(move |args| {
        let name = to_str(&property(&args[0], &s("name"))?)?;
        seen.borrow_mut().push(name.clone());
        // every field reads the store, as UI Schema's widgets do; it shows only its own value
        let store = port("react.useContext", std::slice::from_ref(&ctx)).unwrap()?;
        element(&[s("input"), obj(vec![("value", property(&store, &s(&name))?)])])
    });
    let save = dispatch.clone();
    let form = native(move |_| {
        let pair = port("react.useReducer", &[native(|a| Ok(a[1].clone())), s("")]).unwrap()?;
        save.replace(property(&pair, &s("1"))?);
        let typed = property(&pair, &s("0"))?;
        let store = obj(vec![("f0", typed), ("f1", s("")), ("f2", s(""))]);
        let items = (0..3).map(|i| element(&[field_fn.clone(), obj(vec![("key", s(&format!("f{i}"))), ("name", s(&format!("f{i}")))])]).ok().unwrap()).collect();
        element(&[provider.clone(), obj(vec![("value", store)]), element(&[boundary.clone(), V::Null, arr(items)])?])
    });
    let root = element(&[form, V::Null]).ok().unwrap();
    if let Err(e) = host_tree(&root) { panic!("{}", to_str(&e).unwrap_or_default()); }
    assert_eq!(calls.borrow().len(), 3);
    calls.borrow_mut().clear();
    assert!(call(&dispatch.borrow(), &[s("x")]).is_ok());
    let tree = host_tree(&root).ok().unwrap();
    assert_eq!(*calls.borrow(), vec!["f0".to_string()], "only the edited field renders again");
    let mut values = vec![];
    fn walk(nodes: &[Node], out: &mut Vec<String>) { for nd in nodes { if let Node::Tag { tag, props, kids } = nd { if tag == "input" { out.push(text(props, "value")); } walk(kids, out); } } }
    walk(&tree, &mut values);
    assert_eq!(values, vec!["x", "", ""]);
    assert!(unmount().is_ok());
}

#[cfg(test)]
#[test]
fn editing_an_input_keeps_the_label_index_until_its_id_changes() {
    use super::react::{element, port, unmount};
    use std::{cell::RefCell, rc::Rc};
    let setter = Rc::new(RefCell::new(V::Null));
    let save = setter.clone();
    let field = native(move |_| {
        let pair = port("react.useState", &[s("")]).unwrap()?;
        save.replace(property(&pair, &s("1"))?);
        let value = property(&pair, &s("0"))?;
        let id = if same_value(&value, &s("rename")) { "title" } else { "input" };
        element(&[s("input"), obj(vec![("id", s(id)), ("value", value)])])
    });
    let root = arr(vec![element(&[field, V::Null]).ok().unwrap(),
        element(&[s("span"), obj(vec![("id", s("title"))]), s("Name")]).ok().unwrap()]);
    let name = || labelled_name(&[("aria-labelledby".into(), s("title"))]);
    let indexed = || TREE.with(|t| t.borrow().as_ref().unwrap().labels.get().is_some());
    assert!(host_tree(&root).is_ok());
    assert_eq!(name(), "Name");
    assert!(call(&setter.borrow(), &[s("x")]).is_ok());
    assert!(host_tree(&root).is_ok() && indexed());
    assert_eq!(name(), "Name");
    assert!(call(&setter.borrow(), &[s("rename")]).is_ok());
    assert!(host_tree(&root).is_ok() && !indexed());
    assert_eq!(name(), "");
    assert!(unmount().is_ok());
}

#[cfg(test)]
#[test]
fn scalar_state_lives_in_egui_memory_and_goes_with_its_component() {
    // the react-egui pair's state slice: useState with a scalar keeps its value in egui's Memory under its place's Id,
    // a set changes it there, a new context takes the cells over, and unmounting drops them
    use super::react::{element, unmount};
    use std::{cell::RefCell, rc::Rc};
    let setter = Rc::new(RefCell::new(V::Null));
    let save = setter.clone();
    let field = native(move |_| {
        let pair = crate::adapters::state_cell(&[n(1.0)])?;
        save.replace(property(&pair, &s("1"))?);
        element(&[s("span"), V::Null, property(&pair, &s("0"))?])
    });
    let root = element(&[field, V::Null]).ok().unwrap();
    let frame = |ctx: &egui::Context| {
        let mut shown = String::new();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| { assert!(draw(ui, &root).is_ok()); shown = text_of(&host_tree(&root).ok().unwrap()); });
        out.textures_delta.clear();
        shown
    };
    let ctx = egui::Context::default();
    assert_eq!(frame(&ctx), "1");
    assert!(matches!(super::state_egui::kept()[..], [V::Num(x)] if x == 1.0), "the cell is in egui's Memory");
    assert!(call(&setter.borrow(), &[n(2.0)]).is_ok());
    assert_eq!(frame(&ctx), "2");
    assert!(matches!(super::state_egui::kept()[..], [V::Num(x)] if x == 2.0));
    let next = egui::Context::default();
    assert_eq!(frame(&next), "2", "a new context takes the cells over");
    assert!(unmount().is_ok());
    assert!(super::state_egui::kept().is_empty(), "unmounting drops the cells");
}

// the react-egui pair's lowering of the React features Dockview's React layer uses (feature table, Dec 28 2026):
// state.handle (useImperativeHandle), node.portal (createPortal), render.strict (StrictMode), render.keep-hidden (Activity)
#[cfg(test)]
mod lowering_tests {
    use super::*;
    use crate::adapters::react::{element, unmount};
    use std::{cell::Cell, rc::Rc};

    /// a component whose effect counts its runs and cleanups
    fn counted(runs: Rc<Cell<u32>>, cleans: Rc<Cell<u32>>) -> V {
        native(move |_| {
            let (r, c) = (runs.clone(), cleans.clone());
            let mount = native(move |_| { r.set(r.get() + 1); let c = c.clone(); Ok(native(move |_| { c.set(c.get() + 1); Ok(V::Undef) })) });
            crate::adapters::effect(&[mount, arr(vec![])])?;
            let st = crate::adapters::state_cell(&[s("kept")])?;
            element(&[s("span"), V::Null, property(&st, &s("0"))?])
        })
    }

    #[test]
    fn an_imperative_handle_is_what_the_ref_holds_until_unmount() {
        let rf = obj(vec![("current", V::Null)]);
        let given = rf.clone();
        let comp = native(move |_| {
            let make = native(|_| Ok(obj(vec![("name", s("panel"))])));
            crate::adapters::imperative_handle(&[given.clone(), make, arr(vec![])])?;
            element(&[s("div"), V::Null])
        });
        let root = element(&[comp, V::Null]).ok().unwrap();
        assert!(host_tree(&root).is_ok());
        assert_eq!(to_str(&property(&property(&rf, &s("current")).ok().unwrap(), &s("name")).ok().unwrap()).ok().unwrap(), "panel");
        assert!(unmount().is_ok());
        assert!(matches!(property(&rf, &s("current")).ok().unwrap(), V::Null), "cleared when the component goes");
    }

    #[test]
    fn a_forwarded_ref_reaches_the_component() {
        let seen = Rc::new(Cell::new(false));
        let saw = seen.clone();
        let inner = native(move |args| { saw.set(matches!(arg(args, 1), V::Obj(_))); element(&[s("i"), V::Null]) });
        let fwd = crate::adapters::forward_ref(&[inner]).ok().unwrap();
        let root = element(&[fwd, obj(vec![("ref", obj(vec![("current", V::Null)]))])]).ok().unwrap();
        assert!(host_tree(&root).is_ok());
        assert!(seen.get());
        assert!(unmount().is_ok());
    }

    #[test]
    fn strict_mode_replays_a_mounting_effect_once() {
        let (runs, cleans) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let strict = crate::adapters::strict(&[]).ok().unwrap();
        let root = element(&[strict, V::Null, element(&[counted(runs.clone(), cleans.clone()), V::Null]).ok().unwrap()]).ok().unwrap();
        assert_eq!(text_of(&host_tree(&root).ok().unwrap()), "kept");
        assert_eq!((runs.get(), cleans.get()), (2, 1), "run, clean up, run again");
        assert!(unmount().is_ok());
        assert_eq!(cleans.get(), 2);
    }

    #[test]
    fn a_hidden_activity_keeps_state_cleans_up_effects_and_runs_them_when_shown() {
        let (runs, cleans) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let comp = counted(runs.clone(), cleans.clone());
        let act = crate::adapters::activity(&[]).ok().unwrap();
        let tree = |mode: &str| element(&[act.clone(), obj(vec![("mode", s(mode))]), element(&[comp.clone(), V::Null]).ok().unwrap()]).ok().unwrap();
        let drawn = |root: &V| text_of(&host_tree(root).ok().unwrap());
        assert_eq!(drawn(&tree("visible")), "kept");
        assert_eq!((runs.get(), cleans.get()), (1, 0));
        let _ = drawn(&tree("hidden"));
        assert_eq!((runs.get(), cleans.get()), (1, 1), "hiding cleans the effect up");
        let _ = drawn(&tree("hidden"));
        assert_eq!((runs.get(), cleans.get()), (1, 1), "nothing runs while hidden");
        assert_eq!(text_of(&host_tree(&tree("visible")).ok().unwrap()), "kept", "state survives");
        assert_eq!((runs.get(), cleans.get()), (2, 1), "showing runs it again");
        assert!(unmount().is_ok());
    }

    #[test]
    fn layout_effects_run_before_after_commit_effects_and_a_changed_dependency_cleans_up_first() {
        // React's commit: every layout effect (child first) before any after-commit effect (child first); a changed
        // dependency runs the old cleanup before the new run, as Dockview's subscriptions rely on
        let log = Rc::new(std::cell::RefCell::new(String::new()));
        let logged = |name: &'static str, log: Rc<std::cell::RefCell<String>>, dep: V| {
            native(move |_| {
                let l = log.clone();
                let d = dep.clone();
                Ok(native(move |_| {
                    l.borrow_mut().push_str(&format!("{name}+{} ", to_str(&d)?));
                    let (l, d) = (l.clone(), d.clone());
                    Ok(native(move |_| { l.borrow_mut().push_str(&format!("{name}-{} ", to_str(&d)?)); Ok(V::Undef) }))
                }))
            })
        };
        let comp = |name: &'static str, inner: Option<V>, log: Rc<std::cell::RefCell<String>>| {
            native(move |args| {
                let dep = property(&args[0], &s("dep"))?;
                let after = call(&logged(name, log.clone(), dep.clone()), &[])?;
                crate::adapters::effect(&[after, arr(vec![dep.clone()])])?;
                let lay = call(&logged(if name == "child" { "Lchild" } else { "Lparent" }, log.clone(), dep.clone()), &[])?;
                crate::adapters::layout_effect(&[lay, arr(vec![dep.clone()])])?;
                match &inner { Some(c) => element(&[c.clone(), obj(vec![("dep", dep)])]), None => element(&[s("i"), V::Null]) }
            })
        };
        let child = comp("child", None, log.clone());
        let parent = comp("parent", Some(child), log.clone());
        let tree = |d: &str| element(&[parent.clone(), obj(vec![("dep", s(d))])]).ok().unwrap();
        assert!(host_tree(&tree("a")).is_ok());
        assert_eq!(log.borrow().trim(), "Lchild+a Lparent+a child+a parent+a");
        log.borrow_mut().clear();
        assert!(host_tree(&tree("b")).is_ok());
        assert_eq!(log.borrow().trim(), "Lchild-a Lparent-a Lchild+b Lparent+b child-a parent-a child+b parent+b");
        log.borrow_mut().clear();
        assert!(unmount().is_ok());
        assert!(log.borrow().contains("child-b") && log.borrow().contains("Lparent-b"));
    }

    #[test]
    fn portal_children_draw_where_the_host_says_or_in_place() {
        thread_local! { static HOSTED: Cell<u32> = const { Cell::new(0) }; }
        let container = obj(vec![("id", s("panel-1"))]);
        let comp = { let c = container.clone(); native(move |_| crate::adapters::portal(&[element(&[s("b"), V::Null, s("inside")]).ok().unwrap(), c.clone()])) };
        let root = element(&[s("div"), V::Null, element(&[comp, V::Null]).ok().unwrap()]).ok().unwrap();
        assert_eq!(text_of(&host_tree(&root).ok().unwrap()), "inside", "kept at its place in the tree");
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| { assert!(draw(ui, &root).is_ok()); });
        out.textures_delta.clear();
        fn host(ui: &mut egui::Ui, c: &V, kids: &[Node]) -> Option<Result<Option<Response>, V>> {
            if to_str(&property(c, &s("id")).ok()?).ok()? != "panel-1" { return None; }
            HOSTED.with(|h| h.set(h.get() + 1));
            Some(draw_nodes(ui, kids))
        }
        set_portal_host(Some(host));
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| { assert!(draw(ui, &root).is_ok()); });
        out.textures_delta.clear();
        set_portal_host(None);
        assert!(HOSTED.with(|h| h.get()) >= 1, "the host drew the children");
        assert!(unmount().is_ok());
    }
}
