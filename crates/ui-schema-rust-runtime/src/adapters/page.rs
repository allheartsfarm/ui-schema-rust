// A page as a browser keeps it, for any library that builds its screen with the DOM (Dockview, a vanilla widget, a
// framework's host elements): the node tree (elements, text, comments, fragments), attributes, inline styles, the
// style sheets its <style> elements hold, the states a shell reports (hover, active, focus ...), scroll offsets, and
// the boxes CSS layout gives every element (block, flex and grid by taffy; absolute boxes in their containing block;
// translate transforms; scrolling). Measuring (getBoundingClientRect, offset*, client*, scroll*) and hit testing
// (elementFromPoint) read these boxes, laid out again only when something changed, as a browser does.
// No runtime values and no egui: page_dom.rs answers the DOM's members over runtime values, page_egui.rs paints the
// boxes and turns egui's input into DOM events.
// Text is measured by the shell (`Fonts`): egui's fonts on screen, a recorded table in tests.
// Inline formatting is approximated: an element whose in-flow children are all inline-level lays them out in a
// wrapping row (no line boxes or baselines); calc() lengths are read as auto and counted.
use crate::adapters::page_css::{self, Media, Sheet, Tree};
use crate::adapters::style::{self, Computed, Len, Rgba};
use taffy::prelude::*;
use taffy::{Overflow, Point};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Document, Element, Text, Comment, Fragment }

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: Kind,
    /// lower-case for HTML elements, as written for SVG ones
    pub tag: String,
    pub svg: bool,
    pub attrs: Vec<(String, String)>,
    /// inline style declarations (the style attribute), in order
    pub style: Vec<(String, String, bool)>,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    /// a text or comment node's data
    pub text: String,
    pub scroll: (f64, f64),
    /// a shadow root's host element
    pub host: Option<usize>,
    /// an element's shadow root
    pub shadow: Option<usize>,
}

/// an element's boxes, in page coordinates (CSS px from the viewport's top left, after transforms and scrolling)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Boxes {
    /// border box: x, y, width, height
    pub border: [f64; 4],
    /// border widths top, right, bottom, left
    pub borders: [f64; 4],
    pub padding: [f64; 4],
    /// content size including overflow (scrollWidth, scrollHeight)
    pub scroll_size: [f64; 2],
    /// where offsetLeft/offsetTop count from: the offset parent's border box origin
    pub offset_parent: Option<usize>,
    /// the clip rectangle its overflowing ancestors leave (x, y, w, h)
    pub clip: Option<[f64; 4]>,
}

/// the shell's text measuring: a run of text in a computed style, wrapped at `max_width` when given -> (width, height)
pub trait Fonts {
    fn measure(&self, text: &str, style: &Computed, max_width: Option<f64>) -> (f64, f64);
    /// the height of an inline box's content area in a font (what getBoundingClientRect gives a span): the font's
    /// ascent plus descent, about 1.15em for common sans-serif faces
    fn content_height(&self, style: &Computed) -> f64 { style.font_size * 1.15 }
    /// the font's average and widest character width at the style's size (OS/2 xAvgCharWidth, head xMax - xMin),
    /// when the fonts know them
    fn char_widths(&self, _style: &Computed) -> Option<(f64, f64)> { None }
    /// the font's ascent and descent at the style's size, which make up its content height
    fn ascent_descent(&self, style: &Computed) -> (f64, f64) { let h = self.content_height(style); (h * 0.8, h * 0.2) }
    /// the font's x-height at the style's size
    fn x_height(&self, style: &Computed) -> f64 { style.font_size * 0.5 }
}

/// a fixed-advance measure (each character 0.5em wide, lines 1.2em), for tests and shells with no fonts
pub struct PlainFonts;
impl Fonts for PlainFonts {
    fn measure(&self, text: &str, s: &Computed, max_width: Option<f64>) -> (f64, f64) {
        let w = text.chars().count() as f64 * s.font_size * 0.5;
        let lh = s.line_height_px().unwrap_or(s.font_size * 1.2);
        match max_width { Some(m) if m > 0.0 && w > m => (m, (w / m).ceil() * lh), _ => (w, lh) }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Counts { pub calc: usize, pub unknown_selectors: usize, pub whole_restyles: usize, pub part_restyles: usize, pub kept_layouts: usize,
    /// layouts that kept the last layout tree (only the boxes whose inputs changed, and their ancestors, were laid out again)
    pub kept_trees: usize,
    /// elements that took an equivalent element's style instead of a cascade of their own (style.share)
    pub shared_styles: usize,
    /// elements styled by a restyle pass (shared or cascaded), whole or partial
    pub styled_elements: usize }

/// the layout tree a page keeps between layouts (concept tree.invalidate, layout stage): a new layout with the same tree
/// shape sets only the styles and texts that changed, which dirties those nodes and their ancestors, and taffy's
/// per-node caches answer for the rest
/// a new node holding `kids`, which leave whatever parent holds them now (a kept child moved under a new wrapper or a new
/// element): Taffy's new_with_children leaves them listed in their old parent too, whose removal would then orphan them
fn new_parent(t: &mut TaffyTree<Leaf>, st: Style, kids: &[NodeId]) -> NodeId {
    let id = t.new_leaf(st).unwrap();
    if !kids.is_empty() { t.set_children(id, kids).unwrap(); }
    id
}
struct KeptTree {
    t: TaffyTree<Leaf>,
    root: NodeId,
    /// what each text leaf measured with: its text and its parent's style
    texts: std::collections::HashMap<NodeId, (String, Computed)>,
    /// the style a node was built with, where the calc() or static-position passes changed it since
    built: std::collections::HashMap<NodeId, Style>,
    /// the measure it was laid out with (another one measures differently)
    fonts: usize,
    /// each element's part of the tree (None: not laid out), and its node
    recs: Vec<Option<Rec>>,
    map: Vec<Option<NodeId>>,
    /// absolute and fixed boxes laid out in a containing block other than their parent: element -> containing block
    /// (usize::MAX: the viewport), and the empty box marking where each would have flowed
    abs: std::collections::BTreeMap<usize, usize>,
    marks: std::collections::HashMap<usize, NodeId>,
    /// the containing blocks given absolute children last time, with them
    abs_given: std::collections::HashMap<usize, Vec<NodeId>>,
    /// elements whose lengths use calc()
    calc_els: std::collections::BTreeSet<usize>,
    /// which layout this is (a record visited in it carries the same stamp)
    stamp: u64,
    /// made since the page last had one: everything is built
    fresh: bool,
    /// atomic inlines with lines of their own, by the element whose part holds them: (that part, the box, the line's
    /// strut above and below the baseline, half the x-height for vertical-align: middle); the part's padding puts the
    /// box's first baseline on the line's
    line_parts: std::collections::HashMap<usize, Vec<(NodeId, NodeId, f64, f64, Option<f64>)>>,
    /// elements a rebuilt parent no longer lays out (dropped after the layout unless laid out elsewhere in it)
    gone: Vec<usize>,
    /// each orthogonal flow root's content size as its tree last measured it (physical width, height)
    vsizes: std::collections::HashMap<usize, (f32, f32)>,
}
/// one element's part of the kept tree (concept tree.invalidate, layout stage: an element is built again only when its
/// own layout style, its children or its text changed; otherwise its node and everything under it stand)
struct Rec {
    id: NodeId,
    /// its children as built (in-flow elements, text runs, wrappers, marks, ::before/::after), absolute ones not included
    flow: Vec<NodeId>,
    /// the nodes it made that are no element's: anonymous wrappers and static-position marks
    extras: Vec<NodeId>,
    texts: Vec<(usize, NodeId)>,
    /// its ::before and ::after leaves
    gens: [Option<NodeId>; 2],
    /// the element children it built, and those of them laid out elsewhere (absolute)
    kids: Vec<usize>,
    calc: Option<(Vec<(&'static str, String)>, f64, f64)>,
    stamp: u64,
    /// an orthogonal flow root's own tree (a vertical box in horizontal writing): its children are laid out there in
    /// the box's logical axes, and `id` is a leaf as big as that tree measures
    inner: Option<NodeId>,
}
impl KeptTree {
    fn new(fonts: usize) -> KeptTree {
        let mut t: TaffyTree<Leaf> = TaffyTree::new();
        t.disable_rounding();
        let root = t.new_leaf(Style { display: Display::Block, ..Style::default() }).unwrap();
        KeptTree { t, root, texts: Default::default(), built: Default::default(), fonts, recs: vec![], map: vec![], abs: Default::default(), marks: Default::default(), abs_given: Default::default(), calc_els: Default::default(), stamp: 0, line_parts: Default::default(), fresh: true, gone: vec![], vsizes: Default::default() }
    }
    /// the style a node was built with (before calc() and static-position passes changed it)
    fn built_style(&self, id: NodeId) -> &Style { self.built.get(&id).unwrap_or_else(|| self.t.style(id).unwrap()) }
    /// set a node's style when it differs from what it was built with (an equal one keeps its layout cache)
    fn put_style(&mut self, id: NodeId, st: Style) { if *self.built_style(id) != st { self.built.remove(&id); self.t.set_style(id, st).unwrap(); } }
    fn put_children(&mut self, id: NodeId, kids: &[NodeId]) { if self.t.children(id).unwrap() != kids { self.t.set_children(id, kids).unwrap(); } }
    /// a freed element's part leaves the tree whatever layout last visited it (it is in no tree now)
    fn free_rec(&mut self, n: usize) {
        let Some(r) = self.recs.get_mut(n).and_then(|r| r.take()) else { return };
        for x in r.extras.iter().chain(r.texts.iter().map(|t| &t.1)).chain(r.gens.iter().flatten()).chain(r.inner.iter()) { self.drop_node(*x); }
        self.drop_node(r.id);
        self.map[n] = None; self.abs.remove(&n); self.marks.remove(&n); self.calc_els.remove(&n); self.abs_given.remove(&n);
    }
    fn drop_node(&mut self, id: NodeId) { self.built.remove(&id); self.texts.remove(&id); let _ = self.t.remove(id); }
    /// an element's part, and every part under it not laid out in this layout, leaves the tree
    fn drop_rec(&mut self, n: usize) {
        let Some(r) = self.recs.get_mut(n).and_then(|r| r.take()) else { return };
        if r.stamp == self.stamp { self.recs[n] = Some(r); return; }
        for k in &r.kids { self.drop_rec(*k); }
        for x in r.extras.iter().chain(r.texts.iter().map(|t| &t.1)).chain(r.gens.iter().flatten()).chain(r.inner.iter()) { self.drop_node(*x); }
        self.drop_node(r.id);
        self.map[n] = None; self.abs.remove(&n); self.marks.remove(&n); self.calc_els.remove(&n); self.line_parts.remove(&n);
    }
}

/// a transition running on one property of one element (CSS Transitions 1): from its value before the change to the
/// one after, over its duration after its delay, eased by its timing function
#[derive(Clone, Debug)]
pub struct Transition { pub node: usize, pub prop: &'static str, pub from: TVal, pub to: TVal, pub start: f64, pub delay: f64, pub dur: f64, pub ease: Ease }
/// an animatable value: a number (opacity), a length as px plus a percentage (CSS interpolates the two parts apart,
/// so 75% to 0px passes through calc(px + %)), or a colour
#[derive(Clone, Debug, PartialEq)]
pub enum TVal { Num(f64), Len(f64, f64), Col(Rgba), Tf(std::rc::Rc<Vec<TfFn>>) }
/// one transform function as written: its name (lower case) and its arguments as number and unit ("px", "%", "deg",
/// "" ...); an empty list is `none`
pub type TfFn = (String, Vec<(f64, String)>);
fn tf_list(v: &str) -> Vec<TfFn> {
    let v = v.trim();
    if v.is_empty() || v == "none" { return vec![]; }
    style::words(v).iter().filter_map(|f| {
        let (name, args) = f.split_once('(')?;
        let args = args.trim_end_matches(')').split(',').map(str::trim).filter(|a| !a.is_empty()).map(|a| {
            let at = a.find(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '+')).unwrap_or(a.len());
            (a[..at].parse::<f64>().unwrap_or(0.0), a[at..].trim().to_ascii_lowercase())
        }).collect();
        Some((name.trim().to_ascii_lowercase(), args))
    }).collect()
}
fn tf_text(l: &[TfFn]) -> String {
    if l.is_empty() { return "none".into(); }
    l.iter().map(|(n, a)| format!("{}({})", n, a.iter().map(|(x, u)| format!("{}{}", style::num_text(*x), u)).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join(" ")
}
/// a function's identity value with the same name and units (CSS Transforms 1, 9: none becomes the other list's
/// functions at their identity)
fn tf_identity(f: &TfFn) -> TfFn {
    let one = f.0.starts_with("scale");
    (f.0.clone(), f.1.iter().map(|(_, u)| (if one { 1.0 } else { 0.0 }, u.clone())).collect())
}
/// two transform lists at t: function by function when their names and units match (none taking the other's identity),
/// else through their matrices decomposed into translate, rotate, the rest and scale (CSS Transforms 1, 9 and 2D
/// unmatrix), with the box's size for percentages
fn tf_lerp(a: &[TfFn], b: &[TfFn], t: f64, size: (f64, f64)) -> Vec<TfFn> {
    let ident_a: Vec<TfFn>; let ident_b: Vec<TfFn>;
    let (a, b) = if a.is_empty() { ident_a = b.iter().map(tf_identity).collect(); (&ident_a[..], b) } else if b.is_empty() { ident_b = a.iter().map(tf_identity).collect(); (a, &ident_b[..]) } else { (a, b) };
    let same = a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.0 == y.0 && x.1.len() == y.1.len() && x.1.iter().zip(&y.1).all(|(p, q)| p.1 == q.1));
    if same {
        return a.iter().zip(b).map(|(x, y)| (x.0.clone(), x.1.iter().zip(&y.1).map(|(p, q)| (p.0 + (q.0 - p.0) * t, p.1.clone())).collect())).collect();
    }
    let mat = |l: &[TfFn]| { let mut c = Computed::root(16.0); std::rc::Rc::make_mut(&mut c.other).push(("transform".into(), tf_text(l))); transform_of(&c, size.0, size.1).unwrap_or(IDENTITY) };
    let (da, db) = (unmatrix(mat(a)), unmatrix(mat(b)));
    let (mut da, mut db) = (da, db);
    // (a flipped axis on one side only: the flip goes into the angle; the shorter way round)
    if (da[2] < 0.0 && db[3] < 0.0) || (da[3] < 0.0 && db[2] < 0.0) { da[2] = -da[2]; da[3] = -da[3]; da[4] += if da[4] < 0.0 { 180.0 } else { -180.0 }; }
    if da[4] == 0.0 { da[4] = 360.0; } if db[4] == 0.0 { db[4] = 360.0; }
    if (da[4] - db[4]).abs() > 180.0 { if da[4] > db[4] { da[4] -= 360.0 } else { db[4] -= 360.0 } }
    let mut r = [0.0; 9]; for i in 0..9 { r[i] = da[i] + (db[i] - da[i]) * t; }
    let m = recompose(r);
    vec![("matrix".into(), m.iter().map(|x| (*x, String::new())).collect())]
}
/// a 2D matrix as [translate x, y, scale x, y, angle (deg), m11, m12, m21, m22]
fn unmatrix(m: Affine) -> [f64; 9] {
    let (mut r0, mut r1) = ([m[0], m[1]], [m[2], m[3]]);
    let (mut sx, mut sy) = (r0[0].hypot(r0[1]), r1[0].hypot(r1[1]));
    if r0[0] * r1[1] - r0[1] * r1[0] < 0.0 { if r0[0] < r1[1] { sx = -sx } else { sy = -sy } }
    if sx != 0.0 { r0 = [r0[0] / sx, r0[1] / sx]; }
    if sy != 0.0 { r1 = [r1[0] / sy, r1[1] / sy]; }
    let angle = r0[1].atan2(r0[0]);
    let (mut m11, mut m12, mut m21, mut m22) = (r0[0], r0[1], r1[0], r1[1]);
    if angle != 0.0 {
        let (sn, cs) = (-angle.sin(), angle.cos());
        let (a11, a12, a21, a22) = (m11, m12, m21, m22);
        m11 = cs * a11 + sn * a21; m12 = cs * a12 + sn * a22; m21 = -sn * a11 + cs * a21; m22 = -sn * a12 + cs * a22;
    }
    [m[4], m[5], sx, sy, angle.to_degrees(), m11, m12, m21, m22]
}
fn recompose(d: [f64; 9]) -> Affine {
    let a = d[4].to_radians();
    let mut m = translation(d[0], d[1]);
    m = mul(m, [a.cos(), a.sin(), -a.sin(), a.cos(), 0.0, 0.0]);
    m = mul(m, [d[5], d[6], d[7], d[8], 0.0, 0.0]);
    mul(m, [d[2], 0.0, 0.0, d[3], 0.0, 0.0])
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ease { Bezier(f64, f64, f64, f64), Steps(u32, bool) }
/// the properties whose transitions run here: the ones a page's look and boxes read
const ANIMATED: &[&str] = &["opacity", "color", "background-color", "top", "right", "bottom", "left", "width", "height", "transform"];
/// whether an animated property's value is the same in two styles (read in place, nothing parsed)
fn same_animated(a: &Computed, b: &Computed, p: &str) -> bool {
    match p {
        "opacity" => a.opacity == b.opacity, "color" => a.color == b.color, "background-color" => a.background == b.background,
        "top" => a.inset[0] == b.inset[0], "right" => a.inset[1] == b.inset[1], "bottom" => a.inset[2] == b.inset[2], "left" => a.inset[3] == b.inset[3],
        "width" => a.width == b.width, "height" => a.height == b.height,
        "transform" => other(a, "transform") == other(b, "transform"),
        _ => false,
    }
}
fn tval(c: &Computed, p: &str) -> Option<TVal> {
    let px = |l: &Len| match l { Len::Px(x) => Some(TVal::Len(*x, 0.0)), Len::Pct(p) => Some(TVal::Len(0.0, *p)), _ => None };
    match p {
        "opacity" => Some(TVal::Num(c.opacity)), "color" => Some(TVal::Col(c.color)), "background-color" => Some(TVal::Col(c.background)),
        "top" => px(&c.inset[0]), "right" => px(&c.inset[1]), "bottom" => px(&c.inset[2]), "left" => px(&c.inset[3]),
        "width" => px(&c.width), "height" => px(&c.height),
        "transform" => Some(TVal::Tf(std::rc::Rc::new(tf_list(&other(c, "transform").unwrap_or_default())))),
        _ => None,
    }
}
/// write a shown value; a length with both parts resolves its percentage against `basis` (the containing block's
/// width and height as last laid out)
fn set_tval(c: &mut Computed, p: &str, v: TVal, basis: (f64, f64)) {
    if let TVal::Tf(l) = &v {
        let o = std::rc::Rc::make_mut(&mut c.other);
        o.retain(|(k, _)| k != "transform"); o.push(("transform".into(), tf_text(l)));
        return;
    }
    let v = match v {
        TVal::Len(x, 0.0) => TVal::Num(x),
        TVal::Len(0.0, q) => { let l = Len::Pct(q); match p { "top" => c.inset[0] = l, "right" => c.inset[1] = l, "bottom" => c.inset[2] = l, "left" => c.inset[3] = l, "width" => c.width = l, "height" => c.height = l, _ => {} } return; }
        TVal::Len(x, q) => TVal::Num(x + q / 100.0 * if matches!(p, "top" | "bottom" | "height") { basis.1 } else { basis.0 }),
        v => v,
    };
    match (p, v) {
        ("opacity", TVal::Num(x)) => c.opacity = x, ("color", TVal::Col(x)) => c.color = x, ("background-color", TVal::Col(x)) => c.background = x,
        ("top", TVal::Num(x)) => c.inset[0] = Len::Px(x), ("right", TVal::Num(x)) => c.inset[1] = Len::Px(x), ("bottom", TVal::Num(x)) => c.inset[2] = Len::Px(x), ("left", TVal::Num(x)) => c.inset[3] = Len::Px(x),
        ("width", TVal::Num(x)) => c.width = Len::Px(x), ("height", TVal::Num(x)) => c.height = Len::Px(x), _ => {}
    }
}
fn lerp(a: &TVal, b: &TVal, t: f64, size: (f64, f64)) -> TVal {
    let (a, b) = (a.clone(), b.clone());
    match (a, b) {
        (TVal::Tf(x), TVal::Tf(y)) => TVal::Tf(std::rc::Rc::new(tf_lerp(&x, &y, t, size))),
        (TVal::Num(x), TVal::Num(y)) => TVal::Num(x + (y - x) * t),
        (TVal::Len(x, p), TVal::Len(y, q)) => TVal::Len(x + (y - x) * t, p + (q - p) * t),
        // colours interpolate premultiplied by alpha (CSS Color 4, 12.3)
        (TVal::Col(x), TVal::Col(y)) => { let al = x.a + (y.a - x.a) * t; let m = |p: f64, q: f64| if al <= 0.0 { 0.0 } else { (p * x.a + (q * y.a - p * x.a) * t) / al };
            TVal::Col(Rgba { r: m(x.r, y.r), g: m(x.g, y.g), b: m(x.b, y.b), a: al }) }
        (_, b) => b,
    }
}
/// a <time> in ms: 300ms, .3s, calc() of times and numbers multiplied and divided
pub fn time_ms(t: &str) -> Option<f64> {
    let t = t.trim();
    if let Some(inner) = t.strip_prefix("calc(").and_then(|x| x.strip_suffix(')')) {
        let mut acc: Option<f64> = None; let mut op = '*'; let mut unit = false;
        for tok in inner.replace('*', " * ").replace('/', " / ").split_whitespace() {
            if tok == "*" || tok == "/" { op = tok.chars().next().unwrap(); continue; }
            let (v, has) = match time_ms(tok) { Some(v) if tok.ends_with('s') => (v, true), _ => (tok.trim_matches(|c| c == '(' || c == ')').parse::<f64>().ok()?, false) };
            unit |= has;
            acc = Some(match acc { None => v, Some(a) => if op == '*' { a * v } else { a / v } });
        }
        return if unit { acc } else { None };
    }
    if let Some(x) = t.strip_suffix("ms") { return x.parse().ok(); }
    if let Some(x) = t.strip_suffix('s') { return x.parse::<f64>().ok().map(|v| v * 1000.0); }
    None
}
fn ease_of(t: &str) -> Option<Ease> {
    let t = t.trim();
    Some(match t {
        "ease" => Ease::Bezier(0.25, 0.1, 0.25, 1.0), "linear" => Ease::Bezier(0.0, 0.0, 1.0, 1.0), "ease-in" => Ease::Bezier(0.42, 0.0, 1.0, 1.0),
        "ease-out" => Ease::Bezier(0.0, 0.0, 0.58, 1.0), "ease-in-out" => Ease::Bezier(0.42, 0.0, 0.58, 1.0), "step-start" => Ease::Steps(1, true), "step-end" => Ease::Steps(1, false),
        _ => {
            let (name, args) = t.split_once('(')?; let args: Vec<&str> = args.trim_end_matches(')').split(',').map(str::trim).collect();
            match name {
                "cubic-bezier" if args.len() == 4 => { let v: Vec<f64> = args.iter().filter_map(|a| a.parse().ok()).collect(); if v.len() != 4 { return None; } Ease::Bezier(v[0], v[1], v[2], v[3]) }
                "steps" => Ease::Steps(args.first()?.parse().ok()?, matches!(args.get(1).copied(), Some("start" | "jump-start"))),
                _ => return None,
            }
        }
    })
}
/// an easing as getComputedStyle writes it (its keyword when it is one)
pub fn ease_text(e: Ease) -> String {
    match e {
        Ease::Bezier(a, b, c, d) => match (a, b, c, d) {
            (0.25, 0.1, 0.25, 1.0) => "ease".into(), (0.0, 0.0, 1.0, 1.0) => "linear".into(), (0.42, 0.0, 1.0, 1.0) => "ease-in".into(),
            (0.0, 0.0, 0.58, 1.0) => "ease-out".into(), (0.42, 0.0, 0.58, 1.0) => "ease-in-out".into(),
            _ => format!("cubic-bezier({}, {}, {}, {})", style::num_text(a), style::num_text(b), style::num_text(c), style::num_text(d)),
        },
        Ease::Steps(1, true) => "steps(1, start)".into(), Ease::Steps(1, false) => "steps(1)".into(),
        Ease::Steps(n, start) => if start { format!("steps({n}, start)") } else { format!("steps({n})") },
    }
}
/// the eased progress at t (0..1): a cubic Bézier solved for x, or a step function
fn eased(e: Ease, t: f64) -> f64 {
    match e {
        Ease::Steps(n, start) => { let n = n.max(1) as f64; let s = if start { (t * n).floor() + 1.0 } else { (t * n).floor() }; (s / n).clamp(0.0, 1.0) }
        Ease::Bezier(x1, y1, x2, y2) => {
            let b = |a: f64, c: f64, s: f64| 3.0 * (1.0 - s) * (1.0 - s) * s * a + 3.0 * (1.0 - s) * s * s * c + s * s * s;
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..40 { let mid = (lo + hi) / 2.0; if b(x1, x2, mid) < t { lo = mid; } else { hi = mid; } }
            b(y1, y2, (lo + hi) / 2.0)
        }
    }
}
/// the transitions an element's style declares: (property, duration ms, delay ms, easing), the lists read in
/// declaration order (the shorthand sets all four, a longhand its own), shorter lists repeating (CSS Transitions 1, 2)
pub fn transitions_of(c: &Computed) -> Vec<(String, f64, f64, Ease)> {
    if !c.other.iter().any(|(k, _)| k.starts_with("transition")) { return vec![]; }
    let split = |v: &str| -> Vec<String> { let (mut out, mut depth, mut cur) = (vec![], 0, String::new()); for ch in v.chars() { match ch { '(' => depth += 1, ')' => depth -= 1, ',' if depth == 0 => { out.push(cur.trim().to_string()); cur.clear(); continue; } _ => {} } cur.push(ch); } if !cur.trim().is_empty() { out.push(cur.trim().to_string()); } out };
    let (mut props, mut durs, mut delays, mut eases): (Vec<String>, Vec<f64>, Vec<f64>, Vec<Ease>) = (vec!["all".into()], vec![0.0], vec![0.0], vec![ease_of("ease").unwrap()]);
    let mut any = false;
    for (k, v) in c.other.iter() {
        match k.as_str() {
            "transition" => {
                any = true; props.clear(); durs.clear(); delays.clear(); eases.clear();
                for item in split(v) {
                    let (mut prop, mut times, mut ease) = ("all".to_string(), vec![], ease_of("ease").unwrap());
                    // tokens, keeping a function's arguments together
                    let mut toks = vec![]; let (mut depth, mut cur) = (0, String::new());
                    for ch in item.chars() { match ch { '(' => depth += 1, ')' => depth -= 1, ' ' if depth == 0 => { if !cur.is_empty() { toks.push(std::mem::take(&mut cur)); } continue; } _ => {} } cur.push(ch); }
                    if !cur.is_empty() { toks.push(cur); }
                    for tk in toks { if let Some(ms) = time_ms(&tk) { times.push(ms); } else if let Some(e) = ease_of(&tk) { ease = e; } else if tk != "normal" && tk != "allow-discrete" { prop = tk; } }
                    props.push(prop); durs.push(times.first().copied().unwrap_or(0.0)); delays.push(times.get(1).copied().unwrap_or(0.0)); eases.push(ease);
                }
            }
            "transition-property" => { any = true; props = split(v); }
            "transition-duration" => { any = true; durs = split(v).iter().map(|x| time_ms(x).unwrap_or(0.0)).collect(); }
            "transition-delay" => { any = true; delays = split(v).iter().map(|x| time_ms(x).unwrap_or(0.0)).collect(); }
            "transition-timing-function" => { any = true; eases = split(v).iter().map(|x| ease_of(x).unwrap_or(Ease::Bezier(0.25, 0.1, 0.25, 1.0))).collect(); }
            _ => {}
        }
    }
    if !any || props.is_empty() { return vec![]; }
    let at = |i: usize, l: usize| if l == 0 { 0 } else { i % l };
    props.iter().enumerate().filter(|(_, p)| p.as_str() != "none").map(|(i, p)| (p.clone(), durs.get(at(i, durs.len())).copied().unwrap_or(0.0), delays.get(at(i, delays.len())).copied().unwrap_or(0.0), eases.get(at(i, eases.len())).copied().unwrap_or(Ease::Bezier(0.25, 0.1, 0.25, 1.0)))).collect()
}

/// one mutation record's facts: "childList" (added, removed, the siblings around them), "attributes" (its name and old
/// value) or "characterData" (the old text)
#[derive(Clone, Debug)]
pub struct Mutation { pub kind: &'static str, pub target: usize, pub added: Vec<usize>, pub removed: Vec<usize>, pub prev: Option<usize>, pub next: Option<usize>, pub attr: Option<String>, pub old: Option<String> }
pub struct Page {
    pub nodes: Vec<Node>,
    pub media: Media,
    /// states the shell reports: (node, state)
    pub states: Vec<(usize, String)>,
    /// style sheets added outside the tree (adoptedStyleSheets, a shell's own)
    pub extra_sheets: Vec<Sheet>,
    computed: Vec<Option<Computed>>,
    boxes: Vec<Option<Boxes>>,
    /// ::before / ::after boxes: (node, "before"|"after", boxes, computed, content)
    pub generated: Vec<(usize, String, Boxes, Computed, String)>,
    /// laid-out text runs: (text node, box)
    pub text_boxes: Vec<(usize, [f64; 4])>,
    /// each element's scale from transforms (its own and its ancestors'), 1 for none: painting sizes its text by it
    pub scales: Vec<f64>,
    /// a rotated or skewed box's border box as its four corners (top left, top right, bottom right, bottom left), for
    /// elements and then ::before/::after boxes (index nodes.len() + i); its place in `boxes` is their bounding box
    pub quads: Vec<Option<[[f64; 2]; 4]>>,
    sheet_cache: Option<std::rc::Rc<Vec<Sheet>>>,
    /// each shadow root's sheets, made with sheet_cache
    shadow_sheets: Vec<(usize, Vec<Sheet>)>,
    /// counts changes to the tree and its attributes (live lists are read again when it moved)
    pub tree_gen: u64,
    /// the mutations since script last took them (DOM 4.3 mutation records), kept only while an observer watches
    pub mutations: Vec<Mutation>,
    pub record_mutations: bool,
    /// the page clock (ms) the shell sets before each layout, the transitions running on it, and the ones that ran
    /// out or started since the shell last looked (node, property, elapsed seconds)
    pub clock: f64,
    pub transitions: Vec<Transition>,
    pub transitions_ended: Vec<(usize, String, f64)>,
    pub transitions_started: Vec<(usize, String)>,
    /// the page clock the running transitions were last moved to
    ticked_at: f64,
    /// each text node's collapsible space at its ends that stays (CSS Text 3 4.1.1, white-space processing across the
    /// block's inline content: one space between words, none at the block's start or end): bit 1 its leading space,
    /// bit 2 its trailing one (a text of spaces only keeps one space when bit 1 is set)
    pub space_marks: Vec<u8>,
    /// each shadow root's adoptedStyleSheets
    pub shadow_adopted: Vec<(usize, Vec<Sheet>)>,
    dirty: bool,
    /// what the next layout must restyle (concept tree.invalidate, style stage): everything, or the subtrees of these
    /// elements (a change to an element's attributes, inline style or children reaches only its own subtree, its later
    /// siblings when a sheet has sibling or child-position selectors, and the whole page when one has :has())
    restyle_all: bool,
    /// (element, whether it matters only through sibling or child-position selectors: its children changed)
    /// and what changed there, when it is only names (".class", "#id", "[attr"): a :has() whose argument names none of
    /// them can't flip (None: anything, a node came or went)
    restyle_roots: Vec<(usize, bool, Option<Vec<String>>)>,
    /// whether the next layout must lay boxes out again whatever the restyle finds (the tree or its text changed, an
    /// attribute a box reads moved); else only a restyle that changed a layout input does (concept tree.invalidate,
    /// layout stage: a colour or cursor change keeps every box)
    relayout: bool,
    /// whether any shadow root was ever made (flat-tree walks are plain child walks until one is)
    any_shadow: bool,
    /// what the sheets' selectors can reach beyond an element's subtree: (siblings, ancestors), with sheet_cache
    sheet_reach: (bool, bool),
    /// the keys of the elements whose :has() a descendant's change can flip (None among them: any element)
    has_keys: Vec<Option<String>>,
    /// every name inside a :has() argument (page_css::has_names)
    has_names: std::collections::HashSet<String>,
    /// every name in a compound followed by + or ~ (page_css::sibling_names): a class or attribute change reaches its
    /// later siblings only when it names one; child-position selectors move only with the tree
    sib_names: std::collections::HashSet<String>,
    pub counts: Counts,
    /// elements whose class or inline style changed since the shell last looked (their transitions end next frame)
    pub touched: Vec<usize>,
    /// the last layout's tree, kept for the next one
    kept_tree: Option<KeptTree>,
    /// elements whose part of the layout tree is built again next layout (their layout style, children or text
    /// changed), and whether every part is
    layout_dirty: Vec<usize>,
    rebuild_all: bool,
    /// during a layout: (built again, something under it is, every element is)
    build_marks: (Vec<bool>, Vec<bool>, bool),
    /// each element's layout style as last made from its computed style (made again only when that changed)
    styled: Vec<Option<(Computed, Style, Vec<(&'static str, String)>)>>,
    /// nodes out of every tree since the last sweep (made, or removed from a parent): what may have become garbage
    loose: Vec<usize>,
    /// how many loose trees the last sweep found still held (the next sweep waits for that many more)
    loose_held: usize,
    /// freed slots, reused by the next nodes made
    free: Vec<usize>,
    /// the text controls' edit state (their value once typed or set, selection, input method composition), by node
    pub fields: std::collections::HashMap<usize, Field>,
}

/// a text control's edit state, as HTML keeps it (value mode "value"): the value once the user or a script set it (the
/// dirty value; until then the control shows its default, the value attribute or a textarea's text), the selection in
/// UTF-16 code units (start, end, backward), an input method's composition range, and the undo history of the user's edits
#[derive(Clone, Debug, Default)]
pub struct Field {
    pub value: Option<String>,
    pub sel: (usize, usize),
    pub backward: bool,
    pub composing: Option<(usize, usize)>,
    /// (value, selection) before each of the user's edits, newest last; and the ones undone, for redo
    pub undo: Vec<(String, (usize, usize))>,
    pub redo: Vec<(String, (usize, usize))>,
    /// the kind of the last edit (typing runs undo as one step, as browsers group them)
    pub last_edit: String,
    /// a checkbox's or radio button's checkedness once the user or a script set it (until then its checked attribute)
    pub checked: Option<bool>,
}

const DOCUMENT: usize = 0;

/// the properties that only paint (or only hit-test): a change to them alone keeps every box
const PAINT_ONLY: &[&str] = &["cursor", "pointer-events", "user-select", "-webkit-user-select", "outline", "outline-color", "outline-style", "outline-width", "outline-offset", "box-shadow", "text-shadow",
    "transition", "transition-property", "transition-duration", "transition-delay", "transition-timing-function", "animation", "will-change", "filter", "backdrop-filter", "background-image", "background-color",
    "fill", "stroke", "stroke-width", "caret-color", "accent-color", "mix-blend-mode", "border-color", "border-top-color", "border-right-color", "border-bottom-color", "border-left-color", "color-scheme", "touch-action"];
/// two computed styles that lay out the same: equal once their paint-only values are set aside
fn same_layout(a: &Computed, b: &Computed) -> bool {
    if a == b { return true; }
    let strip = |c: &Computed| { let mut x = c.clone(); x.color = b.color; x.background = b.background; x.opacity = b.opacity; x.border_color = b.border_color; x.radius = b.radius.clone(); x.z_index = b.z_index;
        x.visibility = b.visibility.clone(); x.text_decoration_line = b.text_decoration_line.clone(); x.vars = Default::default(); std::rc::Rc::make_mut(&mut x.other).retain(|(k, _)| !PAINT_ONLY.contains(&k.as_str()) && !k.starts_with("--")); x };
    strip(a) == strip(b)
}

/// the browser's default style sheet, the parts a layout depends on (HTML's rendering section): margins of the body,
/// paragraphs, headings and lists, heading sizes and weights, list indents, bold, italic and monospace tags, and form
/// controls' padding, borders and backgrounds (Chromium's html.css)
const UA_SHEET: &str = "body{margin:8px} p,blockquote,figure,dl,pre{margin-top:1em;margin-bottom:1em} blockquote,figure{margin-left:40px;margin-right:40px} \
h1{font-size:2em;margin-top:.67em;margin-bottom:.67em} h2{font-size:1.5em;margin-top:.83em;margin-bottom:.83em} h3{font-size:1.17em;margin-top:1em;margin-bottom:1em} \
h4{margin-top:1.33em;margin-bottom:1.33em} h5{font-size:.83em;margin-top:1.67em;margin-bottom:1.67em} h6{font-size:.67em;margin-top:2.33em;margin-bottom:2.33em} \
h1,h2,h3,h4,h5,h6,b,strong,th{font-weight:bold} ul,ol,menu{margin-top:1em;margin-bottom:1em;padding-left:40px} ul ul,ul ol,ol ul,ol ol{margin-top:0;margin-bottom:0} \
em,i,cite,var,dfn{font-style:italic} pre,code,kbd,samp,tt{font-family:monospace} pre{white-space:pre} \
hr{margin:.5em auto;border-style:inset;border-width:1px} center{text-align:center} \
small,sub,sup{font-size:smaller} sub{vertical-align:sub} sup{vertical-align:super} \
input{padding:1px 2px;border:2px inset #767676;background-color:#fff} input[type=checkbox]{margin:3px 3px 3px 4px;padding:0;border:0} \
input[type=radio]{margin:3px 3px 0 5px;padding:0;border:0} input[type=range]{margin:2px;padding:0;border:0} \
input[type=hidden]{display:none} textarea{padding:2px;border:1px solid #767676;background-color:#fff} select{border:1px solid #767676;background-color:#fff} \
button,input[type=button],input[type=submit],input[type=reset]{padding:1px 6px;border:2px outset #767676;background-color:#efefef} \
:focus-visible{outline:auto 1px -webkit-focus-ring-color}";
thread_local! { static UA: Sheet = { let mut s = Sheet::default(); s.insert(UA_SHEET); s }; }

impl Default for Page { fn default() -> Self { Page::new(1024.0, 768.0) } }

impl Page {
    /// a document with <html><head></head><body></body></html>, laid out in a viewport w x h
    pub fn new(w: f64, h: f64) -> Page {
        let mut p = Page { nodes: vec![], media: Media { width: w, height: h, ..Media::default() }, states: vec![], extra_sheets: vec![], computed: vec![], boxes: vec![], generated: vec![], text_boxes: vec![], scales: vec![], quads: vec![], sheet_cache: None, shadow_sheets: vec![], tree_gen: 0, shadow_adopted: vec![], dirty: true, restyle_all: true, restyle_roots: vec![], relayout: true, any_shadow: false, sheet_reach: (true, true), has_keys: vec![None], has_names: Default::default(), sib_names: Default::default(), counts: Counts::default(), touched: vec![], kept_tree: None, styled: vec![], layout_dirty: vec![], rebuild_all: true, build_marks: (vec![], vec![], true), loose: vec![], loose_held: 0, free: vec![], fields: Default::default(), mutations: vec![], record_mutations: false, clock: 0.0, transitions: vec![], transitions_ended: vec![], transitions_started: vec![], space_marks: vec![], ticked_at: f64::NAN };
        p.nodes.push(Node { kind: Kind::Document, tag: "#document".into(), svg: false, attrs: vec![], style: vec![], parent: None, children: vec![], text: String::new(), scroll: (0.0, 0.0), host: None, shadow: None });
        let html = p.create_element("html", false);
        let head = p.create_element("head", false);
        let body = p.create_element("body", false);
        p.append(DOCUMENT, html); p.append(html, head); p.append(html, body);
        p
    }
    pub fn document(&self) -> usize { DOCUMENT }
    pub fn document_element(&self) -> Option<usize> { self.nodes[DOCUMENT].children.iter().copied().find(|c| self.nodes[*c].kind == Kind::Element) }
    pub fn find_tag(&self, tag: &str) -> Option<usize> { let root = self.document_element()?; self.nodes[root].children.iter().copied().find(|c| self.nodes[*c].tag == tag) }
    pub fn head(&self) -> Option<usize> { self.find_tag("head") }
    pub fn body(&self) -> Option<usize> { self.find_tag("body") }
    /// the primary pointer became a finger (or a mouse again): (pointer: coarse) and (hover: none) answer from now on
    pub fn set_coarse(&mut self, on: bool) { if self.media.coarse != on { self.media.coarse = on; self.dirty = true; self.restyle_all = true; self.relayout = true; } }
    pub fn set_viewport(&mut self, w: f64, h: f64) { if self.media.width != w || self.media.height != h { self.media.width = w; self.media.height = h; self.dirty = true; self.restyle_all = true; } }
    pub fn changed(&mut self) { self.dirty = true; self.restyle_all = true; self.relayout = true; self.rebuild_all = true; }
    /// a scroll offset moved: boxes move, nothing is restyled or measured again
    pub fn scrolled(&mut self) { self.dirty = true; self.relayout = true; }
    /// element n's part of the layout tree is built again next layout
    fn layout_at(&mut self, n: usize) { self.layout_dirty.push(n); }
    /// the fonts text is measured with changed: every text is measured again
    pub fn fonts_changed(&mut self) { self.changed(); self.kept_tree = None; }
    /// an element whose own style inputs changed (attributes, inline style, children): its subtree restyles next layout
    /// restyle n and what its change reaches (a change a shell or script made outside the attribute and tree setters)
    pub fn mark_restyle(&mut self, n: usize) { self.restyle_at(n) }
    fn restyle_at(&mut self, n: usize) { self.dirty = true; if !self.restyle_all { self.restyle_roots.push((n, false, None)); } }
    /// an attribute change: the boxes are laid out again unless the attribute only feeds selectors and paint. What
    /// changed, for :has(): the attribute's name, and the classes or ids that came or went
    fn attr_changed(&mut self, n: usize, name: &str, old: Option<&str>) {
        self.dirty = true;
        if !self.restyle_all {
            let now = self.nodes[n].attrs.iter().find(|(k, _)| k == name).map(|x| x.1.as_str());
            let mut what = vec![format!("[{name}")];
            match name {
                "class" => { let (a, b): (Vec<&str>, Vec<&str>) = (old.unwrap_or("").split_ascii_whitespace().collect(), now.unwrap_or("").split_ascii_whitespace().collect());
                    what.extend(a.iter().filter(|x| !b.contains(x)).chain(b.iter().filter(|x| !a.contains(x))).map(|x| format!(".{x}"))); }
                "id" => what.extend(old.into_iter().chain(now).map(|x| format!("#{x}"))),
                _ => {}
            }
            self.restyle_roots.push((n, false, Some(what)));
        }
        let style_only = matches!(name, "class" | "style" | "id" | "title" | "role" | "tabindex" | "draggable" | "lang" | "dir" | "hidden" | "popover" | "slot" | "name" | "for" | "aria-hidden" | "inert")
            || name.starts_with("data-") || name.starts_with("aria-");
        if !style_only { self.relayout = true; self.layout_at(n); }
    }
    /// an element whose children changed: it restyles only if the sheets have sibling or child-position selectors
    fn restyle_kids(&mut self, n: usize) { self.dirty = true; if !self.restyle_all { self.restyle_roots.push((n, true, None)); } }
    /// the sheets changed: read them again at the next layout
    pub fn restyle(&mut self) { self.dirty = true; self.restyle_all = true; self.sheet_cache = None; }
    pub fn is_dirty(&self) -> bool { self.dirty }

    // ---- building ----
    fn push(&mut self, n: Node) -> usize {
        self.dirty = true;
        let i = match self.free.pop() { Some(i) => { self.nodes[i] = n; i } None => { self.nodes.push(n); self.nodes.len() - 1 } };
        self.loose.push(i);
        i
    }
    /// the roots of trees outside the document that may be garbage, once enough have come loose since the last sweep
    /// (None: not yet). A root has no parent and is no shadow root (its host's tree holds it) and no document.
    pub fn loose_roots(&mut self) -> Option<Vec<usize>> {
        if self.loose.len() < 2 * self.loose_held + 64 { return None; }
        let mut l = std::mem::take(&mut self.loose); l.sort_unstable(); l.dedup();
        Some(l.into_iter().filter(|&n| n != DOCUMENT && n < self.nodes.len() && self.nodes[n].parent.is_none() && self.nodes[n].host.is_none() && self.nodes[n].kind != Kind::Document && !self.free.contains(&n)).collect())
    }
    /// the loose trees a sweep found still held: looked at again only after as many more come loose
    pub fn keep_loose(&mut self, held: Vec<usize>) { self.loose_held = held.len(); self.loose.extend(held); }
    /// a tree's nodes: children and shadow roots, all the way down
    pub fn tree_of(&self, root: usize) -> Vec<usize> {
        let mut out = vec![]; let mut st = vec![root];
        while let Some(x) = st.pop() { out.push(x); st.extend(self.nodes[x].children.iter().copied()); if let Some(r) = self.nodes[x].shadow { st.push(r); } }
        out
    }
    /// whether slot n was freed (and not yet reused)
    pub fn is_free(&self, n: usize) -> bool { self.free.contains(&n) }
    /// whether the page itself points at any of these nodes (a state such as focus or hover)
    pub fn points_at(&self, set: &std::collections::HashSet<usize>) -> bool { self.states.iter().any(|(n, _)| set.contains(n)) }
    /// free a tree nothing reaches any more (no script value, no registry): its slots are reused by the next nodes made,
    /// and nothing the page keeps per node remembers them
    pub fn free_nodes(&mut self, tree: &[usize]) {
        let set: std::collections::HashSet<usize> = tree.iter().copied().collect();
        if let Some(k) = self.kept_tree.as_mut() { for &n in tree { k.free_rec(n); } }
        for &n in tree {
            self.nodes[n] = Node { kind: Kind::Comment, tag: String::new(), svg: false, attrs: vec![], style: vec![], parent: None, children: vec![], text: String::new(), scroll: (0.0, 0.0), host: None, shadow: None };
            if let Some(c) = self.computed.get_mut(n) { *c = None; }
            if let Some(b) = self.boxes.get_mut(n) { *b = None; }
            if let Some(s0) = self.styled.get_mut(n) { *s0 = None; }
            self.free.push(n);
        }
        self.states.retain(|(n, _)| !set.contains(n));
        self.fields.retain(|n, _| !set.contains(n));
        self.generated.retain(|g| !set.contains(&g.0));
        self.text_boxes.retain(|g| !set.contains(&g.0));
        self.shadow_sheets.retain(|g| !set.contains(&g.0));
        self.shadow_adopted.retain(|g| !set.contains(&g.0));
        self.restyle_roots.retain(|g| !set.contains(&g.0));
        self.touched.retain(|n| !set.contains(n));
        self.layout_dirty.retain(|n| !set.contains(n));
    }
    pub fn create_element(&mut self, tag: &str, svg: bool) -> usize {
        let tag = if svg { tag.to_string() } else { tag.to_ascii_lowercase() };
        self.push(Node { kind: Kind::Element, tag, svg, attrs: vec![], style: vec![], parent: None, children: vec![], text: String::new(), scroll: (0.0, 0.0), host: None, shadow: None })
    }
    pub fn create_text(&mut self, t: &str) -> usize { self.push(Node { kind: Kind::Text, tag: "#text".into(), svg: false, attrs: vec![], style: vec![], parent: None, children: vec![], text: t.into(), scroll: (0.0, 0.0), host: None, shadow: None }) }
    pub fn create_comment(&mut self, t: &str) -> usize { self.push(Node { kind: Kind::Comment, tag: "#comment".into(), svg: false, attrs: vec![], style: vec![], parent: None, children: vec![], text: t.into(), scroll: (0.0, 0.0), host: None, shadow: None }) }
    pub fn create_fragment(&mut self) -> usize { self.push(Node { kind: Kind::Fragment, tag: "#document-fragment".into(), svg: false, attrs: vec![], style: vec![], parent: None, children: vec![], text: String::new(), scroll: (0.0, 0.0), host: None, shadow: None }) }

    /// a shadow root for an element (Element.attachShadow); `mode` open or closed; Err when it has one
    pub fn attach_shadow(&mut self, host: usize, mode: &str) -> Result<usize, &'static str> {
        if self.nodes[host].shadow.is_some() { return Err("NotSupportedError"); }
        let r = self.push(Node { kind: Kind::Fragment, tag: format!("#shadow-root:{mode}"), svg: false, attrs: vec![], style: vec![], parent: None, children: vec![], text: String::new(), scroll: (0.0, 0.0), host: Some(host), shadow: None });
        self.nodes[host].shadow = Some(r); self.sheet_cache = None; self.any_shadow = true; self.restyle_all = true; self.rebuild_all = true;
        Ok(r)
    }
    pub fn is_shadow_root(&self, n: usize) -> bool { self.nodes[n].host.is_some() }
    /// the root of n's tree: the document, a shadow root, or the top of a detached subtree
    pub fn tree_root(&self, n: usize) -> usize { let mut r = n; while let Some(x) = self.nodes[r].parent { r = x; } r }
    /// n's parent, crossing from a shadow root to its host
    pub fn composed_parent(&self, n: usize) -> Option<usize> { self.nodes[n].parent.or(self.nodes[n].host) }
    /// is `a` a shadow-including inclusive ancestor of `b`
    pub fn composed_contains(&self, a: usize, b: usize) -> bool { let mut x = Some(b); while let Some(n) = x { if n == a { return true; } x = self.composed_parent(n); } false }
    /// `a` as seen from `b`'s tree: hosts stand for the shadow trees `b` is not inside (the DOM's retargeting)
    pub fn retarget(&self, mut a: usize, b: usize) -> usize {
        loop { let r = self.tree_root(a); match self.nodes[r].host { Some(h) if !self.composed_contains(r, b) => a = h, _ => return a } }
    }
    /// the slot a light child of a host is assigned to (its slot attribute names it; else the unnamed slot)
    pub fn assigned_slot(&self, n: usize) -> Option<usize> {
        let host = self.nodes[n].parent?;
        let root = self.nodes[host].shadow?;
        if !matches!(self.nodes[n].kind, Kind::Element | Kind::Text) { return None; }
        let name = if self.nodes[n].kind == Kind::Element { self.nodes[n].attrs.iter().find(|(k, _)| k == "slot").map(|(_, v)| v.as_str()).unwrap_or("") } else { "" };
        let mut stack: Vec<usize> = self.nodes[root].children.iter().rev().copied().collect();
        while let Some(k) = stack.pop() {
            if self.nodes[k].kind == Kind::Element && self.nodes[k].tag == "slot" && self.nodes[k].attrs.iter().find(|(a, _)| a == "name").map(|(_, v)| v.as_str()).unwrap_or("") == name { return Some(k); }
            stack.extend(self.nodes[k].children.iter().rev().copied());
        }
        None
    }
    /// the nodes a slot shows: those assigned to it, in tree order (HTMLSlotElement.assignedNodes)
    pub fn assigned_nodes(&self, slot: usize) -> Vec<usize> {
        let root = self.tree_root(slot);
        let Some(host) = self.nodes[root].host else { return vec![] };
        self.nodes[host].children.iter().copied().filter(|c| self.assigned_slot(*c) == Some(slot)).collect()
    }
    /// the children a box is drawn with (the flat tree): a host shows its shadow root's children, and a slot in it
    /// shows the host's children assigned to it (or its own when none are)
    pub fn flat_children(&self, n: usize) -> Vec<usize> {
        let kids = match self.nodes[n].shadow { Some(r) => self.nodes[r].children.clone(), None => self.nodes[n].children.clone() };
        if !self.any_shadow { return kids; }
        let mut out = vec![];
        for k in kids { self.flat_push(k, &mut out); }
        out
    }
    fn flat_push(&self, k: usize, out: &mut Vec<usize>) {
        // a slot inside a shadow tree is display: contents: what it shows takes its place
        if self.nodes[k].kind == Kind::Element && self.nodes[k].tag == "slot" && self.nodes[self.tree_root(k)].host.is_some() {
            let a = self.assigned_nodes(k);
            let shown = if a.is_empty() { self.nodes[k].children.clone() } else { a };
            for x in shown { self.flat_push(x, out); }
        } else { out.push(k); }
    }
    /// is `a` an inclusive ancestor of `b` (Node.contains)
    /// does the subtree hold a style element or a shadow root: the only nodes whose moving changes the sheets (a node
    /// moved into or out of a style element changes its text, which the callers check apart)
    fn holds_style(&self, n: usize) -> bool { let mut st = vec![n]; while let Some(x) = st.pop() { let nd = &self.nodes[x]; if (nd.kind == Kind::Element && nd.tag == "style") || nd.host.is_some() || nd.shadow.is_some() { return true; } st.extend(nd.children.iter().copied()); } false }
    pub fn contains(&self, a: usize, b: usize) -> bool { let mut x = Some(b); while let Some(n) = x { if n == a { return true; } x = self.nodes[n].parent; } false }
    pub fn detach(&mut self, n: usize) {
        if self.record_mutations { if let Some(p) = self.nodes[n].parent { let k = &self.nodes[p].children; let i = k.iter().position(|c| *c == n).unwrap_or(0);
            let (prev, next) = (if i > 0 { Some(k[i - 1]) } else { None }, k.get(i + 1).copied());
            self.mutations.push(Mutation { kind: "childList", target: p, added: vec![], removed: vec![n], prev, next, attr: None, old: None }); } }
        if let Some(p) = self.nodes[n].parent.take() {
            self.loose.push(n);
            self.nodes[p].children.retain(|c| *c != n); self.dirty = true; if self.holds_style(n) || self.is_in_style(p) { self.sheet_cache = None; } self.tree_gen += 1;
            // out of the document: no computed style, no boxes (the next layout won't visit it)
            let mut st = vec![n]; while let Some(x) = st.pop() { if let Some(c) = self.computed.get_mut(x) { *c = None; } if let Some(b) = self.boxes.get_mut(x) { *b = None; } st.extend(self.nodes[x].children.iter().copied()); if let Some(r) = self.nodes[x].shadow { st.push(r); } }
            let comp = &self.computed; self.generated.retain(|g| comp.get(g.0).is_some_and(|c| c.is_some()));
            self.restyle_kids(p); self.relayout = true; self.layout_at(p);
        }
    }
    /// insert `n` into `parent` before `before` (None = at the end); a fragment moves its children; Err on a cycle
    pub fn insert(&mut self, parent: usize, n: usize, before: Option<usize>) -> Result<(), &'static str> {
        if self.contains(n, parent) { return Err("HierarchyRequestError"); }
        if let Some(b) = before { if self.nodes[b].parent != Some(parent) { return Err("NotFoundError"); } }
        let moving: Vec<usize> = if self.nodes[n].kind == Kind::Fragment {
            let kids = std::mem::take(&mut self.nodes[n].children);
            for k in &kids { self.nodes[*k].parent = None; }
            if self.record_mutations && !kids.is_empty() { self.mutations.push(Mutation { kind: "childList", target: n, added: vec![], removed: kids.clone(), prev: None, next: None, attr: None, old: None }); }
            kids
        } else { self.detach(n); vec![n] };
        let mut at = match before { Some(b) => self.nodes[parent].children.iter().position(|c| *c == b).unwrap_or(self.nodes[parent].children.len()), None => self.nodes[parent].children.len() };
        let styles = self.is_in_style(parent) || moving.iter().any(|m| self.holds_style(*m));
        if self.record_mutations && !moving.is_empty() {
            let prev = if at > 0 { self.nodes[parent].children.get(at - 1).copied() } else { None };
            let next = self.nodes[parent].children.get(at).copied();
            self.mutations.push(Mutation { kind: "childList", target: parent, added: moving.clone(), removed: vec![], prev, next, attr: None, old: None });
        }
        for m in moving { self.nodes[m].parent = Some(parent); self.nodes[parent].children.insert(at, m); at += 1; self.restyle_at(m); }
        self.restyle_kids(parent); self.relayout = true; self.layout_at(parent);
        self.dirty = true; if styles { self.sheet_cache = None; } self.tree_gen += 1;
        Ok(())
    }
    pub fn append(&mut self, parent: usize, n: usize) { let _ = self.insert(parent, n, None); }
    /// a copy of `n` (and its subtree when deep), unattached
    pub fn clone_node(&mut self, n: usize, deep: bool) -> usize {
        let mut c = self.nodes[n].clone(); c.parent = None; c.children = vec![]; c.scroll = (0.0, 0.0); c.host = None; c.shadow = None;
        let id = self.push(c);
        if deep { for ch in self.nodes[n].children.clone() { let k = self.clone_node(ch, true); self.append(id, k); } }
        id
    }

    // ---- attributes, classes, inline style ----
    pub fn attr(&self, n: usize, name: &str) -> Option<&str> {
        if name == "style" && !self.nodes[n].style.is_empty() { return None; } // read through style_text
        self.nodes[n].attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
    pub fn set_attr(&mut self, n: usize, name: &str, v: &str) {
        self.tree_gen += 1;
        let name = if self.nodes[n].svg { name.to_string() } else { name.to_ascii_lowercase() };
        if name == "style" { self.nodes[n].style = style::declarations(v); }
        if name == "style" || name == "class" { self.touched.push(n); }
        let a = &mut self.nodes[n].attrs;
        let old = match a.iter_mut().find(|(k, _)| *k == name) { Some(x) => Some(std::mem::replace(&mut x.1, v.to_string())), None => { a.push((name.clone(), v.to_string())); None } };
        if self.record_mutations { self.mutations.push(Mutation { kind: "attributes", target: n, added: vec![], removed: vec![], prev: None, next: None, attr: Some(name.clone()), old: old.clone() }); }
        self.attr_changed(n, &name, old.as_deref());
        if self.nodes[n].tag == "style" { self.sheet_cache = None; }
    }
    pub fn remove_attr(&mut self, n: usize, name: &str) {
        self.tree_gen += 1;
        let name = if self.nodes[n].svg { name.to_string() } else { name.to_ascii_lowercase() };
        if name == "style" { self.nodes[n].style.clear(); }
        let old = self.nodes[n].attrs.iter().find(|(k, _)| *k == name).map(|x| x.1.clone());
        if self.record_mutations && old.is_some() { self.mutations.push(Mutation { kind: "attributes", target: n, added: vec![], removed: vec![], prev: None, next: None, attr: Some(name.clone()), old: old.clone() }); }
        self.nodes[n].attrs.retain(|(k, _)| *k != name); self.attr_changed(n, &name, old.as_deref());
    }
    pub fn classes(&self, n: usize) -> Vec<String> { self.attr(n, "class").map(|c| c.split_ascii_whitespace().map(String::from).collect()).unwrap_or_default() }
    pub fn set_classes(&mut self, n: usize, list: &[String]) { self.set_attr(n, "class", &list.join(" ")); }
    /// classList.add/remove/toggle(force) -> whether it is present after
    pub fn class_op(&mut self, n: usize, op: &str, name: &str, force: Option<bool>) -> bool {
        let mut list = self.classes(n);
        let has = list.iter().any(|c| c == name);
        let want = match op { "add" => true, "remove" => false, _ => force.unwrap_or(!has) };
        if want && !has { list.push(name.to_string()); }
        if !want { list.retain(|c| c != name); }
        if want != has || op != "contains" { self.set_classes(n, &list); }
        want
    }
    pub fn style_get(&self, n: usize, prop: &str) -> String { self.nodes[n].style.iter().rev().find(|(p, _, _)| p == prop).map(|(_, v, _)| v.clone()).unwrap_or_default() }
    pub fn style_priority(&self, n: usize, prop: &str) -> &'static str { if self.nodes[n].style.iter().rev().find(|(p, _, _)| p == prop).map_or(false, |d| d.2) { "important" } else { "" } }
    /// style.setProperty / style.x = v (an empty value removes it)
    pub fn style_set(&mut self, n: usize, prop: &str, v: &str, important: bool) {
        let prop = if prop.starts_with("--") { prop.to_string() } else { prop.to_ascii_lowercase() };
        let s = &mut self.nodes[n].style;
        if v.trim().is_empty() { s.retain(|(p, _, _)| *p != prop); }
        else { match s.iter_mut().find(|(p, _, _)| *p == prop) { Some(x) => { x.1 = v.trim().to_string(); x.2 = important; } None => s.push((prop, v.trim().to_string(), important)) } }
        self.sync_style_attr(n);
    }
    /// style.removeProperty -> the old value
    pub fn style_remove(&mut self, n: usize, prop: &str) -> String { let old = self.style_get(n, prop); self.nodes[n].style.retain(|(p, _, _)| p != prop); self.sync_style_attr(n); old }
    pub fn style_text(&self, n: usize) -> String { page_css::declaration_text(&self.nodes[n].style).replace(':', ": ").replace(';', "; ").trim_end().to_string() }
    pub fn set_style_text(&mut self, n: usize, t: &str) { self.nodes[n].style = style::declarations(t); self.sync_style_attr(n); }
    fn sync_style_attr(&mut self, n: usize) {
        self.touched.push(n);
        let t = self.style_text(n);
        let a = &mut self.nodes[n].attrs;
        if t.is_empty() { a.retain(|(k, _)| k != "style"); } else { match a.iter_mut().find(|(k, _)| k == "style") { Some(x) => x.1 = t, None => a.push(("style".into(), t)) } }
        self.dirty = true; if !self.restyle_all { self.restyle_roots.push((n, false, Some(vec!["[style".into()]))); }
    }

    // ---- text ----
    pub fn text_content(&self, n: usize) -> String {
        match self.nodes[n].kind { Kind::Text | Kind::Comment => self.nodes[n].text.clone(), _ => self.nodes[n].children.iter().filter(|c| self.nodes[**c].kind != Kind::Comment).map(|c| self.text_content(*c)).collect() }
    }
    /// the HTML fragment serialisation of a node (innerHTML: its children; outerHTML: itself too), as the HTML standard
    /// writes it: void elements have no end tag, text escapes & < > and no-break spaces, attribute values & and "
    pub fn html(&self, n: usize, outer: bool) -> String {
        const VOID: [&str; 14] = ["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr", "param"];
        let esc = |t: &str, attr: bool| t.chars().map(|c| match c { '&' => "&amp;".into(), '\u{a0}' => "&nbsp;".into(), '"' if attr => "&quot;".into(), '<' if !attr => "&lt;".into(), '>' if !attr => "&gt;".into(), c => c.to_string() }).collect::<String>();
        let nd = &self.nodes[n];
        match nd.kind {
            Kind::Text => esc(&nd.text, false),
            Kind::Comment => format!("<!--{}-->", nd.text),
            _ => {
                let raw = matches!(nd.tag.as_str(), "style" | "script" | "xmp" | "iframe" | "noembed" | "noframes" | "plaintext");
                let inner: String = nd.children.iter().map(|c| if raw && self.nodes[*c].kind == Kind::Text { self.nodes[*c].text.clone() } else { self.html(*c, true) }).collect();
                if !outer || nd.kind != Kind::Element { return inner; }
                let attrs: String = nd.attrs.iter().map(|(k, v)| format!(" {k}=\"{}\"", esc(v, true))).collect();
                if VOID.contains(&nd.tag.as_str()) { format!("<{}{attrs}>", nd.tag) } else { format!("<{}{attrs}>{inner}</{}>", nd.tag, nd.tag) }
            }
        }
    }
    /// parse an HTML fragment (innerHTML, outerHTML, insertAdjacentHTML) into new unattached nodes, in order, as the
    /// HTML parser builds a fragment: tags and attributes (names lower-cased outside SVG), character references, comments,
    /// void elements, raw text in script/style/textarea/title, an end tag closes up to its open element (a stray one is
    /// dropped), and an <svg> subtree is SVG
    pub fn parse_fragment(&mut self, html: &str, in_svg: bool) -> Vec<usize> {
        const VOID: [&str; 14] = ["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr", "param"];
        const RAW: [&str; 5] = ["script", "style", "textarea", "title", "xmp"];
        let b: Vec<char> = html.chars().collect();
        let mut out: Vec<usize> = vec![];
        // the open elements: (node, svg)
        let mut open: Vec<(usize, bool)> = vec![];
        let mut text = String::new();
        let mut i = 0;
        let flush = |pg: &mut Page, text: &mut String, open: &Vec<(usize, bool)>, out: &mut Vec<usize>| {
            if text.is_empty() { return; }
            let t = pg.create_text(&decode_entities(text));
            match open.last() { Some((par, _)) => pg.append(*par, t), None => out.push(t) }
            text.clear();
        };
        while i < b.len() {
            if b[i] == '<' {
                // a comment
                if b[i..].starts_with(&['<', '!', '-', '-']) {
                    flush(self, &mut text, &open, &mut out);
                    let body: String = b[i + 4..].iter().collect();
                    let end = body.find("-->").unwrap_or(body.len());
                    let c = self.create_comment(&body[..end]);
                    match open.last() { Some((par, _)) => self.append(*par, c), None => out.push(c) }
                    i += 4 + body[..end].chars().count() + 3;
                    continue;
                }
                // <!doctype ...> and <?...>: dropped
                if i + 1 < b.len() && (b[i + 1] == '!' || b[i + 1] == '?') { flush(self, &mut text, &open, &mut out); while i < b.len() && b[i] != '>' { i += 1; } i += 1; continue; }
                let closing = i + 1 < b.len() && b[i + 1] == '/';
                let start = if closing { i + 2 } else { i + 1 };
                if start >= b.len() || !b[start].is_ascii_alphabetic() { text.push('<'); i += 1; continue; }
                flush(self, &mut text, &open, &mut out);
                let mut j = start;
                while j < b.len() && !b[j].is_whitespace() && b[j] != '>' && b[j] != '/' { j += 1; }
                let raw_name: String = b[start..j].iter().collect();
                let svg_here = open.last().map(|o| o.1).unwrap_or(in_svg) || raw_name.eq_ignore_ascii_case("svg");
                let name = if svg_here { raw_name.clone() } else { raw_name.to_ascii_lowercase() };
                // attributes
                let mut attrs: Vec<(String, String)> = vec![];
                let mut self_closing = false;
                loop {
                    while j < b.len() && b[j].is_whitespace() { j += 1; }
                    if j >= b.len() { break; }
                    if b[j] == '>' { j += 1; break; }
                    if b[j] == '/' { self_closing = true; j += 1; continue; }
                    let ks = j;
                    while j < b.len() && !b[j].is_whitespace() && b[j] != '=' && b[j] != '>' && !(b[j] == '/' && j + 1 < b.len() && b[j + 1] == '>') { j += 1; }
                    let k: String = b[ks..j].iter().collect();
                    while j < b.len() && b[j].is_whitespace() { j += 1; }
                    let mut v = String::new();
                    if j < b.len() && b[j] == '=' {
                        j += 1; while j < b.len() && b[j].is_whitespace() { j += 1; }
                        if j < b.len() && (b[j] == '"' || b[j] == '\'') { let q = b[j]; j += 1; let vs = j; while j < b.len() && b[j] != q { j += 1; } v = b[vs..j].iter().collect(); j += 1; }
                        else { let vs = j; while j < b.len() && !b[j].is_whitespace() && b[j] != '>' { j += 1; } v = b[vs..j].iter().collect(); }
                    }
                    if !k.is_empty() && !closing { let k = if svg_here { k } else { k.to_ascii_lowercase() }; if !attrs.iter().any(|a| a.0 == k) { attrs.push((k, decode_entities(&v))); } }
                }
                i = j;
                if closing {
                    if let Some(at) = open.iter().rposition(|(o, _)| self.nodes[*o].tag.eq_ignore_ascii_case(&name)) { open.truncate(at); }
                    continue;
                }
                let el = self.create_element(&name, svg_here);
                for (k, v) in &attrs { self.set_attr(el, k, v); }
                match open.last() { Some((par, _)) => self.append(*par, el), None => out.push(el) }
                if (!svg_here && VOID.contains(&name.as_str())) || (svg_here && self_closing) { continue; }
                if !svg_here && RAW.contains(&name.as_str()) {
                    // raw text up to its end tag
                    let rest: String = b[i..].iter().collect();
                    let lower = rest.to_ascii_lowercase();
                    let end = lower.find(&format!("</{name}")).unwrap_or(rest.len());
                    let body = &rest[..end];
                    if !body.is_empty() { let t = self.create_text(&if name == "textarea" || name == "title" { decode_entities(body) } else { body.to_string() }); self.append(el, t); }
                    i += body.chars().count();
                    while i < b.len() && b[i] != '>' { i += 1; }
                    i += 1;
                    continue;
                }
                open.push((el, svg_here));
            } else { text.push(b[i]); i += 1; }
        }
        flush(self, &mut text, &open, &mut out);
        // (the new nodes are outside the document: inserting them is what changes styles and sheets)
        self.dirty = true;
        out
    }
    /// innerHTML = html: the node's children become the parsed fragment
    pub fn set_inner_html(&mut self, n: usize, html: &str) {
        for c in self.nodes[n].children.clone() { self.detach(c); }
        let svg = self.nodes[n].svg && self.nodes[n].tag != "foreignObject";
        // a template's content is its children here
        for c in self.parse_fragment(html, svg) { self.append(n, c); }
        if self.is_in_style(n) { self.sheet_cache = None; }
    }
    pub fn set_text_content(&mut self, n: usize, t: &str) {
        match self.nodes[n].kind {
            Kind::Text | Kind::Comment => {
                // only emptiness reaches selectors (:empty, :has()): a text that stays empty or non-empty restyles nothing
                let was_empty = self.nodes[n].text.is_empty();
                if self.record_mutations { self.mutations.push(Mutation { kind: "characterData", target: n, added: vec![], removed: vec![], prev: None, next: None, attr: None, old: Some(self.nodes[n].text.clone()) }); }
                self.nodes[n].text = t.to_string();
                if let Some(p) = self.nodes[n].parent { if was_empty != t.is_empty() { self.restyle_kids(p); } self.layout_at(p); }
                self.relayout = true;
            }
            _ => { for c in self.nodes[n].children.clone() { self.detach(c); } if !t.is_empty() { let x = self.create_text(t); self.append(n, x); } }
        }
        self.dirty = true;
        if self.is_in_style(n) { self.sheet_cache = None; }
    }
    fn is_in_style(&self, n: usize) -> bool { let mut x = Some(n); while let Some(k) = x { if self.nodes[k].tag == "style" { return true; } x = self.nodes[k].parent; } false }

    // ---- states ----
    pub fn set_state(&mut self, n: usize, state: &str, on: bool) {
        let has = self.states.iter().any(|(k, s)| *k == n && s == state);
        if on == has { return; }
        // the elements whose state reads flip (concept tree.invalidate): :hover and :active hold on every ancestor of
        // the element holding them, :focus-within on every ancestor of the focused one; those flipped restyle, each
        // with the state's name (for :has() and sibling selectors naming it), not the whole page
        let (up, as_name) = match state { "hover" | "active" => (true, state), "focus" => (true, "focus-within"), _ => (false, state) };
        let chain: Vec<usize> = if up { let mut v = vec![]; let mut x = Some(n); while let Some(k) = x { v.push(k); x = self.composed_parent(k); } v } else { vec![n] };
        let before: Vec<bool> = chain.iter().map(|&k| Tree::state(self, k, as_name)).collect();
        if on { self.states.push((n, state.into())); } else { self.states.retain(|(k, s)| !(*k == n && s == state)); }
        self.dirty = true;
        if self.restyle_all { return; }
        if as_name != state { self.restyle_roots.push((n, false, Some(vec![format!(":{state}")]))); }
        for (i, &k) in chain.iter().enumerate() {
            if Tree::state(self, k, as_name) != before[i] && self.nodes[k].kind == Kind::Element { self.restyle_roots.push((k, false, Some(vec![format!(":{as_name}")]))); }
        }
    }
    /// the one node holding a state (focus, hover target ...)
    pub fn holder(&self, state: &str) -> Option<usize> { self.states.iter().find(|(_, s)| s == state).map(|(k, _)| *k) }
    pub fn is_connected(&self, n: usize) -> bool { let mut x = Some(n); while let Some(k) = x { if k == DOCUMENT { return true; } x = self.composed_parent(k); } false }

    // ---- queries ----
    /// elements under `root` (not root itself) matching a selector list, in tree order
    pub fn query(&self, root: usize, selectors: &str, first: bool) -> Result<Vec<usize>, &'static str> {
        let list = page_css::selector_list(selectors).ok_or("SyntaxError")?;
        let mut out = vec![];
        let mut stack: Vec<usize> = self.nodes[root].children.iter().rev().copied().collect();
        while let Some(n) = stack.pop() {
            if self.nodes[n].kind == Kind::Element {
                if list.iter().any(|c| c.element.is_none() && page_css::matches(&Scoped(self, root), c, n)) { out.push(n); if first { break; } }
            }
            stack.extend(self.nodes[n].children.iter().rev().copied());
        }
        Ok(out)
    }
    pub fn closest(&self, n: usize, selectors: &str) -> Result<Option<usize>, &'static str> {
        let list = page_css::selector_list(selectors).ok_or("SyntaxError")?;
        let mut x = Some(n);
        while let Some(k) = x { if self.nodes[k].kind == Kind::Element && list.iter().any(|c| page_css::matches(&Scoped(self, n), c, k)) { return Ok(Some(k)); } x = self.nodes[k].parent; }
        Ok(None)
    }
    pub fn matches_selector(&self, n: usize, selectors: &str) -> Result<bool, &'static str> {
        let list = page_css::selector_list(selectors).ok_or("SyntaxError")?;
        Ok(list.iter().any(|c| page_css::matches(&Scoped(self, n), c, n)))
    }

    // ---- style ----
    /// the @font-face rules of every sheet the page has, in order
    pub fn font_faces(&mut self) -> Vec<crate::adapters::page_css::FontFace> {
        if self.sheet_cache.is_none() { let _ = self.sheets(); }
        self.sheet_cache.as_ref().map(|ss| ss.iter().flat_map(|s| s.font_faces.iter().cloned()).collect()).unwrap_or_default()
    }
    fn sheets(&mut self) -> std::rc::Rc<Vec<Sheet>> {
        if let Some(s) = &self.sheet_cache { return s.clone(); }
        let mut out = vec![];
        let mut stack = vec![DOCUMENT];
        while let Some(n) = stack.pop() {
            if self.nodes[n].tag == "style" && self.nodes[n].kind == Kind::Element { out.push(crate::adapters::page_sheets::sheet_for(&self.text_content(n))); }
            stack.extend(self.nodes[n].children.iter().rev().copied());
        }
        out.extend(self.extra_sheets.iter().cloned());
        self.shadow_sheets = self.shadow_sheets_now();
        self.sheet_reach = out.iter().chain(self.shadow_sheets.iter().flat_map(|x| x.1.iter())).fold((false, false), |r, s| { let (a, b) = s.reach(); (r.0 || a, r.1 || b) });
        self.sib_names = out.iter().chain(self.shadow_sheets.iter().flat_map(|x| x.1.iter())).flat_map(|s| s.sibling_names()).collect();
        self.has_names = out.iter().chain(self.shadow_sheets.iter().flat_map(|x| x.1.iter())).flat_map(|s| s.has_names()).collect();
        self.has_keys = { let mut k: Vec<Option<String>> = out.iter().chain(self.shadow_sheets.iter().flat_map(|x| x.1.iter())).flat_map(|s| s.has_keys()).collect(); k.sort(); k.dedup(); k };
        self.restyle_all = true;
        let out = std::rc::Rc::new(out);
        self.sheet_cache = Some(out.clone());
        out
    }
    /// each connected shadow root's own sheets (its style elements): they style its tree only
    fn shadow_sheets_now(&self) -> Vec<(usize, Vec<Sheet>)> {
        let mut out = vec![];
        for (r, x) in self.nodes.iter().enumerate() {
            if x.host.is_none() || !self.is_connected(r) { continue; }
            let mut ss = vec![];
            let mut stack = vec![r];
            while let Some(n) = stack.pop() {
                if self.nodes[n].tag == "style" && self.nodes[n].kind == Kind::Element { ss.push(crate::adapters::page_sheets::sheet_for(&self.text_content(n))); }
                stack.extend(self.nodes[n].children.iter().rev().copied());
            }
            ss.extend(self.shadow_adopted.iter().filter(|a| a.0 == r).flat_map(|a| a.1.iter().cloned()));
            out.push((r, ss));
        }
        out
    }
    /// getComputedStyle (laid out first when anything changed)
    pub fn computed(&mut self, n: usize, fonts: &dyn Fonts) -> Option<Computed> { self.layout(fonts); self.computed.get(n).cloned().flatten() }
    pub fn computed_now(&self, n: usize) -> Option<&Computed> { self.computed.get(n).and_then(|c| c.as_ref()) }
    pub fn boxes(&mut self, n: usize, fonts: &dyn Fonts) -> Option<Boxes> { self.layout(fonts); self.boxes.get(n).copied().flatten() }
    pub fn boxes_now(&self, n: usize) -> Option<Boxes> { self.boxes.get(n).copied().flatten() }

    /// an element's computed style from its parent's: the browser's sheet, then the author sheets and its own style
    fn element_style(&self, n: usize, parent: &Computed, refs: &[&Sheet]) -> Computed {
            let mut decls = UA.with(|ua| page_css::cascade(&[ua], self, n, None, &[], &self.media));
            decls.extend(page_css::cascade(refs, self, n, None, &self.nodes[n].style, &self.media));
            let mut c = style::style_of_list(&decls, parent);
            if self.nodes[n].tag == "head" || self.nodes[n].tag == "style" || self.nodes[n].tag == "script" || self.nodes[n].tag == "title" || self.nodes[n].tag == "template" || self.attr(n, "hidden").is_some() && !decls.iter().any(|d| d.0 == "display") { c.display = "none".into(); }
            // inline by default for phrasing tags (a sheet with no rule for them leaves display at its initial value)
            if !decls.iter().any(|d| d.0 == "display") && self.attr(n, "hidden").is_none() { if let Some(d) = default_display(&self.nodes[n].tag, self.nodes[n].svg) { c.display = d.into(); } }
        c
    }
    /// the computed style of an element outside the document (a test environment without layout computes it, as jsdom
    /// does: the document's sheets and its own style, inherited down from its detached root); None: not an element
    pub fn detached_style(&mut self, n: usize) -> Option<Computed> {
        if self.nodes[n].kind != Kind::Element { return None; }
        let sheets = self.sheets();
        let refs: Vec<&Sheet> = sheets.iter().collect();
        let mut chain = vec![n];
        while let Some(p) = self.composed_parent(*chain.last().unwrap()) { if self.nodes[p].kind != Kind::Element { break; } chain.push(p); }
        let mut c = Computed::root(16.0);
        for x in chain.into_iter().rev() { c = self.element_style(x, &c, &refs); }
        Some(c)
    }
    fn cascade_all(&mut self) {
        let prev = std::mem::replace(&mut self.computed, vec![None; self.nodes.len()]);
        self.generated.clear();
        let starts: Vec<(usize, Computed)> = self.document_element().map(|h| (h, Computed::root(16.0))).into_iter().collect();
        self.cascade_from(starts, &Default::default());
        // a whole restyle starts transitions as a part one does: each element against its style before
        let changed: Vec<(usize, Option<Computed>)> = prev.into_iter().enumerate().filter(|(_, c)| c.is_some()).collect();
        self.start_transitions(&changed);
    }
    /// after a whole restyle: the elements whose layout style is not what their part of the layout tree was built with
    /// are built again (with their parents), and those whose ::before/::after changed
    fn whole_restyled(&mut self, old_gen: Vec<(usize, String, String, Computed)>) {
        for n in 0..self.nodes.len() {
            if self.nodes[n].kind != Kind::Element { continue; }
            let same = match (self.styled.get(n).and_then(|x| x.as_ref()), &self.computed[n]) { (Some(a), Some(b)) => same_layout(&a.0, b), (None, None) => true, (None, Some(b)) => b.display == "none", (Some(_), None) => false };
            if !same { self.layout_dirty.push(n); if let Some(p) = self.nodes[n].parent { self.layout_dirty.push(p); } }
        }
        for g in &self.generated { if !old_gen.iter().any(|o| o.0 == g.0 && o.1 == g.1 && o.2 == g.4 && same_layout(&o.3, &g.3)) { self.layout_dirty.push(g.0); } }
        for o in &old_gen { if !self.generated.iter().any(|g| o.0 == g.0 && o.1 == g.1) { self.layout_dirty.push(o.0); } }
    }
    /// restyle only the subtrees a change can reach (concept tree.invalidate, style stage); false: it can't tell, and
    /// the caller restyles everything
    fn cascade_some(&mut self) -> bool {
        let roots = std::mem::take(&mut self.restyle_roots);
        let (siblings, _) = self.sheet_reach;
        if self.any_shadow || self.has_keys.contains(&None) { return false; }
        // an ancestor whose :has() a change below it can flip: the restyle starts there (its topmost one)
        let has_keys: std::collections::HashSet<String> = self.has_keys.iter().flatten().cloned().collect();
        let anchor = |pg: &Page, n: usize| -> bool {
            if has_keys.is_empty() || pg.nodes[n].kind != Kind::Element { return false; }
            if has_keys.contains(&format!("<{}", pg.nodes[n].tag.to_ascii_lowercase())) { return true; }
            if let Some(id) = pg.attr(n, "id") { if has_keys.contains(&format!("#{id}")) { return true; } }
            pg.attr(n, "class").is_some_and(|c| c.split_ascii_whitespace().any(|w| has_keys.contains(&format!(".{w}"))))
        };
        self.computed.resize(self.nodes.len(), None);
        let mut starts: Vec<usize> = vec![];
        // starts whose change only an element's own declarations see (its inline style): its descendants are styled
        // again only when what they inherit from it changed (concept style.inherited-stop, as browsers stop)
        let mut shallow: std::collections::HashSet<usize> = Default::default();
        let mut deep: std::collections::HashSet<usize> = Default::default();
        for (n, kids_only, what) in roots {
            let own_style = !kids_only && what.as_ref().is_some_and(|w| w.len() == 1 && w[0] == "[style");
            if self.nodes[n].kind != Kind::Element && self.nodes[n].kind != Kind::Text { continue; }
            if !self.is_connected(n) { continue; }
            // what the change restyles itself: the element's subtree; its parent's when sheets have sibling or
            // child-position selectors; nothing more when only its children changed and no selector looks at them
            // siblings matter for a tree change (child positions move), or for a change naming a compound before + or ~
            let siblings = siblings && what.as_ref().is_none_or(|w| w.iter().any(|x| self.sib_names.contains(x)));
            // a child-list change of n moves n's children against each other: n's subtree holds every element a child-position,
            // + or ~ selector can flip, unless n's own match can flip with its children (:empty, :has() before + or ~), which
            // reaches n's later siblings too (concept style.child-change-scope; browsers invalidate the same way)
            let widen = siblings && (!kids_only || self.sib_names.contains(page_css::KIDS_REACH_SIBLINGS) || self.nodes[n].kind == Kind::Text);
            let mut at = if widen { match self.nodes[n].parent { Some(p) if self.nodes[p].kind == Kind::Element => Some(p), Some(_) => return false, None => continue } }
                else if kids_only { if siblings { Some(n) } else { None } } else { Some(n) };
            // an element (n or above) whose :has() the change can flip: the restyle starts at the topmost one
            let can_flip = what.as_ref().is_none_or(|w| w.iter().any(|x| self.has_names.contains(x)));
            if !has_keys.is_empty() && can_flip { let mut x = Some(n); while let Some(a) = x { if anchor(self, a) && !at.is_some_and(|x| self.contains(x, a)) { at = Some(a); } x = self.nodes[a].parent; } }
            let Some(at) = at else { continue };
            if self.nodes[at].kind != Kind::Element { continue; }
            if own_style && at == n { shallow.insert(at); } else { deep.insert(at); }
            starts.push(at);
        }
        starts.sort_unstable(); starts.dedup();
        shallow.retain(|n| !deep.contains(n));
        // a start inside another start's subtree is done by that one (which then goes all the way down)
        let set: std::collections::HashSet<usize> = starts.iter().copied().collect();
        for &n in &starts { let mut x = self.nodes[n].parent; while let Some(p) = x { if set.contains(&p) { shallow.remove(&p); } x = self.nodes[p].parent; } }
        starts.retain(|&n| { let mut x = self.nodes[n].parent; while let Some(p) = x { if set.contains(&p) { return false; } x = self.nodes[p].parent; } true });
        let mut with_parent = vec![];
        for n in starts {
            let parent = match self.nodes[n].parent { Some(p) if self.nodes[p].kind == Kind::Element => match &self.computed[p] { Some(c) => c.clone(), None => return false }, Some(p) if p == DOCUMENT => Computed::root(16.0), _ => return false };
            with_parent.push((n, parent));
        }
        // the restyled elements' old ::before/::after go; the restyle makes them again
        let old_all = self.generated.clone();
        let before = self.cascade_from(with_parent, &shallow);
        self.start_transitions(&before);
        let mut inside = vec![false; self.nodes.len()];
        for (x, _) in &before { inside[*x] = true; }
        let old_gen: Vec<(usize, String, Boxes, Computed, String)> = old_all.into_iter().filter(|g| inside[g.0]).collect();
        let new_gen: Vec<usize> = (0..self.generated.len()).filter(|&i| inside[self.generated[i].0]).collect();
        // the elements whose layout inputs moved (and their parents, whose structure may change with a child's display
        // or position) are built again; so are those whose ::before/::after changed
        for (x, old) in &before {
            let moved = match (old, &self.computed[*x]) { (Some(a), Some(b)) => !same_layout(a, b), (None, None) => false, _ => true };
            if moved { self.layout_dirty.push(*x); if let Some(p) = self.nodes[*x].parent { self.layout_dirty.push(p); } }
        }
        for &i in &new_gen { let g = &self.generated[i]; if !old_gen.iter().any(|o| o.0 == g.0 && o.1 == g.1 && o.4 == g.4 && same_layout(&o.3, &g.3)) { self.layout_dirty.push(g.0); } }
        for o in &old_gen { if !new_gen.iter().any(|&i| o.0 == self.generated[i].0 && o.1 == self.generated[i].1) { self.layout_dirty.push(o.0); } }
        // does the restyle reach the boxes? only if a layout input of a restyled element or its ::before/::after moved
        if !self.relayout {
            let moved = before.iter().any(|(x, old)| match (old, &self.computed[*x]) { (Some(a), Some(b)) => !same_layout(a, b), (None, None) => false, _ => true })
                || new_gen.len() != old_gen.len()
                || new_gen.iter().any(|&i| { let g = &self.generated[i]; !old_gen.iter().any(|o| o.0 == g.0 && o.1 == g.1 && o.4 == g.4 && same_layout(&o.3, &g.3)) });
            if moved { self.relayout = true; }
        }
        // the generated boxes stand until a layout says otherwise
        for &g in &new_gen { if let Some(o) = old_gen.iter().find(|o| o.0 == self.generated[g].0 && o.1 == self.generated[g].1) { self.generated[g].2 = o.2; } }
        true
    }
    /// style the subtrees under `starts`; a start in `shallow` (a change only its own declarations see) passes on to its
    /// children only when what they inherit from it changed. Answers each element styled, with its style before
    fn cascade_from(&mut self, starts: Vec<(usize, Computed)>, shallow: &std::collections::HashSet<usize>) -> Vec<(usize, Option<Computed>)> {
        page_css::begin_pass();
        let sheets = self.sheets();
        let refs: Vec<&Sheet> = sheets.iter().collect();
        let mut gen = vec![];
        // style sharing (as Blink and Servo do; concept style.share): an element with the same tag, attributes and inline
        // style as one already styled in this pass, under an equivalent parent, with no state of its own or inside it,
        // that agrees with it on every selector looking at position, siblings or descendants, takes its style. Equivalent
        // parents: the same node, or two that shared a style themselves (so their ancestors agree too, by induction)
        let reval: Vec<page_css::Complex> = {
            let mut v = vec![];
            UA.with(|ua| for r in ua.rules.iter() { for c in &r.selectors { if page_css::selector_reach(c) != (false, false) { v.push(c.clone()); } } });
            for sh in &refs { for r in sh.rules.iter() { for c in &r.selectors { if page_css::selector_reach(c) != (false, false) { v.push(c.clone()); } } } }
            v
        };
        let share_on = !self.any_shadow && !self.has_keys.contains(&None);
        // what selectors look at: an attribute no selector names, or an id no rule targets, can't make two styles differ
        let (mut sel_attrs, mut sel_ids) = (std::collections::HashSet::new(), std::collections::HashSet::new());
        UA.with(|ua| for r in ua.rules.iter() { for c in &r.selectors { page_css::selector_names(c, &mut sel_attrs, &mut sel_ids); } });
        for sh in &refs { for r in sh.rules.iter() { for c in &r.selectors { page_css::selector_names(c, &mut sel_attrs, &mut sel_ids); } } }
        for a in ["class", "hidden", "disabled", "checked", "dir", "lang"] { sel_attrs.insert(a.to_string()); }
        // the stop holds unless a selector reads the style attribute, or a declaration makes a property that isn't
        // inherited inherit (its value then follows the parent's)
        let explicit_inherit = |decls: &[(String, String, bool)]| decls.iter().any(|(k, v, _)| v.trim().eq_ignore_ascii_case("inherit") && !style::inherits(k));
        let stop_ok = !shallow.is_empty() && !sel_attrs.contains("style")
            && !UA.with(|ua| ua.rules.iter().any(|r| explicit_inherit(&r.decls)))
            && !refs.iter().any(|sh| sh.rules.iter().any(|r| explicit_inherit(&r.decls)));
        let mut styled: Vec<(usize, Option<Computed>)> = vec![];
        // children of a shallow start inherit nothing new: they keep their styles, except a child whose own inline
        // style makes a property that isn't inherited inherit (deeper ones inherit from elements that keep theirs)
        let stops = |n: usize, old: &Option<Computed>, c: &Computed| -> bool { stop_ok && shallow.contains(&n) && old.as_ref().is_some_and(|o| o.child() == c.child()) };
        let kids = |pg: &Page, n: usize, stop: bool| -> Vec<usize> {
            let mut v = pg.flat_children(n);
            if stop { v.retain(|&ch| explicit_inherit(&pg.nodes[ch].style)); }
            v
        };
        let mut next_eq: u32 = 0;
        let mut shared: std::collections::HashMap<(u32, String), Vec<(usize, u32)>> = std::collections::HashMap::new();
        let mut gen_of: std::collections::HashMap<usize, Vec<(String, Computed, String)>> = std::collections::HashMap::new();
        // (copy less: a child reads its parent's style where it is kept, in self.computed, instead of carrying a copy;
        // the walk carries each element's ancestor key set down, so rule matching never climbs to the root)
        enum Parent { Start(usize), Node(usize) }
        type Entry = (usize, Parent, Option<u32>, Option<std::rc::Rc<Vec<u64>>>);
        let start_parents: Vec<Computed> = starts.iter().map(|(_, c)| c.clone()).collect();
        let mut stack: Vec<Entry> = starts.into_iter().enumerate().map(|(i, (n, _))| (n, Parent::Start(i), None, None)).collect();
        let push_kids = |pg: &Page, n: usize, list: Vec<usize>, anc: &std::rc::Rc<Vec<u64>>, eq: u32, stack: &mut Vec<Entry>| {
            let mut below: Option<std::rc::Rc<Vec<u64>>> = None;
            for ch in list.into_iter().rev() {
                // the carried set holds only for a child whose tree parent is n (a slotted child's isn't)
                let set = if pg.nodes[ch].parent == Some(n) { Some(below.get_or_insert_with(|| std::rc::Rc::new(page_css::ancestors_below(anc, pg, n))).clone()) } else { None };
                stack.push((ch, Parent::Node(n), Some(eq), set));
            }
        };
        while let Some((n, parent_at, parent_eq, anc)) = stack.pop() {
            if self.nodes[n].kind != Kind::Element { continue; }
            self.counts.styled_elements += 1;
            let anc = anc.unwrap_or_else(|| std::rc::Rc::new(page_css::ancestor_set(self, n)));
            page_css::set_ancestors(n, anc.clone());
            let parent_eq = parent_eq.unwrap_or_else(|| { next_eq += 1; next_eq });
            let key = if share_on && self.nodes[n].host.is_none() && self.nodes[self.tree_root(n)].host.is_none() && !self.states.iter().any(|(k, _)| *k == n || self.composed_contains(n, *k)) {
                let nd = &self.nodes[n];
                let mut k = String::with_capacity(64);
                k.push_str(&nd.tag); k.push('\u{1}'); if nd.svg { k.push('s'); }
                for (a, v) in &nd.attrs {
                    let named = if a == "id" { sel_ids.contains(v) } else { sel_attrs.contains(a) || sel_attrs.contains(&a.to_ascii_lowercase()) };
                    if named { k.push('\u{1}'); k.push_str(a); k.push('='); k.push_str(v); }
                }
                for (a, v, imp) in &nd.style { k.push('\u{2}'); k.push_str(a); k.push(':'); k.push_str(v); if *imp { k.push('!'); } }
                Some((parent_eq, k))
            } else { None };
            let found = key.as_ref().and_then(|k| shared.get(k)).and_then(|cands| cands.iter().find(|(m, _)| reval.iter().all(|c| page_css::matches(self, c, n) == page_css::matches(self, c, *m))).copied());
            if let Some((m, eq)) = found {
                if let Some(c) = self.computed[m].clone() {
                    for (pe, pc, content) in gen_of.get(&m).cloned().unwrap_or_default() { gen.push((n, pe, pc, content)); }
                    let old = self.computed[n].clone();
                    push_kids(self, n, kids(self, n, stops(n, &old, &c)), &anc, eq, &mut stack);
                    self.computed[n] = Some(c);
                    styled.push((n, old));
                    self.counts.shared_styles += 1;
                    continue;
                }
            }
            let my_eq = { next_eq += 1; next_eq };
            // the browser's own sheet first: any author declaration comes after it and wins
            // a node in a shadow tree gets that tree's sheets, not the document's
            let root = self.tree_root(n);
            let shadow: Vec<&Sheet> = if self.nodes[root].host.is_some() { self.shadow_sheets.iter().find(|x| x.0 == root).map(|x| x.1.iter().collect()).unwrap_or_default() } else { vec![] };
            let refs: &[&Sheet] = if self.nodes[root].host.is_some() { &shadow } else { &refs };
            let c = match parent_at {
                Parent::Start(i) => self.element_style(n, &start_parents[i], refs),
                Parent::Node(p) => match self.computed[p].take() {
                    Some(pc) => { let c = self.element_style(n, &pc, refs); self.computed[p] = Some(pc); c }
                    None => self.element_style(n, &Computed::root(16.0), refs),
                },
            };
            let g0 = gen.len();
            for pe in ["before", "after"] {
                let d = page_css::cascade(refs, self, n, Some(pe), &[], &self.media);
                if d.is_empty() { continue; }
                let mut pc = style::style_of_list(&d, &c);
                // a generated box is inline unless a rule says otherwise (style.rs starts every box at block)
                if !d.iter().any(|x| x.0 == "display") && pc.position != "absolute" && pc.position != "fixed" { pc.display = "inline".into(); }
                let content = other(&pc, "content").unwrap_or_default();
                // only none and normal make no box: content "" or " " still makes one (a library's 1px separator line)
                let c = content.trim();
                if c.is_empty() || c == "none" || c == "normal" { continue; }
                gen.push((n, pe.to_string(), pc, unquote(&content)));
            }
            if let Some(k) = key {
                let mine: Vec<(String, Computed, String)> = gen[g0..].iter().map(|g| (g.1.clone(), g.2.clone(), g.3.clone())).collect();
                if !mine.is_empty() { gen_of.insert(n, mine); }
                shared.entry(k).or_default().push((n, my_eq));
            }
            let old = self.computed[n].clone();
            push_kids(self, n, kids(self, n, stops(n, &old, &c)), &anc, my_eq, &mut stack);
            self.computed[n] = Some(c);
            styled.push((n, old));
        }
        // the styled elements' old ::before/::after give way to the new ones
        if !styled.is_empty() && !self.generated.is_empty() {
            let mut was = vec![false; self.nodes.len()];
            for (x, _) in &styled { was[*x] = true; }
            self.generated.retain(|g| !was[g.0]);
        }
        self.generated.extend(gen.into_iter().map(|(n, p, c, t)| (n, p, Boxes::default(), c, t)));
        // kept in element order (build looks an element's up by binary search); stable, so ::before stays first
        self.generated.sort_by_key(|g| g.0);
        styled
    }

    /// lay the page out if anything changed since the last time
    /// after a restyle: each restyled element whose animatable value changed and whose style transitions that property
    /// starts a transition from the value it showed (a running one's current value) to the new one; a running one whose
    /// end still holds keeps going; the rest stop. The shown value is written into the computed style
    fn start_transitions(&mut self, changed: &[(usize, Option<Computed>)]) {
        for (x, old) in changed {
            let x = *x;
            let running = !self.transitions.is_empty() && self.transitions.iter().any(|t| t.node == x);
            let decl = match self.computed.get(x) { Some(Some(c)) => transitions_of(c), _ => { if running { self.transitions.retain(|t| t.node != x); } continue } };
            if decl.is_empty() && !running { continue; }
            let Some(old) = old else { continue };
            for &p in ANIMATED {
                // (a property no transition names and none runs on, or one whose value stayed, starts nothing: the
                // values are compared as they stand before any is turned into a transition value)
                let is_running = running && self.transitions.iter().any(|t| t.node == x && t.prop == p);
                let named = decl.iter().any(|d| (d.0 == p || d.0 == "all") && d.1 + d.2 > 0.0);
                let Some(Some(new)) = self.computed.get(x) else { break };
                if !is_running && (!named || same_animated(old, new, p)) { continue; }
                let (Some(a), Some(b)) = (tval(old, p), tval(new, p)) else { self.transitions.retain(|t| !(t.node == x && t.prop == p)); continue };
                let cur = self.transitions.iter().position(|t| t.node == x && t.prop == p);
                if let Some(i) = cur { if self.transitions[i].to == b { continue; } }
                let how = decl.iter().rev().find(|d| d.0 == p || d.0 == "all").filter(|d| d.1 + d.2 > 0.0);
                if let Some(i) = cur { self.transitions.remove(i); }
                if a == b { continue; }
                let Some(&(_, dur, delay, ease)) = how else { continue };
                if dur <= 0.0 { continue; }
                self.transitions.push(Transition { node: x, prop: p, from: a, to: b, start: self.clock, delay, dur, ease });
                self.transitions_started.push((x, p.to_string()));
            }
            // what each running transition shows now
            let now = self.clock;
            let shown: Vec<(&'static str, TVal)> = self.transitions.iter().filter(|t| t.node == x).map(|t| (t.prop, Self::value_at(t, now, self.own_size(x)))).collect();
            let basis = self.cb_size(x);
            if let Some(Some(c)) = self.computed.get_mut(x) { for (p, v) in shown { set_tval(c, p, v, basis); } }
        }
    }
    fn value_at(t: &Transition, now: f64, size: (f64, f64)) -> TVal { let f = ((now - t.start - t.delay) / t.dur).clamp(0.0, 1.0); if f >= 1.0 { t.to.clone() } else { lerp(&t.from, &t.to, eased(t.ease, f), size) } }
    /// a box's border box size as last laid out (transform percentages)
    fn own_size(&self, n: usize) -> (f64, f64) { self.boxes.get(n).copied().flatten().map_or((0.0, 0.0), |b| (b.border[2], b.border[3])) }
    /// move every running transition to the page clock: its value into the computed style (a box value relays out),
    /// finished ones end (transitionend goes to the shell)
    fn tick_transitions(&mut self) {
        let now = self.clock;
        let mut done = vec![];
        for i in 0..self.transitions.len() {
            let t = &self.transitions[i];
            let v = Self::value_at(t, now, self.own_size(t.node));
            let (node, prop) = (t.node, t.prop);
            let basis = self.cb_size(node);
            let t = &self.transitions[i];
            let Some(Some(c)) = self.computed.get_mut(node) else { done.push((i, false)); continue };
            if tval(c, prop).as_ref() != Some(&v) {
                set_tval(c, prop, v, basis);
                if !matches!(t.prop, "opacity" | "color" | "background-color") { self.layout_dirty.push(t.node); if let Some(p) = self.nodes[t.node].parent { self.layout_dirty.push(p); } self.relayout = true; }
            }
            if now >= t.start + t.delay + t.dur { done.push((i, true)); }
        }
        for (i, ended) in done.into_iter().rev() { let t = self.transitions.remove(i); if ended { self.transitions_ended.push((t.node, t.prop.to_string(), t.dur / 1000.0)); } }
    }
    pub fn layout(&mut self, fonts: &dyn Fonts) {
        // running transitions move with the page clock: only their own elements' values change (anim.own-values), so a
        // clock step with nothing else changed restyles nothing; a box value lays out again, a paint value does not
        let ticking = !self.transitions.is_empty() && self.clock != self.ticked_at;
        if !self.dirty && !ticking && self.computed.len() == self.nodes.len() { return; }
        let restyle = self.dirty || self.computed.len() != self.nodes.len();
        self.dirty = false;
        // a new sheet set (sheets() says so) or a change that can't be scoped restyles all; else only the changed parts
        if self.sheet_cache.is_none() { let _ = self.sheets(); }
        if restyle {
        if self.restyle_all || !self.cascade_some() {
            let old_gen: Vec<(usize, String, String, Computed)> = self.generated.iter().map(|g| (g.0, g.1.clone(), g.4.clone(), g.3.clone())).collect();
            self.cascade_all(); self.counts.whole_restyles += 1; self.relayout = true;
            self.whole_restyled(old_gen);
        } else { self.counts.part_restyles += 1; }
        }
        self.restyle_all = false; self.restyle_roots.clear();
        if !self.transitions.is_empty() { self.tick_transitions(); }
        self.ticked_at = self.clock;
        // nothing a box depends on changed: every box stands (a new node made since is outside the document, no box)
        if !self.relayout { self.boxes.resize(self.nodes.len(), None); self.counts.kept_layouts += 1; return; }
        self.space_marks = self.inline_spaces();
        self.relayout = false;
        self.counts.calc = 0;
        let vw = self.media.width as f32; let vh = self.media.height as f32;
        // the kept tree (a new one for new fonts); only the parts of changed elements are built again
        let fonts_key = fonts as *const dyn Fonts as *const () as usize;
        let mut k = match self.kept_tree.take().filter(|k| k.fonts == fonts_key) { Some(k) => { self.counts.kept_trees += 1; k } None => KeptTree::new(fonts_key) };
        let full = std::mem::take(&mut self.rebuild_all) || self.any_shadow || k.fresh;
        k.fresh = false;
        let viewport = k.root;
        k.put_style(viewport, Style { display: Display::Block, size: Size { width: length(vw), height: length(vh) }, ..Style::default() });
        let nn = self.nodes.len();
        k.map.resize(nn, None); k.recs.resize_with(nn, || None);
        let (mut dirty, mut below) = (vec![false; nn], vec![false; nn]);
        for n in std::mem::take(&mut self.layout_dirty) {
            if n >= nn { continue; }
            dirty[n] = true;
            // its parent too: the wrapper a line box puts around an atomic inline (line parts, legends, anonymous
            // tables) is the parent's, made from both styles
            if let Some(p) = self.nodes[n].parent { if p < nn { dirty[p] = true; } }
            let mut x = self.nodes[n].parent; while let Some(p) = x { if below[p] { break; } below[p] = true; x = self.nodes[p].parent; }
        }
        self.build_marks = (dirty, below, full);
        k.stamp += 1;
        if let Some(h) = self.document_element() { self.prebuild(&mut k, h, fonts); }
        let root_kid = self.document_element().and_then(|h| self.build_into(&mut k, h, fonts));
        // absolute boxes join their containing blocks' children (after the in-flow ones)
        let mut given: std::collections::HashMap<usize, Vec<NodeId>> = std::collections::HashMap::new();
        let abs: Vec<(usize, usize)> = k.abs.iter().map(|(a, b)| (*a, *b)).collect();
        for (n, cb) in abs { if let Some(id) = k.map[n] { if cb == usize::MAX || k.map.get(cb).is_some_and(|x| x.is_some()) { given.entry(cb).or_default().push(id); } } }
        let mut cbs: Vec<usize> = given.keys().chain(k.abs_given.keys()).copied().collect(); cbs.sort_unstable(); cbs.dedup();
        for cb in cbs {
            let (cb_id, flow) = if cb == usize::MAX { (viewport, root_kid.into_iter().collect::<Vec<_>>()) } else { match (k.map.get(cb).copied().flatten(), k.recs.get(cb).and_then(|r| r.as_ref())) { (Some(id), Some(r)) => (r.inner.unwrap_or(id), r.flow.clone()), _ => continue } };
            let mut want = flow; want.extend(given.get(&cb).into_iter().flatten().copied());
            k.put_children(cb_id, &want);
        }
        if !given.contains_key(&usize::MAX) { let want: Vec<NodeId> = root_kid.into_iter().collect(); k.put_children(viewport, &want); }
        k.abs_given = given;
        // parts no longer laid out (removed, hidden, moved and not built where they went) leave the tree
        for n in std::mem::take(&mut k.gone) { k.drop_rec(n); }
        let map: Vec<Option<NodeId>> = k.map.clone();
        let mut gen_ids: Vec<Option<NodeId>> = vec![None; self.generated.len()];
        for (i, g) in self.generated.iter().enumerate() { if let Some(r) = k.recs.get(g.0).and_then(|r| r.as_ref()) { gen_ids[i] = r.gens[if g.1 == "after" { 1 } else { 0 }]; } }
        let text_ids: Vec<(usize, NodeId)> = k.recs.iter().flatten().flat_map(|r| r.texts.iter().copied()).collect();
        let mut calc_nodes: Vec<(NodeId, Vec<(&'static str, String)>, f64, f64)> = k.calc_els.iter().filter_map(|n| { let r = k.recs[*n].as_ref()?; let (mut l, em, rem) = r.calc.clone()?;
            // (a vertical box's fields are in its logical axes)
            let mode = self.computed[*n].as_ref().map(vmode).unwrap_or(0); if mode != 0 { for f in l.iter_mut() { f.0 = calc_field_logical(f.0, mode); } }
            Some((r.id, l, em, rem)) }).collect();
        // which of their axes have both insets auto (as built: the passes below fill them in)
        let static_marks: Vec<(usize, NodeId, bool, bool)> = k.marks.iter().filter_map(|(n, m)| { let st = k.built_style(map[*n]?); Some((*n, *m, st.inset.top.is_auto() && st.inset.bottom.is_auto(), st.inset.left.is_auto() && st.inset.right.is_auto())) }).collect();
        let line_parts: Vec<(NodeId, NodeId, f64, f64, Option<f64>)> = k.line_parts.values().flatten().copied().collect();
        let mut t = std::mem::replace(&mut k.t, TaffyTree::new());
        let mut built = std::mem::take(&mut k.built);
        let mut texts = std::mem::take(&mut k.texts);
        // text leaves whose text or parent's style changed measure again (only built elements' leaves can have)
        let (dirty, _, full) = std::mem::take(&mut self.build_marks);
        for (n, id) in &text_ids {
            let Some(p) = self.nodes[*n].parent else { continue };
            if !full && !dirty.get(p).copied().unwrap_or(false) && texts.contains_key(id) { continue; }
            let Some(c) = self.computed[p].as_ref() else { continue };
            let shown = collapse_marked(&self.nodes[*n].text, &c.white_space, self.space_marks.get(*n).copied().unwrap_or(0));
            let same = texts.get(id).is_some_and(|(tx, pc)| *tx == shown && same_layout(pc, c));
            if !same { let _ = t.mark_dirty(*id); texts.insert(*id, (shown, c.clone())); }
        }
        // orthogonal flow roots (vertical boxes in horizontal writing) and their own trees; each measures its
        // max-content size first, which the outer pass sizes its box by
        let vroots: Vec<(usize, NodeId, NodeId, u8)> = k.recs.iter().enumerate().filter_map(|(n, r)| { let r = r.as_ref()?; Some((n, r.id, r.inner?, self.computed[n].as_ref().map(vmode).unwrap_or(1))) }).collect();
        let mut vnew = std::mem::take(&mut k.vsizes);
        vnew.retain(|n, _| vroots.iter().any(|v| v.0 == *n));
        for (n, o, r, _) in &vroots {
            let (nodes, computed, marks) = (&self.nodes, &self.computed, &self.space_marks[..]);
            let mut st = t.style(*r).unwrap().clone();
            if st.size != (Size { width: auto(), height: auto() }) { st.size = Size { width: auto(), height: auto() }; t.set_style(*r, st).unwrap(); }
            t.compute_layout_with_measure(*r, Size { width: AvailableSpace::MaxContent, height: AvailableSpace::MaxContent }, |input, _id, ctx, style| {
                with_baseline(taffy::compute_leaf_layout(input, style, |_, _| 0.0, |known, avail| leaf_size(nodes, computed, marks, fonts, &vnew, known, avail, ctx.as_deref())), nodes, computed, fonts, ctx.as_deref())
            }).unwrap();
            let rl = *t.layout(*r).unwrap();
            let natural = (rl.size.height, rl.size.width);
            if vnew.get(n) != Some(&natural) { vnew.insert(*n, natural); let _ = t.mark_dirty(*o); }
        }
        for pass in 0..3 {
        let nodes = &self.nodes;
        let computed = &self.computed;
        let marks = &self.space_marks[..];
        t.compute_layout_with_measure(viewport, Size { width: AvailableSpace::Definite(vw), height: AvailableSpace::Definite(vh) }, |input, _id, ctx, style| {
            with_baseline(taffy::compute_leaf_layout(input, style, |_, _| 0.0, |known, avail| leaf_size(nodes, computed, marks, fonts, &vnew, known, avail, ctx.as_deref())), nodes, computed, fonts, ctx.as_deref())
        }).unwrap();
        // orthogonal flow roots: each one's tree laid out in the content box the outer pass gave it; a size it
        // measures differently from last time lays the page out again
        let mut changed = false;
        for (n, o, r, mode) in &vroots {
            let Ok(ol) = t.layout(*o).map(|l| *l) else { continue };
            let cw = (ol.size.width - ol.border.left - ol.border.right - ol.padding.left - ol.padding.right).max(0.0);
            let ch = (ol.size.height - ol.border.top - ol.border.bottom - ol.padding.top - ol.padding.bottom).max(0.0);
            let _ = mode;
            let mut st = t.style(*r).unwrap().clone();
            st.size = Size { width: auto(), height: auto() };
            if t.style(*r).unwrap() != &st { t.set_style(*r, st.clone()).unwrap(); }
            t.compute_layout_with_measure(*r, Size { width: AvailableSpace::Definite(ch), height: AvailableSpace::Definite(cw) }, |input, _id, ctx, style| {
                with_baseline(taffy::compute_leaf_layout(input, style, |_, _| 0.0, |known, avail| leaf_size(nodes, computed, marks, fonts, &vnew, known, avail, ctx.as_deref())), nodes, computed, fonts, ctx.as_deref())
            }).unwrap();
            let rl = *t.layout(*r).unwrap();
            let natural = (rl.size.height, rl.size.width);
            // then exactly the content box
            st.size = Size { width: length(ch), height: length(cw) };
            t.set_style(*r, st).unwrap();
            t.compute_layout_with_measure(*r, Size { width: AvailableSpace::Definite(ch), height: AvailableSpace::Definite(cw) }, |input, _id, ctx, style| {
                with_baseline(taffy::compute_leaf_layout(input, style, |_, _| 0.0, |known, avail| leaf_size(nodes, computed, marks, fonts, &vnew, known, avail, ctx.as_deref())), nodes, computed, fonts, ctx.as_deref())
            }).unwrap();
            if let Some(was) = vnew.get(n) { if (was.0 - natural.0).abs() > 0.01 || (was.1 - natural.1).abs() > 0.01 { vnew.insert(*n, natural); let _ = t.mark_dirty(*o); changed = true; } }
        }

        // atomic inlines' line parts: each box's first baseline (or middle) on its line's
        for (part, bx, a, d, middle) in &line_parts {
            let (pl, bl) = (*t.layout(*part).unwrap(), *t.layout(*bx).unwrap());
            let top = match middle {
                // vertical-align: middle: the margin box's middle half an x-height above the baseline
                Some(half_x) => (bl.location.y - bl.margin.top - pl.padding.top) as f64 + (bl.size.height + bl.margin.top + bl.margin.bottom) as f64 / 2.0 + half_x,
                None => { let Some(base) = first_baseline(&t, *bx, nodes, computed, fonts) else { continue }; (bl.location.y - pl.padding.top) as f64 + base }
            };
            let content = (pl.size.height - pl.padding.top - pl.padding.bottom) as f64;
            let (pt, pb) = ((a - top).max(0.0) as f32, (d - (content - top)).max(0.0) as f32);
            let mut st = t.style(*part).unwrap().clone();
            let was = st.clone();
            st.padding.top = LengthPercentage::length(pt); st.padding.bottom = LengthPercentage::length(pb);
            if st != was { t.set_style(*part, st).unwrap(); changed = true; }
        }
        // calc() lengths: resolved against the containing block this pass gave, then laid out again
        if pass == 2 || (calc_nodes.is_empty() && static_marks.is_empty() && line_parts.is_empty() && !changed) { break; }
        // auto insets of a reparented absolute box: its static position, from the mark left in its parent, measured
        // from its containing block's padding box
        let page_xy = |t: &TaffyTree<Leaf>, mut id: NodeId| { let (mut x, mut y) = (0.0f32, 0.0f32); loop { let l = t.layout(id).unwrap(); x += l.location.x; y += l.location.y; match t.parent(id) { Some(p) => id = p, None => break } } (x, y) };
        for (n, mark, auto_y, auto_x) in &static_marks {
            let Some(id) = map[*n] else { continue };
            let Some(cb) = t.parent(id) else { continue };
            let (mx, my) = page_xy(&t, *mark);
            let (cx, cy) = page_xy(&t, cb);
            let cbl = *t.layout(cb).unwrap();
            let mut st = t.style(id).unwrap().clone();
            let was = st.clone();
            if *auto_y { st.inset.top = LengthPercentageAuto::length(my - cy - cbl.border.top); }
            if *auto_x { st.inset.left = LengthPercentageAuto::length(mx - cx - cbl.border.left); }
            if st != was { built.entry(id).or_insert(was); t.set_style(id, st).unwrap(); changed = true; }
        }
        for (id, list, em, rem) in &calc_nodes {
            let Some(parent) = t.parent(*id) else { continue };
            let pl = *t.layout(parent).unwrap();
            let abs_pos = t.style(*id).unwrap().position == Position::Absolute;
            let inner_w = pl.size.width - pl.border.left - pl.border.right - if abs_pos { 0.0 } else { pl.padding.left + pl.padding.right };
            let inner_h = pl.size.height - pl.border.top - pl.border.bottom - if abs_pos { 0.0 } else { pl.padding.top + pl.padding.bottom };
            let mut st = t.style(*id).unwrap().clone();
            for (f, e) in list {
                let vertical = matches!(*f, "top" | "bottom" | "height" | "min-height" | "max-height");
                let basis = if vertical { inner_h } else { inner_w } as f64;
                let Some(v) = calc_value(e, basis, *em, *rem, self.media.width, self.media.height) else { continue };
                let v = v as f32;
                let (l, d) = (LengthPercentageAuto::length(v), Dimension::length(v));
                match *f {
                    "top" => st.inset.top = l, "right" => st.inset.right = l, "bottom" => st.inset.bottom = l, "left" => st.inset.left = l,
                    "margin-top" => st.margin.top = l, "margin-right" => st.margin.right = l, "margin-bottom" => st.margin.bottom = l, "margin-left" => st.margin.left = l,
                    "width" => st.size.width = d, "height" => st.size.height = d, "flex-basis" => st.flex_basis = d,
                    "min-width" => st.min_size.width = l, "min-height" => st.min_size.height = l, "max-width" => st.max_size.width = l, "max-height" => st.max_size.height = l,
                    "padding-top" => st.padding.top = LengthPercentage::length(v), "padding-right" => st.padding.right = LengthPercentage::length(v), "padding-bottom" => st.padding.bottom = LengthPercentage::length(v), "padding-left" => st.padding.left = LengthPercentage::length(v),
                    _ => {}
                }
            }
            if &st != t.style(*id).unwrap() { built.entry(*id).or_insert_with(|| t.style(*id).unwrap().clone()); t.set_style(*id, st).unwrap(); changed = true; }
        }
        if !changed { break; }
        }
        // absolute positions: taffy's locations are relative to the taffy parent
        self.boxes = vec![None; self.nodes.len()];
        self.text_boxes.clear();
        let mut origin: FxMap<NodeId, (f64, f64)> = FxMap::default();
        // every box's matrix: its ancestors' transforms then its own, each about its transform-origin (CSS Transforms 1);
        // a box's place is the bounding box of its transformed border box, as getBoundingClientRect gives
        let mut mats: FxMap<NodeId, Affine> = FxMap::default();
        let mut stack = vec![(viewport, 0.0f64, 0.0f64, IDENTITY)];
        let mut back: FxMap<NodeId, usize> = FxMap::default();
        for (i, id) in map.iter().enumerate() { if let Some(id) = id { back.insert(*id, i); } }
        // ::before/::after boxes transform too
        let gen_of: FxMap<NodeId, usize> = gen_ids.iter().enumerate().filter_map(|(i, id)| id.map(|id| (id, i))).collect();
        // each scroller's scrollport (its padding box on the page) for the sticky boxes inside it
        let mut ports: FxMap<usize, [f64; 4]> = FxMap::default();
        let view = t.layout(viewport).map(|l| [0.0, 0.0, l.size.width as f64, l.size.height as f64]).unwrap_or([0.0; 4]);
        while let Some((id, x, y, m)) = stack.pop() {
            let l = t.layout(id).unwrap();
            let (mut ax, mut ay) = (x + l.location.x as f64, y + l.location.y as f64);
            if let Some(n) = back.get(&id).copied() { if let Some(c) = self.computed[n].as_ref() {
                let (w, h) = (l.size.width as f64, l.size.height as f64);
                if c.position == "sticky" {
                    // position: sticky (CSS Positioned Layout 3, 3.4): kept inside its nearest scrollport inset by its
                    // top/right/bottom/left, never past its containing block (the parent's content box)
                    let mut a = self.nodes[n].parent; let mut port = view;
                    while let Some(q) = a { if let Some(r) = ports.get(&q) { port = *r; break; } a = self.nodes[q].parent; }
                    let cb = self.nodes[n].parent.and_then(|q| map.get(q).copied().flatten()).and_then(|pid| { let pl = t.layout(pid).ok()?; let (px, py) = origin.get(&pid).copied()?;
                        Some([px + (pl.border.left + pl.padding.left) as f64, py + (pl.border.top + pl.padding.top) as f64, px + (pl.size.width - pl.border.right - pl.padding.right) as f64, py + (pl.size.height - pl.border.bottom - pl.padding.bottom) as f64]) });
                    let px = |i: usize, along: f64| match &c.inset[i] { Len::Px(v) => Some(*v), Len::Pct(v) => Some(v / 100.0 * along), _ => None };
                    let (pw, ph) = (port[2] - port[0], port[3] - port[1]);
                    let (mut dx, mut dy) = (0.0f64, 0.0f64);
                    if let Some(tp) = px(0, ph) { dy = dy.max(port[1] + tp - ay); }
                    if let Some(bt) = px(2, ph) { if dy == 0.0 { dy = dy.min(port[3] - bt - (ay + h)); } }
                    if let Some(lf) = px(3, pw) { dx = dx.max(port[0] + lf - ax); }
                    if let Some(rt) = px(1, pw) { if dx == 0.0 { dx = dx.min(port[2] - rt - (ax + w)); } }
                    if let Some(cb) = cb {
                        let m = |c: &Len| match c { Len::Px(v) => *v, _ => 0.0 };
                        dy = dy.min((cb[3] - m(&c.margin[2]) - (ay + h)).max(0.0)).max((cb[1] + m(&c.margin[0]) - ay).min(0.0));
                        dx = dx.min((cb[2] - m(&c.margin[1]) - (ax + w)).max(0.0)).max((cb[0] + m(&c.margin[3]) - ax).min(0.0));
                    }
                    ax += dx; ay += dy;
                }
                if c.overflow_x != "visible" || c.overflow_y != "visible" {
                    ports.insert(n, [ax + l.border.left as f64, ay + l.border.top as f64, ax + w - l.border.right as f64, ay + h - l.border.bottom as f64]);
                }
            } }
            let mut m = m;
            let gen_style = gen_of.get(&id).map(|i| &self.generated[*i].3);
            if let Some(c) = back.get(&id).and_then(|n| self.computed[*n].as_ref()).or(gen_style) {
                let (w, h) = (l.size.width as f64, l.size.height as f64);
                if let Some(own) = transform_of(c, w, h) { let (ox, oy) = transform_origin(c, w, h); m = mul(mul(mul(m, translation(ax + ox, ay + oy)), own), translation(-(ax + ox), -(ay + oy))); }
            }
            origin.insert(id, (ax, ay));
            mats.insert(id, m);
            // children scroll with their parent's scroll offset
            let (sx, sy) = back.get(&id).map(|n| self.nodes[*n].scroll).unwrap_or((0.0, 0.0));
            for ch in t.children(id).unwrap() { stack.push((ch, ax - sx, ay - sy, m)); }
        }
        // the boxes in orthogonal flow roots' trees: their logical rects turned into the root's content box (inline
        // axis down; block axis from the right in vertical-rl, from the left in vertical-lr), with layouts in physical
        // terms for the passes below
        let mut phys: FxMap<NodeId, taffy::Layout> = FxMap::default();
        for (n, o, r, mode) in &vroots {
            let (Some(&(ox, oy)), Some(&m0), Ok(ol)) = (origin.get(o), mats.get(o), t.layout(*o)) else { continue };
            let (cx, cy) = (ox + (ol.border.left + ol.padding.left) as f64, oy + (ol.border.top + ol.padding.top) as f64);
            let cw = (ol.size.width - ol.border.left - ol.border.right - ol.padding.left - ol.padding.right) as f64;
            // scrollTop moves along the inline axis; scrollLeft along the block axis (negative in vertical-rl)
            let lscroll = |q: usize| { let (sx, sy) = self.nodes[q].scroll; (sy, if *mode == 1 { -sx } else { sx }) };
            let (lsx, lsy) = lscroll(*n);
            let mut stack: Vec<(NodeId, f64, f64, Affine)> = t.children(*r).unwrap().into_iter().map(|ch| (ch, -lsx, -lsy, m0)).collect();
            while let Some((id, px, py, m)) = stack.pop() {
                let l = *t.layout(id).unwrap();
                let (lx, ly) = (px + l.location.x as f64, py + l.location.y as f64);
                let (w, h) = (l.size.height as f64, l.size.width as f64);
                let x = if *mode == 1 { cx + cw - (ly + w) } else { cx + ly };
                let y = cy + lx;
                let mut m = m;
                let gen_style = gen_of.get(&id).map(|i| &self.generated[*i].3);
                if let Some(c) = back.get(&id).and_then(|q| self.computed[*q].as_ref()).or(gen_style) {
                    if let Some(own) = transform_of(c, w, h) { let (tx, ty) = transform_origin(c, w, h); m = mul(mul(mul(m, translation(x + tx, y + ty)), own), translation(-(x + tx), -(y + ty))); }
                }
                origin.insert(id, (x, y)); mats.insert(id, m);
                let mut pl = l;
                pl.size = Size { width: l.size.height, height: l.size.width };
                let so = &l.scrollable_overflow_rect;
                pl.scrollable_overflow_rect = taffy::ScrollableOverflow::new(Rect { left: so.top().min(0.0), right: so.bottom().abs(), top: so.left().min(0.0), bottom: so.right().abs() }, Point { x: false, y: false });
                pl.scrollbar_size = Size { width: l.scrollbar_size.height, height: l.scrollbar_size.width };
                pl.border = to_physical(&l.border, *mode); pl.padding = to_physical(&l.padding, *mode); pl.margin = to_physical(&l.margin, *mode);
                phys.insert(id, pl);
                let (ssx, ssy) = back.get(&id).map(|q| lscroll(*q)).unwrap_or((0.0, 0.0));
                for ch in t.children(id).unwrap() { stack.push((ch, lx - ssx, ly - ssy, m)); }
            }
        }
        let lay = |id: NodeId| -> taffy::Layout { phys.get(&id).copied().unwrap_or_else(|| *t.layout(id).unwrap()) };
        self.scales = map.iter().map(|id| id.and_then(|id| mats.get(&id)).map_or(1.0, |m| (m[0] * m[3] - m[1] * m[2]).abs().sqrt())).collect();
        let placed = |id: &NodeId, w: f64, h: f64| -> [f64; 4] { let (x, y) = origin[id]; map_rect(mats[id], [x, y, w, h]) };
        let quad = |id: &NodeId| -> Option<[[f64; 2]; 4]> {
            let m = mats.get(id)?;
            if m[1].abs() < 1e-9 && m[2].abs() < 1e-9 { return None; }
            let l = lay(*id); let (x, y) = *origin.get(id)?; let (w, h) = (l.size.width as f64, l.size.height as f64);
            Some([(x, y), (x + w, y), (x + w, y + h), (x, y + h)].map(|(px, py)| [m[0] * px + m[2] * py + m[4], m[1] * px + m[3] * py + m[5]]))
        };
        self.quads = map.iter().map(|id| id.as_ref().and_then(|id| quad(id))).chain(gen_ids.iter().map(|id| id.as_ref().and_then(|id| quad(id)))).collect();
        for (n, id) in map.iter().enumerate() {
            let Some(id) = id else { continue };
            if !origin.contains_key(id) { continue; }
            let l = lay(*id);
            let inner = [l.size.width as f64 - (l.border.left + l.border.right) as f64, l.size.height as f64 - (l.border.top + l.border.bottom) as f64];
            self.boxes[n] = Some(Boxes {
                border: placed(id, l.size.width as f64, l.size.height as f64),
                borders: [l.border.top as f64, l.border.right as f64, l.border.bottom as f64, l.border.left as f64],
                padding: [l.padding.top as f64, l.padding.right as f64, l.padding.bottom as f64, l.padding.left as f64],
                scroll_size: [inner[0] + l.scroll_width() as f64, inner[1] + l.scroll_height() as f64],
                offset_parent: None, clip: None,
            });
        }
        // an orthogonal flow root scrolls over its tree's content
        for (n, _, r, _) in &vroots {
            let (Some(b), Ok(rl)) = (self.boxes[*n].as_mut(), t.layout(*r)) else { continue };
            let (pw, ph) = (b.padding[1] + b.padding[3], b.padding[0] + b.padding[2]);
            b.scroll_size = [b.scroll_size[0].max(pw + rl.scrollable_overflow_rect.bottom().abs() as f64), b.scroll_size[1].max(ph + rl.scrollable_overflow_rect.right().abs() as f64)];
        }
        // an inline element's box is its content area, centred in the line box its line-height makes (the top gets the
        // floor of half the leading, as in Blink)
        for n in 0..self.nodes.len() {
            let (Some(c), Some(b)) = (self.computed[n].as_ref(), self.boxes[n].as_mut()) else { continue };
            if c.display != "inline" || self.nodes[n].svg { continue; }
            // a flex or grid container's children are blockified (CSS Display 3): their box is the whole line
            let parent_display = self.nodes[n].parent.and_then(|p| self.computed[p].as_ref()).map(|p| p.display.as_str()).unwrap_or("");
            if matches!(parent_display, "flex" | "inline-flex" | "grid" | "inline-grid") { continue; }
            // (the box is placed through its transforms: line-height and content height scale with it)
            let k = self.scales.get(n).copied().unwrap_or(1.0);
            if let Some(lh) = c.line_height_px().map(|x| x * k) { let ch = fonts.content_height(c) * k; let lines = (b.border[3] / lh).round().max(1.0); if lines == 1.0 && ch < b.border[3] { b.border[1] += ((b.border[3] - ch) / 2.0 / k).floor() * k; b.border[3] = ch; } }
        }
        for (n, id) in &text_ids { if !origin.contains_key(id) { continue; } let l = lay(*id); self.text_boxes.push((*n, placed(id, l.size.width as f64, l.size.height as f64))); }
        for (i, id) in gen_ids.iter().enumerate() { if let Some(id) = id { if !origin.contains_key(id) { continue; } let l = lay(*id); self.generated[i].2.border = placed(id, l.size.width as f64, l.size.height as f64); } }
        drop(lay);
        k.t = t; k.built = built; k.texts = texts; k.vsizes = vnew;
        self.kept_tree = Some(k);
        self.svg_boxes();
        // offset parents and clips, top-down
        let mut stack: Vec<(usize, Option<usize>, Option<[f64; 4]>)> = self.document_element().map(|h| vec![(h, None, None)]).unwrap_or_default();
        while let Some((n, op, clip)) = stack.pop() {
            let Some(c) = self.computed[n].as_ref() else { continue };
            let (positioned, clips) = (c.position != "static", c.overflow_x != "visible" || c.overflow_y != "visible");
            // an absolutely positioned box's `clip: rect(top, right, bottom, left)` (CSS 2 11.1.2, offsets from its
            // border box's top left; auto = that edge) clips it and everything in it
            let clip = match (matches!(c.position.as_str(), "absolute" | "fixed"), other(c, "clip"), self.boxes[n]) {
                (true, Some(v), Some(b)) if v.trim_start().starts_with("rect(") => {
                    let inner = v.trim().trim_start_matches("rect(").trim_end_matches(')');
                    let parts: Vec<&str> = inner.split(|ch: char| ch == ',' || ch.is_whitespace()).filter(|x| !x.is_empty()).collect();
                    let at = |i: usize, auto: f64| parts.get(i).and_then(|x| x.strip_suffix("px").or(if *x == "0" { Some("0") } else { None })).and_then(|x| x.parse::<f64>().ok()).unwrap_or(auto);
                    if parts.len() == 4 {
                        let (t, r, bo, l) = (at(0, 0.0), at(1, b.border[2]), at(2, b.border[3]), at(3, 0.0));
                        let own = [b.border[0] + l, b.border[1] + t, (r - l).max(0.0), (bo - t).max(0.0)];
                        Some(match clip { Some(k) => intersect(k, own), None => own })
                    } else { clip }
                }
                _ => clip,
            };
            if let Some(b) = self.boxes[n].as_mut() { b.offset_parent = op; b.clip = clip; }
            let next_op = if positioned || matches!(self.nodes[n].tag.as_str(), "body" | "td" | "th" | "table") { Some(n) } else { op };
            let next_clip = if clips {
                self.boxes[n].map(|b| { let r = [b.border[0] + b.borders[3], b.border[1] + b.borders[0], b.border[2] - b.borders[1] - b.borders[3], b.border[3] - b.borders[0] - b.borders[2]]; match clip { Some(k) => intersect(k, r), None => r } })
            } else { clip };
            for ch in self.flat_children(n) { stack.push((ch, next_op, next_clip)); }
        }
    }

    /// element n's node in the kept tree, built again only where the build marks say (concept tree.invalidate): an
    /// element whose part stands keeps its node and everything under it, and is only walked through when something
    /// under it changed; a rebuilt one keeps its own node, its text leaves and its ::before/::after leaves
    /// an element's part of the layout tree: kept (with its kept children walked for changes below) or built again.
    /// This frame stays small, since it is what nests as deep as the document (stack.bounded-frames: a WebAssembly
    /// stack is 1 MB); the building itself is build_fresh, which by then finds its children built (prebuild)
    #[inline(never)]
    fn build_into(&mut self, k: &mut KeptTree, n: usize, fonts: &dyn Fonts) -> Option<NodeId> {
        let c = self.computed[n].as_ref()?;
        if c.display == "none" { return None; }
        // built already in this pass (prebuild does children before their parents)
        if let Some(r) = k.recs[n].as_ref() { if r.stamp == k.stamp { return Some(r.id); } }
        let (is_dirty, is_below) = (self.build_marks.2 || self.build_marks.0[n], self.build_marks.1[n]);
        if !is_dirty && k.recs[n].is_some() {
            let stamp = k.stamp;
            let r = k.recs[n].as_mut().unwrap();
            r.stamp = stamp;
            let (id, kids) = (r.id, if is_below { r.kids.clone() } else { vec![] });
            for ch in kids { self.build_into(k, ch, fonts); }
            return Some(id);
        }
        self.build_fresh(k, n, fonts)
    }
    /// the elements under `root` that this pass builds again, built children first, from a list rather than by
    /// recursion: whatever the document's depth, a parent's build then only collects its children's parts
    fn prebuild(&mut self, k: &mut KeptTree, root: usize, fonts: &dyn Fonts) {
        let full = self.build_marks.2;
        let needs = |pg: &Page, k: &KeptTree, x: usize| full || pg.build_marks.0[x] || k.recs[x].is_none();
        // (node, children pushed yet)
        let mut stack: Vec<(usize, bool)> = vec![(root, false)];
        while let Some((x, opened)) = stack.pop() {
            let shown = self.nodes[x].kind == Kind::Element && self.computed.get(x).and_then(|c| c.as_ref()).is_some_and(|c| c.display != "none");
            if !shown { continue; }
            if opened { if needs(self, k, x) && k.recs[x].as_ref().is_none_or(|r| r.stamp != k.stamp) { self.build_fresh(k, x, fonts); } continue; }
            let leaf_kids = self.nodes[x].svg || matches!(self.nodes[x].tag.as_str(), "textarea" | "select");
            let walk = needs(self, k, x) || self.build_marks.1[x];
            stack.push((x, true));
            if walk && !leaf_kids { for ch in self.flat_children(x).into_iter().rev() { if self.nodes[ch].kind == Kind::Element { stack.push((ch, false)); } } }
        }
    }
    #[inline(never)]
    fn build_fresh(&mut self, k: &mut KeptTree, n: usize, fonts: &dyn Fonts) -> Option<NodeId> {
        let c = self.computed[n].as_ref()?.clone();
        let old = k.recs[n].take();
        let (old_texts, old_gens, old_kids, old_extras, old_id, old_inner) = match old { Some(r) => (r.texts, r.gens, r.kids, r.extras, Some(r.id), r.inner), None => (vec![], [None, None], vec![], vec![], None, None) };
        // a vertical box lays out in its logical axes; one in horizontal writing roots a tree of its own
        let mode = vmode(&c);
        let orth = mode != 0 && self.nodes[n].parent.and_then(|p| self.computed[p].as_ref()).map_or(true, |pc| vmode(pc) == 0);
        let mut kids: Vec<(NodeId, bool)> = vec![];
        let mut texts: Vec<(usize, NodeId)> = vec![];
        let mut el_kids: Vec<usize> = vec![];
        let mut extras: Vec<NodeId> = vec![];
        let mut gens: [Option<NodeId>; 2] = [None, None];
        let mut line_parts: Vec<(NodeId, NodeId, f64, f64, Option<f64>)> = vec![];
        let mut any_block = false;
        // its ::before and ::after (generated is in element order, so a binary search finds them)
        let from = self.generated.partition_point(|g| g.0 < n);
        let to = from + self.generated[from..].iter().take_while(|g| g.0 == n).count();
        let gen_at = |pg: &Page, after: bool| (from..to).find(|&i| (pg.generated[i].1 == "after") == after);
        if let Some(i) = gen_at(self, false) { if let Some(id) = self.gen_leaf(k, i, old_gens[0]) { gens[0] = Some(id); let inl = inline_level(&self.generated[i].3); if !inl { any_block = true; } kids.push((id, inl)); } }
        let in_svg = self.nodes[n].svg;
        let rendered_legend = if self.nodes[n].tag == "fieldset" { self.nodes[n].children.iter().copied().find(|k| self.nodes[*k].kind == Kind::Element && self.nodes[*k].tag == "legend").filter(|k| self.computed[*k].as_ref().is_some_and(|l| l.position != "absolute" && l.position != "fixed" && other(l, "float").map_or(true, |f| f == "none" || f == "unset"))) } else { None };
        // a textarea's text is its value, drawn in its own box (a measured leaf), not laid out as children
        let is_textarea = matches!(self.nodes[n].tag.as_str(), "textarea" | "select");
        // a flex or grid container lays its items out in order-modified document order (CSS Flexbox 5.4: by `order`, then
        // tree order)
        // a display: contents child has no box: its children lay out here in its place (CSS Display 3)
        let mut in_order = vec![];
        let mut stack: Vec<usize> = self.flat_children(n).into_iter().rev().collect();
        while let Some(ch) = stack.pop() {
            if self.nodes[ch].kind == Kind::Element && self.computed[ch].as_ref().is_some_and(|x| x.display == "contents") { stack.extend(self.nodes[ch].children.iter().rev().copied()); } else { in_order.push(ch); }
        }
        if c.display.contains("flex") || c.display.contains("grid") {
            let ord = |ch: usize| -> i64 { if self.nodes[ch].kind != Kind::Element { return 0; } self.computed[ch].as_ref().and_then(|cc| other(cc, "order")).and_then(|o| o.trim().parse::<i64>().ok()).unwrap_or(0) };
            if in_order.iter().any(|ch| ord(*ch) != 0) { in_order.sort_by_key(|ch| ord(*ch)); }
        }
        // a wrapper made here around a child's node (kept in this element's part, dropped when it is built again)
        let wrap = |k: &mut KeptTree, extras: &mut Vec<NodeId>, st: Style, id: NodeId| { let w = new_parent(&mut k.t, st, &[id]); extras.push(w); w };
        for ch in in_order {
            if in_svg || is_textarea { continue; } // an SVG's shapes are drawn in its viewport, not laid out (their boxes: svg_boxes)
            match self.nodes[ch].kind {
                Kind::Text => {
                    let txt = &self.nodes[ch].text;
                    if txt.trim_matches(|ch: char| ch.is_ascii_whitespace()).is_empty() && !c.white_space.starts_with("pre") && self.space_marks.get(ch).copied().unwrap_or(0) == 0 { continue; } // only spaces, tabs and line breaks collapse away (a space between inline boxes stays)
                    let id = match old_texts.iter().find(|x| x.0 == ch) { Some(x) => x.1, None => k.t.new_leaf_with_context(Style::default(), Leaf::Text(ch)).unwrap() };
                    texts.push((ch, id));
                    kids.push((id, true));
                }
                Kind::Element => {
                    let Some(cc) = self.computed[ch].as_ref() else { continue };
                    if cc.display == "none" { if let Some(Some(_)) = self.styled.get(ch) { self.styled[ch] = None; } continue; }
                    let cc = cc.clone();
                    let (position, inl) = (cc.position.clone(), inline_level(&cc));
                    let block_parent = matches!(c.display.as_str(), "block" | "inline-block" | "list-item" | "flow-root" | "table-cell");
                    let Some(id) = self.build_into(k, ch, fonts) else { continue };
                    el_kids.push(ch);
                    // an inline-level box with another vertical-align (top, middle, bottom ...) stays at its line's top as
                    // before rows were baseline-aligned; only baseline, sub and super take part in the baseline
                    if cc.display.starts_with("inline") && !matches!(cc.position.as_str(), "absolute" | "fixed") && !c.display.contains("flex") && !c.display.contains("grid") && !matches!(other(&cc, "vertical-align").as_deref(), None | Some("baseline") | Some("sub") | Some("super")) {
                        let mut cs = k.built_style(id).clone(); cs.align_self = Some(AlignItems::FLEX_START); k.put_style(id, cs);
                    }
                    // vertical-align: super / sub on an inline box: its baseline raised by a third of the parent's font
                    // size and a pixel, or lowered by a fifth and a pixel (Blink's shifts), as a relative offset
                    if cc.display == "inline" && cc.position == "static" && vmode(&cc) == 0 && vmode(&c) == 0 {
                        let shift = match other(&cc, "vertical-align").as_deref() { Some("super") => -(c.font_size / 3.0 + 1.0), Some("sub") => c.font_size / 5.0 + 1.0, _ => 0.0 };
                        if shift != 0.0 { let mut cs = k.built_style(id).clone(); cs.inset.top = LengthPercentageAuto::length(shift.floor() as f32); k.put_style(id, cs); }
                    }
                    // its containing block: only an absolute or fixed box looks for one
                    let out_of_flow = position == "absolute" || position == "fixed";
                    let cb = if !out_of_flow { n } else if position == "fixed" { usize::MAX } else { self.containing_block(ch) };
                    if out_of_flow && cb != n {
                        k.abs.insert(ch, cb);
                        // where it would have flowed: a box of no size in its place (not in a flex or grid parent,
                        // whose gaps it would add to; there the static position is the content box's start)
                        let st = k.built_style(id);
                        let auto_axis = (st.inset.top.is_auto() && st.inset.bottom.is_auto()) || (st.inset.left.is_auto() && st.inset.right.is_auto());
                        if auto_axis && !c.display.contains("flex") && !c.display.contains("grid") {
                            let mark = k.t.new_leaf(Style { display: Display::Block, size: Size { width: length(0.0), height: length(0.0) }, ..Style::default() }).unwrap();
                            kids.push((mark, false)); extras.push(mark);
                            k.marks.insert(ch, mark);
                        } else { k.marks.remove(&ch); }
                        continue;
                    }
                    k.abs.remove(&ch); k.marks.remove(&ch);
                    if position == "absolute" { kids.push((id, false)); }
                    else if Some(ch) == rendered_legend {
                        // a fieldset's rendered legend (HTML rendering 15.3.13): as wide as its content (a row of one
                        // gives it fit-content width, max-width against the fieldset's content box), its top on the
                        // fieldset's border box top, the content after it (a legend taller than the border widens it)
                        let (bt, pt) = (c.used_border()[0] as f32, match c.padding[0] { Len::Px(x) => x as f32, _ => 0.0 });
                        let row = new_parent(&mut k.t, Style { display: Display::Flex, align_items: AlignItems::FLEX_START, flex_direction: FlexDirection::Row, margin: Rect { top: LengthPercentageAuto::length(-(bt + pt)), bottom: LengthPercentageAuto::length(pt), left: LengthPercentageAuto::length(0.0), right: LengthPercentageAuto::length(0.0) }, ..Style::default() }, &[id]);
                        extras.push(row); any_block = true; kids.push((row, false));
                    }
                    else if is_table_box(&cc.display) && !is_table_box(&c.display) {
                        // a table part outside a table sits in an anonymous table (CSS Tables 3), which is as wide as
                        // its content: a row of one gives it that width
                        let row = new_parent(&mut k.t, Style { display: Display::Flex, align_items: AlignItems::FLEX_START, flex_direction: FlexDirection::Row, ..Style::default() }, &[id]);
                        extras.push(row); any_block = true; kids.push((row, false));
                    }
                    else if cc.display == "inline" && block_parent && self.has_line_boxes(ch) && (strut(fonts, &cc) != strut(fonts, &c) || cc.font_size != c.font_size) {
                        // an inline box with its own font or line height sits on the line's baseline beside the block's
                        // strut (CSS 2 10.8): the line is as tall as the higher top and the lower bottom of the two
                        let (a, d) = strut(fonts, &c);
                        let (ia, id_) = strut(fonts, &cc);
                        let line = wrap(k, &mut extras, Style { display: Display::Flex, flex_direction: FlexDirection::Column, align_items: AlignItems::FLEX_START,
                            padding: Rect { top: LengthPercentage::length((a - ia).max(0.0) as f32), left: LengthPercentage::length(0.0), right: LengthPercentage::length(0.0), bottom: LengthPercentage::length((d - id_).max(0.0) as f32) }, ..Style::default() }, id);
                        kids.push((line, true));
                    }
                    else if cc.display != "inline" && inl && block_parent && (self.has_line_boxes(ch) || other(&cc, "vertical-align").as_deref() == Some("middle")) {
                        // an atomic inline with lines: its first line's baseline sits on the line's (CSS 2 10.8.1);
                        // where that is is known once it is laid out (the passes in layout set this part's padding)
                        let (a, d) = strut(fonts, &c);
                        let width = line_part_width(k, id, &cc.width);
                        // (the part places its box on the line by its own padding, so a baseline-aligned row takes it
                        // at its top)
                        let line = wrap(k, &mut extras, Style { display: Display::Flex, flex_direction: FlexDirection::Column, align_items: AlignItems::FLEX_START, align_self: Some(AlignItems::FLEX_START), size: Size { width, height: auto() }, ..Style::default() }, id);
                        let middle = (other(&cc, "vertical-align").as_deref() == Some("middle")).then(|| fonts.x_height(&c) / 2.0);
                        line_parts.push((line, id, a, d, middle));
                        kids.push((line, true));
                    }
                    else if cc.display != "inline" && inl && block_parent && !self.has_line_boxes(ch) {
                        // an atomic inline with no lines of its own: an inline-block's baseline is its bottom margin edge
                        // (CSS 2 10.8.1), which sits on the line's baseline: the line's strut (the parent font's ascent and
                        // descent, with half the leading each side) keeps room above and below it
                        // a flex or grid box's baseline comes from its first item, which with no baseline of its own
                        // has one made from its bottom border edge (CSS Flexbox 8.5): about the box's bottom padding,
                        // border and margin above the box's bottom
                        let (a, d) = strut(fonts, &c);
                        let px = |l: &Len| match l { Len::Px(x) => *x, _ => 0.0 };
                        let below = if cc.display == "inline-block" { 0.0 } else { px(&cc.padding[2]) + cc.used_border()[2] + px(&cc.margin[2]) };
                        // a percentage width is of the block, not of this line part: the part takes it, the box fills
                        // the part (read from the style the child was made with, which this changes)
                        let mut width = auto();
                        let made = self.styled.get(ch).and_then(|s| s.as_ref()).map(|s| s.1.size.width).unwrap_or_else(|| k.built_style(id).size.width);
                        if let Some(p) = pct_of(made) { width = percent(p); let mut cs = k.built_style(id).clone(); cs.size.width = percent(1.0); k.put_style(id, cs); }
                        let line = new_parent(&mut k.t, Style { display: Display::Flex, flex_direction: FlexDirection::Column, justify_content: JustifyContent::FLEX_END, align_items: AlignItems::FLEX_START, size: Size { width, height: auto() },
                            padding: Rect { top: LengthPercentage::length(0.0), left: LengthPercentage::length(0.0), right: LengthPercentage::length(0.0), bottom: LengthPercentage::length((d - below).max(0.0) as f32) },
                            min_size: Size { width: auto(), height: length((a + d.max(below)) as f32) }, ..Style::default() }, &[id]);
                        extras.push(line); kids.push((line, true));
                    }
                    else { if !inl { any_block = true; } kids.push((id, inl)); }
                }
                _ => {}
            }
        }
        if let Some(i) = gen_at(self, true) { if let Some(id) = self.gen_leaf(k, i, old_gens[1]) { gens[1] = Some(id); let inl = inline_level(&self.generated[i].3); if !inl { any_block = true; } kids.push((id, inl)); } }
        let (mut st, calcs) = match self.styled.get(n) {
            Some(Some((c0, st0, k0))) if *c0 == c => (st0.clone(), k0.clone()),
            _ => { let r = self.taffy_style(&c); if self.styled.len() <= n { self.styled.resize(self.nodes.len().max(n + 1), None); } self.styled[n] = Some((c.clone(), r.0.clone(), r.1.clone())); r }
        };
        if self.nodes[n].svg { svg_size(&self.nodes[n], &mut st); }
        let st_box = if orth { Some(st.clone()) } else { None };
        if mode != 0 { style_to_logical(&mut st, mode); }
        // inline formatting, approximated: an all-inline block lays its children out in a wrapping row; mixed
        // content puts each inline run in an anonymous wrapping row
        let ids: Vec<NodeId> = if matches!(st.display, Display::Block) && !kids.is_empty() && !any_block {
            st.display = Display::Flex; st.flex_direction = FlexDirection::Row; st.flex_wrap = if c.white_space == "nowrap" { FlexWrap::NoWrap } else { FlexWrap::Wrap };
            // the line's pieces sit on one baseline
            st.align_items = AlignItems::BASELINE;
            st.justify_content = match c.text_align.as_str() { "center" => JustifyContent::CENTER, "right" | "end" => JustifyContent::FLEX_END, _ => JustifyContent::FLEX_START };
            // a text run may shrink (and wrap) in the row; text that may not wrap (nowrap, pre) keeps its width
            let text_shrink = if matches!(c.white_space.as_str(), "nowrap" | "pre") { 0.0 } else { 1.0 };
            for (id, _) in &kids { if self_is_text(&k.t, *id) { let mut s0 = k.built_style(*id).clone(); if s0.flex_shrink != text_shrink { s0.flex_shrink = text_shrink; k.put_style(*id, s0); } } }
            kids.iter().map(|k0| k0.0).collect()
        } else if matches!(st.display, Display::Block) && kids.iter().any(|k0| k0.1) {
            let mut out = vec![]; let mut run = vec![];
            let anon = |t: &mut TaffyTree<Leaf>, run: &mut Vec<NodeId>, extras: &mut Vec<NodeId>| { let id = new_parent(t, Style { display: Display::Flex, flex_wrap: FlexWrap::Wrap, align_items: AlignItems::FLEX_START, ..Style::default() }, run); run.clear(); extras.push(id); id };
            for (id, inl) in kids { if inl { run.push(id); } else { if !run.is_empty() { out.push(anon(&mut k.t, &mut run, &mut extras)); } out.push(id); } }
            if !run.is_empty() { out.push(anon(&mut k.t, &mut run, &mut extras)); }
            out
        } else { kids.iter().map(|k0| k0.0).collect() };
        // a text field with nothing laid out in it is a leaf that measures its own content
        let control = ids.is_empty() && is_text_control(&self.nodes[n]);
        // (children leave the node that held them before another takes them: taffy's set_children unparents the old)
        let (id, inner) = match st_box {
            Some(mut outer) => {
                // the box itself is a leaf in its parent's flow, as big as its tree measures; the tree's root has the
                // box's layout (flex, grid ...) with none of its edges or sizes
                if let Some(id) = old_id { if old_inner.is_none() { k.put_children(id, &[]); } }
                let mut root = st.clone();
                root.margin = Rect { left: LengthPercentageAuto::length(0.0), right: LengthPercentageAuto::length(0.0), top: LengthPercentageAuto::length(0.0), bottom: LengthPercentageAuto::length(0.0) };
                root.padding = Rect { left: LengthPercentage::length(0.0), right: LengthPercentage::length(0.0), top: LengthPercentage::length(0.0), bottom: LengthPercentage::length(0.0) };
                root.border = root.padding.clone();
                root.inset = Rect { left: LengthPercentageAuto::auto(), right: LengthPercentageAuto::auto(), top: LengthPercentageAuto::auto(), bottom: LengthPercentageAuto::auto() };
                root.min_size = Size { width: LengthPercentageAuto::auto(), height: LengthPercentageAuto::auto() }; root.max_size = root.min_size;
                root.size = Size { width: Dimension::auto(), height: Dimension::auto() };
                root.position = Position::Relative; root.flex_grow = 0.0; root.flex_shrink = 1.0; root.flex_basis = Dimension::auto();
                let inner = match old_inner { Some(r) => { k.put_style(r, root); k.put_children(r, &ids); r } None => new_parent(&mut k.t, root, &ids) };
                outer.display = Display::Block;
                let id = match old_id { Some(id) => { k.put_style(id, outer); id } None => k.t.new_leaf(outer).unwrap() };
                if !matches!(k.t.get_node_context(id), Some(Leaf::Vertical(_))) { let _ = k.t.set_node_context(id, Some(Leaf::Vertical(n))); }
                (id, Some(inner))
            }
            None => {
                if let Some(r) = old_inner { k.put_children(r, &[]); k.drop_node(r); }
                let id = match old_id { Some(id) => { k.put_style(id, st); k.put_children(id, &ids); id } None => new_parent(&mut k.t, st, &ids) };
                let want = if control { Some(Leaf::Control(n)) } else { None };
                let has = matches!(k.t.get_node_context(id), Some(Leaf::Control(_)) | Some(Leaf::Vertical(_)));
                if control != has || matches!(k.t.get_node_context(id), Some(Leaf::Vertical(_))) { let _ = k.t.set_node_context(id, want); }
                (id, None)
            }
        };
        // what it no longer has: its old wrappers and marks, leaves of texts gone, element children laid out no more here
        for x in old_extras { k.drop_node(x); }
        for (ch, x) in old_texts { if !texts.iter().any(|t0| t0.0 == ch) { k.drop_node(x); } }
        for (i, x) in old_gens.iter().enumerate() { if let Some(x) = x { if gens[i] != Some(*x) { k.drop_node(*x); } } }
        for ch in old_kids { if !el_kids.contains(&ch) { k.gone.push(ch); } }
        if calcs.is_empty() { k.calc_els.remove(&n); } else { k.calc_els.insert(n); }
        if line_parts.is_empty() { k.line_parts.remove(&n); } else { k.line_parts.insert(n, line_parts); }
        k.map[n] = Some(id);
        k.recs[n] = Some(Rec { id, flow: ids, extras, texts, gens, kids: el_kids, calc: if calcs.is_empty() { None } else { Some((calcs, c.font_size, c.root_font_size)) }, stamp: k.stamp, inner });
        Some(id)
    }
    /// which collapsible spaces at text nodes' ends stay (space_marks): for each block container, its inline content in
    /// order (through inline elements; an atomic inline is content with no spaces), one space between words across node
    /// boundaries, none at the block's start, none left hanging at its end
    fn inline_spaces(&self) -> Vec<u8> {
        let mut marks = vec![0u8; self.nodes.len()];
        let ws_end = |t: &str| t.ends_with(|ch: char| ch.is_ascii_whitespace());
        let ws_start = |t: &str| t.starts_with(|ch: char| ch.is_ascii_whitespace());
        for b in 0..self.nodes.len() {
            if self.nodes[b].kind != Kind::Element { continue; }
            let Some(c) = self.computed[b].as_ref() else { continue };
            if c.display == "none" || c.display == "inline" || c.display == "contents" || c.white_space.starts_with("pre") { continue; }
            // (text, or None for an atomic inline / a box that ends the run), in order
            let mut seq: Vec<Option<usize>> = vec![];
            let mut stack: Vec<usize> = self.nodes[b].children.iter().rev().copied().collect();
            while let Some(k) = stack.pop() {
                match self.nodes[k].kind {
                    Kind::Text => seq.push(Some(k)),
                    Kind::Element => match self.computed[k].as_ref() {
                        Some(cc) if cc.display == "none" => {}
                        Some(cc) if (cc.display == "inline" || cc.display == "contents") && !cc.white_space.starts_with("pre") && !matches!(cc.position.as_str(), "absolute" | "fixed") => stack.extend(self.nodes[k].children.iter().rev().copied()),
                        Some(cc) if matches!(cc.position.as_str(), "absolute" | "fixed") => {}
                        // an atomic inline is content on the line; a block-level box ends the line (Some(usize::MAX))
                        Some(cc) if inline_level(cc) => seq.push(None),
                        _ => seq.push(Some(usize::MAX)),
                    },
                    _ => {}
                }
            }
            if !seq.iter().any(|x| x.is_some_and(|t| t != usize::MAX)) { continue; }
            let mut prev_space = true; // the block's start: a space there goes
            let mut last_kept: Option<usize> = None;
            for x in seq {
                let Some(t) = x else { prev_space = false; last_kept = None; continue };
                if t == usize::MAX {
                    // a line ends here: a space left at its end goes, and the next line starts fresh
                    if let Some(k) = last_kept.take() { if marks[k] & 2 != 0 { marks[k] &= !2; } else { marks[k] &= !1; } }
                    prev_space = true; continue;
                }
                let text = &self.nodes[t].text;
                let words = text.split_ascii_whitespace().next().is_some();
                let mut m = 0u8;
                if !words {
                    if !text.is_empty() && !prev_space { m = 1; prev_space = true; last_kept = Some(t); }
                } else {
                    if ws_start(text) && !prev_space { m |= 1; }
                    if ws_end(text) { m |= 2; prev_space = true; last_kept = Some(t); } else { prev_space = false; last_kept = None; }
                }
                marks[t] = m;
            }
            // a space left at the block's end goes
            if let Some(t) = last_kept { if marks[t] & 2 != 0 { marks[t] &= !2; } else { marks[t] &= !1; } }
        }
        marks
    }
    /// whether a box holds lines (in-flow text, or a text control), which give it a baseline of its own
    fn has_line_boxes(&self, n: usize) -> bool {
        let c = match &self.computed[n] { Some(c) => c, None => return false };
        if c.display == "none" || c.position == "absolute" || c.position == "fixed" { return false; }
        if other(c, "overflow").is_some_and(|o| o != "visible") && c.display == "inline-block" { return false; }
        if matches!(self.nodes[n].tag.as_str(), "input" | "textarea" | "select") { return true; } // a text control has its inner line (a button only the lines of its content)
        self.nodes[n].children.iter().any(|&k| match self.nodes[k].kind {
            Kind::Text => !self.nodes[k].text.trim_matches(|ch: char| ch.is_ascii_whitespace()).is_empty(),
            Kind::Element => self.has_line_boxes(k),
            _ => false,
        })
    }
    /// generated box i's leaf, reusing `old` (its style and content set where they changed)
    fn gen_leaf(&mut self, k: &mut KeptTree, i: usize, old: Option<NodeId>) -> Option<NodeId> {
        let c = self.generated[i].3.clone();
        if c.display == "none" { return None; }
        let (mut st, _) = self.taffy_style(&c);
        let mode = vmode(&c); if mode != 0 { style_to_logical(&mut st, mode); }
        let text = self.generated[i].4.clone();
        match old {
            Some(id) => {
                k.put_style(id, st);
                let same = matches!(k.t.get_node_context(id), Some(Leaf::Generated(t0, c0)) if *t0 == text && same_layout(c0, &c));
                if !same { k.t.set_node_context(id, Some(Leaf::Generated(text, c))).unwrap(); }
                Some(id)
            }
            None => Some(k.t.new_leaf_with_context(st, Leaf::Generated(text, c)).unwrap()),
        }
    }
    /// the size percentages of n's insets and size resolve against: its containing block's padding box (the
    /// viewport when none), or its parent's content box when it is in flow, as last laid out
    pub fn cb_size(&self, n: usize) -> (f64, f64) {
        let out = self.computed.get(n).and_then(|c| c.as_ref()).is_some_and(|c| c.position == "absolute" || c.position == "fixed");
        let cb = if out { if self.computed[n].as_ref().is_some_and(|c| c.position == "fixed") { usize::MAX } else { self.containing_block(n) } } else { self.nodes[n].parent.unwrap_or(usize::MAX) };
        match self.boxes.get(cb).copied().flatten() {
            Some(b) => { let (w, h) = (b.border[2] - b.borders[1] - b.borders[3], b.border[3] - b.borders[0] - b.borders[2]); if out { (w, h) } else { (w - b.padding[1] - b.padding[3], h - b.padding[0] - b.padding[2]) } }
            None => (self.media.width, self.media.height),
        }
    }
    fn containing_block(&self, n: usize) -> usize {
        let mut x = self.nodes[n].parent;
        while let Some(k) = x {
            if let Some(c) = &self.computed[k] { if c.position != "static" || other(c, "transform").map_or(false, |v| v != "none") { return k; } }
            x = self.nodes[k].parent;
        }
        usize::MAX
    }

    /// the taffy style for a computed one, and the calc() lengths in it (field, expression) to resolve after a pass
    fn taffy_style(&mut self, c: &Computed) -> (Style, Vec<(&'static str, String)>) {
        let mut calcs: Vec<(&'static str, String)> = vec![];
        let fields = [("top", &c.inset[0]), ("right", &c.inset[1]), ("bottom", &c.inset[2]), ("left", &c.inset[3]), ("margin-top", &c.margin[0]), ("margin-right", &c.margin[1]), ("margin-bottom", &c.margin[2]), ("margin-left", &c.margin[3]),
            ("width", &c.width), ("height", &c.height), ("min-width", &c.min_width), ("min-height", &c.min_height), ("max-width", &c.max_width), ("max-height", &c.max_height), ("flex-basis", &c.flex_basis),
            ("padding-top", &c.padding[0]), ("padding-right", &c.padding[1]), ("padding-bottom", &c.padding[2]), ("padding-left", &c.padding[3])];
        for (f, l) in fields { if let Len::Calc(t) = l { if c.position != "static" || !matches!(f, "top" | "right" | "bottom" | "left") { calcs.push((f, t.clone())); } } }
        let mut calc = 0;
        let mut lpa = |l: &Len| -> LengthPercentageAuto { match l { Len::Px(x) => LengthPercentageAuto::length(*x as f32), Len::Pct(p) => LengthPercentageAuto::percent(*p as f32 / 100.0), Len::Calc(_) => { calc += 1; LengthPercentageAuto::auto() } _ => LengthPercentageAuto::auto() } };
        let inset = Rect { top: lpa(&c.inset[0]), right: lpa(&c.inset[1]), bottom: lpa(&c.inset[2]), left: lpa(&c.inset[3]) };
        let margin = Rect { top: lpa(&c.margin[0]), right: lpa(&c.margin[1]), bottom: lpa(&c.margin[2]), left: lpa(&c.margin[3]) };
        let min_size = Size { width: lpa(&c.min_width), height: lpa(&c.min_height) };
        let max_size = Size { width: lpa(&c.max_width), height: lpa(&c.max_height) };
        let dim = |l: &Len, calc: &mut usize| -> Dimension { match l { Len::Px(x) => Dimension::length(*x as f32), Len::Pct(p) => Dimension::percent(*p as f32 / 100.0), Len::Calc(_) => { *calc += 1; Dimension::auto() } _ => Dimension::auto() } };
        let lp = |l: &Len| -> LengthPercentage { match l { Len::Px(x) => LengthPercentage::length(*x as f32), Len::Pct(p) => LengthPercentage::percent(*p as f32 / 100.0), _ => LengthPercentage::length(0.0) } };
        let mut calc2 = 0;
        let size = Size { width: dim(&c.width, &mut calc2), height: dim(&c.height, &mut calc2) };
        let flex_basis = dim(&c.flex_basis, &mut calc2);
        let b = c.used_border();
        let gap = |l: &Len| match l { Len::Normal => LengthPercentage::length(0.0), x => lp(x) };
        let ov = |v: &str| match v { "hidden" => Overflow::Hidden, "clip" => Overflow::Clip, "scroll" | "auto" | "overlay" => Overflow::Scroll, _ => Overflow::Visible };
        self.counts.calc += calc + calc2;
        let _ = (calc, calc2);
        let mut st = Style {
            display: match c.display.as_str() { "none" => Display::None, "flex" | "inline-flex" => Display::Flex, "grid" | "inline-grid" => Display::Grid, _ => Display::Block },
            position: if c.position == "absolute" || c.position == "fixed" { Position::Absolute } else { Position::Relative },
            box_sizing: if other(c, "box-sizing").as_deref() == Some("border-box") { BoxSizing::BorderBox } else { BoxSizing::ContentBox },
            inset: if c.position == "static" || c.position == "sticky" { Rect { top: LengthPercentageAuto::auto(), right: LengthPercentageAuto::auto(), bottom: LengthPercentageAuto::auto(), left: LengthPercentageAuto::auto() } } else { inset },
            size, min_size, max_size, margin,
            padding: Rect { top: lp(&c.padding[0]), right: lp(&c.padding[1]), bottom: lp(&c.padding[2]), left: lp(&c.padding[3]) },
            border: Rect { top: LengthPercentage::length(b[0] as f32), right: LengthPercentage::length(b[1] as f32), bottom: LengthPercentage::length(b[2] as f32), left: LengthPercentage::length(b[3] as f32) },
            flex_direction: match c.flex_direction.as_str() { "column" => FlexDirection::Column, "row-reverse" => FlexDirection::RowReverse, "column-reverse" => FlexDirection::ColumnReverse, _ => FlexDirection::Row },
            flex_wrap: match c.flex_wrap.as_str() { "wrap" => FlexWrap::Wrap, "wrap-reverse" => FlexWrap::WrapReverse, _ => FlexWrap::NoWrap },
            flex_grow: c.flex_grow as f32, flex_shrink: c.flex_shrink as f32, flex_basis,
            align_items: align_items(&c.align_items).unwrap_or(AlignItems::NORMAL), align_self: align_items(&c.align_self),
            justify_content: justify(&c.justify_content).unwrap_or(JustifyContent::NORMAL),
            // how a multi-line flex container's lines (and a grid's tracks) share its cross size
            align_content: other(c, "align-content").and_then(|v| justify(v.trim())).unwrap_or(AlignContent::NORMAL),
            gap: Size { width: gap(&c.column_gap), height: gap(&c.row_gap) },
            overflow: Point { x: ov(&c.overflow_x), y: ov(&c.overflow_y) },
            scrollbar_width: 0.0,
            ..Style::default()
        };
        grid_templates(c, &mut st);
        (st, calcs)
    }

    /// the element drawn on top at (x, y): the last in paint order whose border box holds the point, inside its clip,
    /// not pointer-events: none or visibility: hidden
    pub fn element_from_point(&mut self, x: f64, y: f64, fonts: &dyn Fonts) -> Option<usize> { self.elements_from_point(x, y, fonts).into_iter().next() }
    /// every element at the point, topmost first (document.elementsFromPoint)
    pub fn elements_from_point(&mut self, x: f64, y: f64, fonts: &dyn Fonts) -> Vec<usize> {
        self.layout(fonts);
        let mut out: Vec<usize> = self.paint_order().into_iter().filter(|n| {
            let (Some(b), Some(c)) = (self.boxes[*n], self.computed[*n].as_ref()) else { return false };
            let inside = |r: [f64; 4]| x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3];
            inside(b.border) && b.clip.map_or(true, inside) && c.visibility != "hidden" && other(c, "pointer-events").as_deref() != Some("none")
        }).collect();
        out.reverse();
        out
    }
    /// elements in the order they are painted (CSS 2 appendix E, simplified to boxes): each stacking context paints
    /// its negative layers, then its in-flow descendants in tree order, then its positioned descendants and child
    /// contexts by z-index (auto and 0 in tree order). A positioned box with z-index auto paints as a layer of its own
    /// but is no context: a descendant with a z-index joins the nearest real context (a floating window above a
    /// drop overlay deep in another group, as in a browser)
    pub fn paint_order(&self) -> Vec<usize> {
        let mut out = vec![];
        let mut tick = 0usize;
        if let Some(h) = self.document_element() { out = self.paint_context(h, &mut tick); }
        out
    }
    /// whether an element starts a stacking context of its own
    fn makes_context(&self, c: &Computed) -> bool {
        (c.position != "static" && c.z_index.is_some()) || c.opacity < 1.0
            || other(c, "transform").is_some_and(|t| t != "none") || other(c, "isolation").as_deref() == Some("isolate")
            || other(c, "will-change").is_some_and(|w| w.contains("transform") || w.contains("opacity"))
            || matches!(c.position.as_str(), "fixed" | "sticky")
    }
    fn paint_context(&self, n: usize, tick: &mut usize) -> Vec<usize> {
        let mut layers: Vec<(i64, usize, Vec<usize>)> = vec![];
        let mut out = vec![n];
        let mut auto: Vec<(i64, usize, Vec<usize>)> = vec![];
        self.paint_walk(n, &mut layers, &mut auto, &mut out, tick);
        layers.extend(auto);
        layers.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut done = vec![];
        for (z, _, sub) in &layers { if *z < 0 { done.extend(sub.iter().copied()); } }
        let mut all: Vec<usize> = vec![out[0]];
        all.extend(done);
        all.extend(out.into_iter().skip(1));
        for (z, _, sub) in &layers { if *z >= 0 { all.extend(sub.iter().copied()); } }
        all
    }
    /// n's descendants within one context: in-flow ones into `flow`, positioned z-auto ones as `auto` layers (their
    /// own descendants with z-indexes still go to `contexts`), child contexts into `contexts`
    fn paint_walk(&self, n: usize, contexts: &mut Vec<(i64, usize, Vec<usize>)>, auto: &mut Vec<(i64, usize, Vec<usize>)>, flow: &mut Vec<usize>, tick: &mut usize) {
        for ch in self.flat_children(n) {
            if self.nodes[ch].kind != Kind::Element { continue; }
            let Some(cc) = &self.computed[ch] else { continue };
            if cc.display == "none" { continue; }
            *tick += 1;
            let order = *tick;
            if self.makes_context(cc) {
                let sub = self.paint_context(ch, tick);
                contexts.push((cc.z_index.unwrap_or(0), order, sub));
            } else if cc.position != "static" {
                // painted as if a context, but its z-indexed descendants join ours
                let mut inner_auto = vec![];
                let mut sub = vec![ch];
                self.paint_walk(ch, contexts, &mut inner_auto, &mut sub, tick);
                inner_auto.sort_by(|a, b| a.1.cmp(&b.1));
                for (_, _, x) in inner_auto { sub.extend(x); }
                auto.push((0, order, sub));
            } else {
                flow.push(ch);
                self.paint_walk(ch, contexts, auto, flow, tick);
            }
        }
    }
}

/// what a taffy leaf measures
/// what a taffy leaf measures: a text node, ::before/::after text, or a form control's own content (a text field's
/// inner editor)
/// a hash map keyed by small integers (node ids, element indexes) with a multiply-rotate hash (rustc's Fx): the
/// layout pass's maps are looked up for every box, and SipHash's defence against chosen keys buys nothing here
type FxMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<FxHasher>>;
#[derive(Default)]
struct FxHasher(u64);
impl std::hash::Hasher for FxHasher {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, bytes: &[u8]) { for b in bytes { self.write_u64(*b as u64); } }
    fn write_u64(&mut self, x: u64) { self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95); }
    fn write_usize(&mut self, x: usize) { self.write_u64(x as u64); }
    fn write_u32(&mut self, x: u32) { self.write_u64(x as u64); }
}
enum Leaf { Text(usize), Generated(String, Computed), Control(usize), Vertical(usize) }
/// a box's writing mode: 0 horizontal, 1 vertical with lines stacked right to left (vertical-rl), 2 left to right
/// (vertical-lr)
pub fn vmode(c: &Computed) -> u8 {
    match c.other.iter().rev().find(|(k, _)| k == "writing-mode").map(|x| x.1.as_str()) { Some("vertical-rl" | "sideways-rl" | "tb-rl" | "tb") => 1, Some("vertical-lr" | "sideways-lr") => 2, _ => 0 }
}
/// a physical box rect in a vertical box's logical axes (taffy's x is the inline axis, top to bottom; its y the block
/// axis, from the right in vertical-rl)
fn to_logical<T: Clone>(r: &Rect<T>, mode: u8) -> Rect<T> {
    Rect { left: r.top.clone(), right: r.bottom.clone(), top: if mode == 1 { r.right.clone() } else { r.left.clone() }, bottom: if mode == 1 { r.left.clone() } else { r.right.clone() } }
}
fn to_physical<T: Clone>(r: &Rect<T>, mode: u8) -> Rect<T> {
    Rect { top: r.left.clone(), bottom: r.right.clone(), right: if mode == 1 { r.top.clone() } else { r.bottom.clone() }, left: if mode == 1 { r.bottom.clone() } else { r.top.clone() } }
}
/// a box's style in its vertical writing mode's logical axes (CSS Writing Modes 4: flex and grid directions, gaps and
/// alignment are flow-relative already; sizes, margins, padding, borders and insets are physical)
fn style_to_logical(st: &mut Style, mode: u8) {
    std::mem::swap(&mut st.size.width, &mut st.size.height);
    std::mem::swap(&mut st.min_size.width, &mut st.min_size.height);
    std::mem::swap(&mut st.max_size.width, &mut st.max_size.height);
    st.margin = to_logical(&st.margin, mode); st.padding = to_logical(&st.padding, mode); st.border = to_logical(&st.border, mode); st.inset = to_logical(&st.inset, mode);
    std::mem::swap(&mut st.overflow.x, &mut st.overflow.y);
    st.aspect_ratio = st.aspect_ratio.map(|a| if a != 0.0 { 1.0 / a } else { a });
}
/// a calc() field's name in a vertical box's logical axes
fn calc_field_logical(f: &'static str, mode: u8) -> &'static str {
    match f {
        "width" => "height", "height" => "width", "min-width" => "min-height", "min-height" => "min-width", "max-width" => "max-height", "max-height" => "max-width",
        "top" => "left", "bottom" => "right", "right" => if mode == 1 { "top" } else { "bottom" }, "left" => if mode == 1 { "bottom" } else { "top" },
        "margin-top" => "margin-left", "margin-bottom" => "margin-right", "margin-right" => if mode == 1 { "margin-top" } else { "margin-bottom" }, "margin-left" => if mode == 1 { "margin-bottom" } else { "margin-top" },
        "padding-top" => "padding-left", "padding-bottom" => "padding-right", "padding-right" => if mode == 1 { "padding-top" } else { "padding-bottom" }, "padding-left" => if mode == 1 { "padding-bottom" } else { "padding-top" },
        x => x,
    }
}
/// a leaf's content size: text (measured in its line direction), generated text, a control, or an orthogonal flow
/// root (as its own tree last measured)
/// a text leaf's first baseline (its parent's strut: half the leading, then the ascent), so a line's pieces line up by
/// their baselines as inline boxes do (CSS 2 10.8), not by their tops
fn with_baseline(mut out: taffy::LayoutOutput, nodes: &[Node], computed: &[Option<Computed>], fonts: &dyn Fonts, ctx: Option<&Leaf>) -> taffy::LayoutOutput {
    let s = match ctx {
        Some(Leaf::Text(n)) => nodes[*n].parent.and_then(|p| computed[p].as_ref()),
        Some(Leaf::Generated(t, s)) if !t.is_empty() => Some(s),
        _ => None,
    };
    if let Some(s) = s { let (a, d) = strut(fonts, s); out.baselines.first = Some(a as f32); out.baselines.last = Some((out.size.height as f64 - d).max(0.0) as f32); }
    out
}
fn leaf_size(nodes: &[Node], computed: &[Option<Computed>], marks: &[u8], fonts: &dyn Fonts, vsizes: &std::collections::HashMap<usize, (f32, f32)>, known: Size<Option<f32>>, avail: Size<AvailableSpace>, ctx: Option<&Leaf>) -> Size<f32> {
    if let (Some(w), Some(h)) = (known.width, known.height) { return Size { width: w, height: h }; }
    match ctx {
        Some(Leaf::Text(n)) => {
            let parent = nodes[*n].parent.and_then(|p| computed[p].as_ref());
            let Some(s) = parent else { return Size::ZERO };
            let text = transformed(&collapse_marked(&nodes[*n].text, &s.white_space, marks.get(*n).copied().unwrap_or(0)), &s.text_transform);
            let max = known.width.map(|w| w as f64).or(match avail.width { AvailableSpace::Definite(w) => Some(w as f64), AvailableSpace::MinContent => Some(0.0), _ => None });
            let nowrap = s.white_space == "nowrap" || s.white_space == "pre";
            let (w, h) = fonts.measure(&text, s, if nowrap { None } else { max });
            // a line is as tall as the line-height when one is set
            let h = match s.line_height_px() { Some(lh) => { let one = fonts.measure(&text, s, None).1.max(1.0); (h / one).round().max(1.0) * lh } None => h };
            Size { width: known.width.unwrap_or(w as f32), height: known.height.unwrap_or(h as f32) }
        }
        Some(Leaf::Generated(text, s)) => { let (w, h) = if text.is_empty() { (0.0, 0.0) } else { fonts.measure(text, s, None) }; Size { width: known.width.unwrap_or(w as f32), height: known.height.unwrap_or(h as f32) } }
        Some(Leaf::Control(n)) => {
            let Some(c) = computed[*n].as_ref() else { return Size::ZERO };
            let (w, h) = control_size(nodes, *n, c, fonts);
            // (a control in vertical writing is laid out in its logical axes)
            let (w, h) = if vmode(c) != 0 { (h, w) } else { (w, h) };
            Size { width: known.width.unwrap_or(w as f32), height: known.height.unwrap_or(h as f32) }
        }
        Some(Leaf::Vertical(n)) => { let (w, h) = vsizes.get(n).copied().unwrap_or((0.0, 0.0)); Size { width: known.width.unwrap_or(w), height: known.height.unwrap_or(h) } }
        None => Size::ZERO,
    }
}
/// a part around a line box's atomic inline takes its percentage width (of the block, not of the part) and the box
/// fills the part
fn line_part_width(k: &mut KeptTree, id: NodeId, width: &Len) -> Dimension {
    let Len::Pct(p) = width else { return auto() };
    let mut cs = k.built_style(id).clone();
    cs.size.width = percent(1.0); k.put_style(id, cs);
    percent(*p as f32 / 100.0)
}
fn self_is_text(t: &TaffyTree<Leaf>, id: NodeId) -> bool { matches!(t.get_node_context(id), Some(Leaf::Text(_))) }
/// a text field's content size when its width or height is auto (HTML rendering 15.5.15, as Blink sizes it): `size`
/// characters (default 20; a textarea's cols, default 20) of the font's average width rounded, plus the widest
/// character (rounded up) less that; one line high (a textarea: rows, default 2)
fn control_size(nodes: &[Node], n: usize, c: &Computed, fonts: &dyn Fonts) -> (f64, f64) {
    let node = &nodes[n];
    let attr = |k: &str| node.attrs.iter().find(|a| a.0 == k).and_then(|a| a.1.trim().parse::<f64>().ok()).filter(|v| *v > 0.0);
    if node.tag == "select" {
        // a select shows its chosen option: as wide as its widest option's text, one line high
        let w = option_texts(nodes, n).iter().map(|o| fonts.measure(o, c, None).0).fold(0.0, f64::max);
        return (w, c.line_height_px().unwrap_or_else(|| fonts.measure("x", c, None).1));
    }
    let textarea = node.tag == "textarea";
    let chars = if textarea { attr("cols").unwrap_or(20.0) } else { attr("size").unwrap_or(20.0) };
    let lines = if textarea { attr("rows").unwrap_or(2.0) } else { 1.0 };
    let (avg, max) = fonts.char_widths(c).unwrap_or((c.font_size * 0.5, c.font_size));
    let line = c.line_height_px().unwrap_or_else(|| fonts.measure("x", c, None).1);
    if textarea {
        // Blink: cols average characters, rounded up, and room for a scrollbar (15px, classic scrollbars) unless
        // its overflow can't scroll
        let scroll = match other(c, "overflow-y").or_else(|| other(c, "overflow")).as_deref() { Some("hidden" | "visible" | "clip") => 0.0, _ => 15.0 };
        return ((chars * avg).ceil() + scroll, line * lines);
    }
    let (avg, max) = (avg.round(), max.ceil());
    (chars * avg + (max - avg).max(0.0), line * lines)
}
/// a select's option labels (options in it or in its optgroups), whitespace collapsed
pub fn option_texts(nodes: &[Node], n: usize) -> Vec<String> {
    let mut out = vec![];
    for &k in &nodes[n].children {
        match nodes[k].tag.as_str() {
            "option" => out.push(nodes[k].children.iter().filter(|t| nodes[**t].kind == Kind::Text).map(|t| nodes[*t].text.as_str()).collect::<String>().split_ascii_whitespace().collect::<Vec<_>>().join(" ")),
            "optgroup" => out.extend(option_texts(nodes, k)),
            _ => {}
        }
    }
    out
}
/// a line's strut in a block's font: room above and below the baseline (ascent and descent, each with half the
/// leading)
fn strut(fonts: &dyn Fonts, c: &Computed) -> (f64, f64) {
    let (asc, desc) = fonts.ascent_descent(c);
    let lh = c.line_height_px().unwrap_or(asc + desc);
    // Blink gives the top the floor of half the leading, the bottom the rest
    let half = ((lh - (asc + desc)) / 2.0).floor();
    (asc + half, lh - asc - half)
}
/// a laid-out box's first baseline below its border box top: its first in-flow line of text (a text run's, a text
/// control's, a ::before/::after's), each on its own line's strut
fn first_baseline(t: &TaffyTree<Leaf>, id: NodeId, nodes: &[Node], computed: &[Option<Computed>], fonts: &dyn Fonts) -> Option<f64> {
    match t.get_node_context(id) {
        Some(Leaf::Text(n)) => return nodes[*n].parent.and_then(|p| computed[p].as_ref()).map(|s| strut(fonts, s).0),
        Some(Leaf::Generated(text, s)) => return (!text.is_empty()).then(|| strut(fonts, s).0),
        // an orthogonal flow root's lines run across this line: no baseline of its own here
        Some(Leaf::Vertical(_)) => return None,
        Some(Leaf::Control(n)) => {
            let s = computed[*n].as_ref()?; let l = t.layout(id).ok()?;
            let top = (l.border.top + l.padding.top) as f64;
            let inner = (l.size.height - l.border.top - l.border.bottom - l.padding.top - l.padding.bottom) as f64;
            let lh = s.line_height_px().unwrap_or_else(|| { let (a, d) = fonts.ascent_descent(s); a + d });
            let first = if nodes[*n].tag == "textarea" { 0.0 } else { ((inner - lh) / 2.0).floor() };
            return Some(top + first + strut(fonts, s).0);
        }
        None => {}
    }
    for ch in t.children(id).ok()? {
        if t.style(ch).ok()?.position == Position::Absolute { continue; }
        if let Some(b) = first_baseline(t, ch, nodes, computed, fonts) { return Some(t.layout(ch).ok()?.location.y as f64 + b); }
    }
    None
}
/// a percentage length's share, when it is one
fn pct_of(d: Dimension) -> Option<f32> { let raw = d.into_raw(); (raw.tag() == taffy::CompactLength::PERCENT_TAG).then(|| raw.value()) }
/// a box of a table's own (the table, its row groups, rows and cells)
fn is_table_box(d: &str) -> bool { matches!(d, "table" | "inline-table" | "table-row-group" | "table-header-group" | "table-footer-group" | "table-row" | "table-cell") }
/// an input that types text (its type is one of the text kinds, or unknown, which is text) or a textarea
pub fn types_text(node: &Node) -> bool {
    match node.tag.as_str() {
        "textarea" => true,
        "input" => matches!(node.attrs.iter().find(|a| a.0 == "type").map(|a| a.1.trim().to_ascii_lowercase()).as_deref().unwrap_or("text"),
            "text" | "search" | "url" | "tel" | "email" | "password" | "number" | "" ) || !matches!(node.attrs.iter().find(|a| a.0 == "type").map(|a| a.1.trim().to_ascii_lowercase()).as_deref(),
            Some("checkbox" | "radio" | "hidden" | "range" | "color" | "file" | "image" | "submit" | "reset" | "button" | "date" | "datetime-local" | "month" | "week" | "time")),
        _ => false,
    }
}
/// UTF-16 length of a text (the unit of DOM selection offsets)
pub fn u16_len(t: &str) -> usize { t.encode_utf16().count() }
/// the byte index in `t` of a UTF-16 offset (an offset inside a surrogate pair, or past the end, clamps)
pub fn u16_to_byte(t: &str, at: usize) -> usize {
    let mut u = 0;
    for (i, c) in t.char_indices() { if u >= at { return i; } u += c.len_utf16(); }
    t.len()
}
impl Page {
    /// a text control's default value: a textarea's text, else its value attribute (an input's without line breaks)
    pub fn field_default(&self, n: usize) -> String {
        if self.nodes[n].tag == "textarea" {
            // the textarea's child text, a leading line break dropped (as the HTML parser drops it)
            let t: String = self.nodes[n].children.iter().filter(|k| self.nodes[**k].kind == Kind::Text).map(|k| self.nodes[*k].text.as_str()).collect();
            return t.replace("\r\n", "\n").replace('\r', "\n");
        }
        self.sanitized(n, self.attr(n, "value").unwrap_or(""))
    }
    /// HTML's value sanitization for the control's type: an input's line breaks go (and an email's, url's spaces at the ends)
    pub fn sanitized(&self, n: usize, v: &str) -> String {
        if self.nodes[n].tag == "textarea" { return v.replace("\r\n", "\n").replace('\r', "\n"); }
        let v: String = v.chars().filter(|c| *c != '\n' && *c != '\r').collect();
        match self.attr(n, "type").map(|t| t.trim().to_ascii_lowercase()).as_deref() {
            Some("email" | "url") => v.trim_matches(|c: char| c.is_ascii_whitespace()).to_string(),
            Some("number") => if v.trim().parse::<f64>().is_ok_and(|x| x.is_finite()) || v.is_empty() { v } else { String::new() },
            _ => v,
        }
    }
    /// the value a text control shows and script reads (its dirty value, else its default)
    pub fn field_value(&self, n: usize) -> String {
        match self.fields.get(&n).and_then(|f| f.value.clone()) { Some(v) => v, None => self.field_default(n) }
    }
    /// a checkbox's or radio button's checkedness (its dirty value, else its checked attribute)
    pub fn field_checked(&self, n: usize) -> bool { self.fields.get(&n).and_then(|f| f.checked).unwrap_or_else(|| Tree::attr(self, n, "checked").is_some()) }
    /// set a checkbox's or radio button's checkedness (a radio button checked unchecks the others of its group)
    pub fn set_field_checked(&mut self, n: usize, on: bool) {
        if on && Tree::attr(self, n, "type").is_some_and(|t| t.eq_ignore_ascii_case("radio")) {
            for o in self.radio_group(n) { if o != n && self.field_checked(o) { self.fields.entry(o).or_default().checked = Some(false); self.restyle_at(o); } }
        }
        self.fields.entry(n).or_default().checked = Some(on);
        self.restyle_at(n);
    }
    /// the radio buttons in n's group: the same name, in the same form (or none) and tree
    pub fn radio_group(&self, n: usize) -> Vec<usize> {
        let Some(name) = Tree::attr(self, n, "name").filter(|x| !x.is_empty()).map(str::to_string) else { return vec![n] };
        let form_of = |x: usize| { let mut a = self.nodes[x].parent; while let Some(k) = a { if self.nodes[k].tag == "form" { return Some(k); } a = self.nodes[k].parent; } None };
        let (form, root) = (form_of(n), self.tree_root(n));
        let mut out = vec![];
        let mut st = vec![root];
        while let Some(k) = st.pop() {
            if self.nodes[k].kind == Kind::Element && self.nodes[k].tag == "input" && Tree::attr(self, k, "type").is_some_and(|t| t.eq_ignore_ascii_case("radio")) && Tree::attr(self, k, "name") == Some(name.as_str()) && form_of(k) == form { out.push(k); }
            st.extend(self.nodes[k].children.iter().copied());
        }
        out
    }
    /// set a text control's value (it becomes dirty); a changed value puts the cursor at its end, as the value setter does
    pub fn set_field_value(&mut self, n: usize, v: &str) {
        let v = self.sanitized(n, v);
        let old = self.field_value(n);
        if old.is_empty() != v.is_empty() && Tree::attr(self, n, "placeholder").is_some() { self.restyle_at(n); }
        let len = u16_len(&v);
        let f = self.fields.entry(n).or_default();
        if old != v { f.sel = (len, len); f.backward = false; f.composing = None; }
        f.value = Some(v);
    }
    /// a text control's selection (start, end, backward), held inside its value
    pub fn field_selection(&self, n: usize) -> (usize, usize, bool) {
        let len = u16_len(&self.field_value(n));
        match self.fields.get(&n) { Some(f) => (f.sel.0.min(len), f.sel.1.min(len), f.backward), None => (0, 0, false) }
    }
    /// select [start, end) in a text control (clamped to its value; an end before the start collapses to the end)
    pub fn set_field_selection(&mut self, n: usize, start: usize, end: usize, backward: bool) {
        let len = u16_len(&self.field_value(n));
        let end = end.min(len); let start = start.min(end);
        let f = self.fields.entry(n).or_default();
        f.sel = (start, end); f.backward = backward && start != end;
    }
}

/// a text field (an input that types text, or a textarea)
fn is_text_control(node: &Node) -> bool {
    match node.tag.as_str() {
        "textarea" | "select" => true,
        "input" => !matches!(node.attrs.iter().find(|a| a.0 == "type").map(|a| a.1.to_ascii_lowercase()).as_deref(), Some("checkbox" | "radio" | "hidden" | "range" | "color" | "file" | "image" | "submit" | "button" | "reset")),
        _ => false,
    }
}

/// the page as a query asked on one node sees it: `:scope` is that node (the DOM's scoping root); a query on the
/// document scopes to the root element, as a sheet does
struct Scoped<'a>(&'a Page, usize);
impl Tree for Scoped<'_> {
    fn parent(&self, n: usize) -> Option<usize> { Tree::parent(self.0, n) }
    fn element_children(&self, n: usize) -> Vec<usize> { Tree::element_children(self.0, n) }
    fn tag(&self, n: usize) -> &str { Tree::tag(self.0, n) }
    fn attr(&self, n: usize, name: &str) -> Option<&str> { Tree::attr(self.0, n, name) }
    fn state(&self, n: usize, state: &str) -> bool { Tree::state(self.0, n, state) }
    fn is_scope(&self, n: usize) -> bool { if self.0.nodes[self.1].kind == Kind::Element { n == self.1 } else { Tree::parent(self.0, n).is_none() } }
}
impl Tree for Page {
    fn parent(&self, n: usize) -> Option<usize> { self.nodes[n].parent.filter(|p| self.nodes[*p].kind == Kind::Element) }
    fn element_children(&self, n: usize) -> Vec<usize> { self.nodes[n].children.iter().copied().filter(|c| self.nodes[*c].kind == Kind::Element).collect() }
    fn tag(&self, n: usize) -> &str { &self.nodes[n].tag }
    fn attr(&self, n: usize, name: &str) -> Option<&str> { self.nodes[n].attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str()) }
    fn state(&self, n: usize, state: &str) -> bool {
        match state {
            "empty" => self.nodes[n].children.iter().all(|c| self.nodes[*c].kind == Kind::Comment || (self.nodes[*c].kind == Kind::Text && self.nodes[*c].text.is_empty())),
            "disabled" => Tree::attr(self, n, "disabled").is_some() || self.states.iter().any(|(k, s)| *k == n && s == state),
            "checked" => (match self.fields.get(&n).and_then(|f| f.checked) { Some(on) => on, None => Tree::attr(self, n, "checked").is_some() || (self.nodes[n].tag == "option" && Tree::attr(self, n, "selected").is_some()) }) || self.states.iter().any(|(k, s)| *k == n && s == state),
            "placeholder-shown" => matches!(self.nodes[n].tag.as_str(), "input" | "textarea") && Tree::attr(self, n, "placeholder").is_some() && types_text(&self.nodes[n]) && self.field_value(n).is_empty(),
            "enabled" => matches!(self.nodes[n].tag.as_str(), "input" | "button" | "select" | "textarea" | "option" | "optgroup" | "fieldset") && !Tree::state(self, n, "disabled"),
            "read-only" | "read-write" => { let rw = (types_text(&self.nodes[n]) && Tree::attr(self, n, "readonly").is_none() && !Tree::state(self, n, "disabled")) || Tree::attr(self, n, "contenteditable").is_some_and(|v| v != "false"); rw == (state == "read-write") }
            "focus-within" => self.states.iter().any(|(k, s)| s == "focus" && self.composed_contains(n, *k)),
            "hover" | "active" => self.states.iter().any(|(k, s)| s == state && self.composed_contains(n, *k)),
            _ => self.states.iter().any(|(k, s)| *k == n && s == state),
        }
    }
}

impl Page {
    /// an SVG's shapes get the box of their geometry (path d, rect, circle, line, polyline/polygon), in the svg's
    /// viewBox scaled to its box
    fn svg_boxes(&mut self) {
        let roots: Vec<usize> = (0..self.nodes.len()).filter(|n| self.nodes[*n].svg && self.nodes[*n].tag == "svg" && self.boxes[*n].is_some()).collect();
        for r in roots {
            let b = self.boxes[r].unwrap().border;
            let vb: Vec<f64> = Tree::attr(self, r, "viewBox").map(|v| v.split(|c: char| c == ',' || c.is_whitespace()).filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
            let (ox, oy, sx, sy) = if vb.len() == 4 && vb[2] > 0.0 && vb[3] > 0.0 { let k = (b[2] / vb[2]).min(b[3] / vb[3]); (b[0] + (b[2] - vb[2] * k) / 2.0 - vb[0] * k, b[1] + (b[3] - vb[3] * k) / 2.0 - vb[1] * k, k, k) } else { (b[0], b[1], 1.0, 1.0) };
            let mut stack = self.nodes[r].children.clone();
            while let Some(n) = stack.pop() {
                stack.extend(self.nodes[n].children.iter().copied());
                if self.nodes[n].kind != Kind::Element { continue; }
                if let Some([x0, y0, x1, y1]) = shape_bounds(self, n) { self.boxes[n] = Some(Boxes { border: [ox + x0 * sx, oy + y0 * sy, (x1 - x0) * sx, (y1 - y0) * sy], ..Boxes::default() }); }
            }
        }
    }
}

/// HTML character references in text or an attribute value (named ones a page commonly writes, and numeric ones)
pub fn decode_entities(t: &str) -> String {
    if !t.contains('&') { return t.to_string(); }
    let mut out = String::with_capacity(t.len());
    let mut rest = t;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let end = tail.find(';').filter(|e| *e <= 32);
        let decoded = end.and_then(|e| {
            let name = &tail[1..e];
            let c = if let Some(num) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) { u32::from_str_radix(num, 16).ok().and_then(char::from_u32) }
                else if let Some(num) = name.strip_prefix('#') { num.parse::<u32>().ok().and_then(char::from_u32) }
                else { Some(match name { "amp" => '&', "lt" => '<', "gt" => '>', "quot" => '"', "apos" => '\'', "nbsp" => '\u{a0}', "copy" => '\u{a9}', "reg" => '\u{ae}', "hellip" => '\u{2026}', "mdash" => '\u{2014}', "ndash" => '\u{2013}', "times" => '\u{d7}', "middot" => '\u{b7}', "laquo" => '\u{ab}', "raquo" => '\u{bb}', "rsquo" => '\u{2019}', "lsquo" => '\u{2018}', "rdquo" => '\u{201d}', "ldquo" => '\u{201c}', "bull" => '\u{2022}', "zwj" => '\u{200d}', "zwnj" => '\u{200c}', _ => return None }) };
            c.map(|c| (c, e + 1))
        });
        match decoded { Some((c, len)) => { out.push(c); rest = &tail[len..]; } None => { out.push('&'); rest = &tail[1..]; } }
    }
    out.push_str(rest);
    out
}
// ---- helpers --------------------------------------------------------------------------------------------------------
/// a property style.rs keeps as text (box-sizing, transform, pointer-events, cursor, content ...)
pub fn other(c: &Computed, p: &str) -> Option<String> { c.other.iter().rev().find(|(k, _)| k == p).map(|(_, v)| v.clone()) }
fn unquote(v: &str) -> String { let v = v.trim(); if (v.starts_with('"') && v.ends_with('"')) || (v.starts_with('\'') && v.ends_with('\'')) { v[1..v.len() - 1].to_string() } else if v.starts_with("url(") || v.starts_with("attr(") || v.starts_with("counter(") { String::new() } else { v.to_string() } }
fn inline_level(c: &Computed) -> bool { matches!(c.display.as_str(), "inline" | "inline-block" | "inline-flex" | "inline-grid" | "inline-table") }
fn default_display(tag: &str, svg: bool) -> Option<&'static str> {
    if svg { return Some(if tag == "svg" { "inline" } else { "block" }); }
    Some(match tag {
        "span" | "a" | "b" | "i" | "em" | "strong" | "code" | "small" | "label" | "abbr" | "kbd" | "mark" | "q" | "s" | "sub" | "sup" | "u" | "var" | "time" | "img" | "br" | "wbr" => "inline",
        "button" | "input" | "select" | "textarea" => "inline-block",
        "li" => "list-item",
        "table" => "table", "tr" => "table-row", "td" | "th" => "table-cell",
        _ => return None,
    })
}
/// text as text-transform shows it (measured as shown, so a line laid out is the line painted)
pub fn transformed(t: &str, tt: &str) -> String {
    match tt {
        "uppercase" => t.to_uppercase(), "lowercase" => t.to_lowercase(),
        "capitalize" => { let mut start = true; t.chars().map(|c| { let o = if start && c.is_alphabetic() { c.to_uppercase().next().unwrap_or(c) } else { c }; start = c.is_whitespace(); o }).collect() }
        _ => t.to_string(),
    }
}
/// white space as CSS collapses it: only spaces, tabs and line breaks (a thin or no-break space stays)
/// a text as a line shows it: collapsed (unless white-space keeps it), with the end spaces `mark` keeps (inline_spaces)
pub fn collapse_marked(t: &str, ws: &str, mark: u8) -> String {
    if ws.starts_with("pre") || ws == "break-spaces" { return t.to_string(); }
    let mid = collapse(t, ws);
    if mid.is_empty() { return if mark & 1 != 0 { " ".into() } else { String::new() }; }
    let mut out = String::with_capacity(mid.len() + 2);
    if mark & 1 != 0 { out.push(' '); }
    out.push_str(&mid);
    if mark & 2 != 0 { out.push(' '); }
    out
}
fn collapse(t: &str, ws: &str) -> String { if ws.starts_with("pre") { t.to_string() } else { t.split_ascii_whitespace().collect::<Vec<_>>().join(" ") } }
fn intersect(a: [f64; 4], b: [f64; 4]) -> [f64; 4] { let x = a[0].max(b[0]); let y = a[1].max(b[1]); let r = (a[0] + a[2]).min(b[0] + b[2]); let btm = (a[1] + a[3]).min(b[1] + b[3]); [x, y, (r - x).max(0.0), (btm - y).max(0.0)] }
fn align_items(v: &str) -> Option<AlignItems> {
    Some(match v { "flex-start" | "start" | "self-start" => AlignItems::FLEX_START, "flex-end" | "end" | "self-end" => AlignItems::FLEX_END, "center" => AlignItems::CENTER, "baseline" | "first baseline" => AlignItems::BASELINE, "stretch" => AlignItems::STRETCH, _ => return None })
}
fn justify(v: &str) -> Option<JustifyContent> {
    Some(match v { "flex-start" | "start" | "left" => JustifyContent::FLEX_START, "flex-end" | "end" | "right" => JustifyContent::FLEX_END, "center" => JustifyContent::CENTER, "space-between" => JustifyContent::SPACE_BETWEEN, "space-around" => JustifyContent::SPACE_AROUND, "space-evenly" => JustifyContent::SPACE_EVENLY, "stretch" => JustifyContent::STRETCH, _ => return None })
}
/// the translation a transform list adds to a box (translate, translateX/Y, translate3d, matrix's e/f); percentages
/// of the box's own size
pub fn translate_of(c: &Computed, w: f64, h: f64) -> (f64, f64) {
    let Some(t) = other(c, "transform") else { return (0.0, 0.0) };
    let mut out = (0.0, 0.0);
    let len = |v: &str, base: f64| -> f64 { let v = v.trim(); if let Some(p) = v.strip_suffix('%') { p.trim().parse::<f64>().unwrap_or(0.0) / 100.0 * base } else { style::length(v, c.font_size, c.root_font_size).and_then(|l| l.px()).unwrap_or(0.0) } };
    for f in style::words(&t) {
        let Some((name, args)) = f.split_once('(') else { continue };
        let args: Vec<&str> = args.trim_end_matches(')').split(',').collect();
        match name.trim().to_ascii_lowercase().as_str() {
            "translate" | "translate3d" => { out.0 += len(args[0], w); if let Some(y) = args.get(1) { out.1 += len(y, h); } }
            "translatex" => out.0 += len(args[0], w),
            "translatey" => out.1 += len(args[0], h),
            "matrix" if args.len() == 6 => { out.0 += args[4].trim().parse::<f64>().unwrap_or(0.0); out.1 += args[5].trim().parse::<f64>().unwrap_or(0.0); }
            _ => {}
        }
    }
    out
}

/// a 2D affine matrix [a, b, c, d, e, f]: x' = a x + c y + e, y' = b x + d y + f
pub type Affine = [f64; 6];
pub const IDENTITY: Affine = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
pub fn mul(p: Affine, q: Affine) -> Affine { [p[0] * q[0] + p[2] * q[1], p[1] * q[0] + p[3] * q[1], p[0] * q[2] + p[2] * q[3], p[1] * q[2] + p[3] * q[3], p[0] * q[4] + p[2] * q[5] + p[4], p[1] * q[4] + p[3] * q[5] + p[5]] }
pub fn translation(x: f64, y: f64) -> Affine { [1.0, 0.0, 0.0, 1.0, x, y] }
/// the bounding box of a rectangle after a matrix (the rectangle itself when the matrix is the identity)
pub fn map_rect(m: Affine, r: [f64; 4]) -> [f64; 4] {
    if m == IDENTITY { return r; }
    let pts = [(r[0], r[1]), (r[0] + r[2], r[1]), (r[0], r[1] + r[3]), (r[0] + r[2], r[1] + r[3])].map(|(x, y)| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]));
    let (x0, x1) = pts.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.0), b.max(p.0)));
    let (y0, y1) = pts.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
    [x0, y0, x1 - x0, y1 - y0]
}
fn angle(v: &str) -> f64 {
    let v = v.trim();
    let num = |s: &str| s.trim().parse::<f64>().unwrap_or(0.0);
    if let Some(d) = v.strip_suffix("deg") { num(d).to_radians() } else if let Some(t) = v.strip_suffix("turn") { num(t) * std::f64::consts::TAU }
    else if let Some(g) = v.strip_suffix("grad") { num(g) * std::f64::consts::PI / 200.0 } else if let Some(r) = v.strip_suffix("rad") { num(r) } else { num(v) }
}
/// a box's transform list as one matrix (CSS Transforms 1: functions apply left to right); percentages are of the
/// box's own size; None for none
pub fn transform_of(c: &Computed, w: f64, h: f64) -> Option<Affine> {
    let t = other(c, "transform")?;
    if t.trim() == "none" { return None; }
    let len = |v: &str, base: f64| -> f64 { let v = v.trim(); if let Some(p) = v.strip_suffix('%') { p.trim().parse::<f64>().unwrap_or(0.0) / 100.0 * base } else { style::length(v, c.font_size, c.root_font_size).and_then(|l| l.px()).unwrap_or(0.0) } };
    let num = |v: &str| -> f64 { let v = v.trim(); if let Some(p) = v.strip_suffix('%') { p.trim().parse::<f64>().unwrap_or(100.0) / 100.0 } else { v.parse::<f64>().unwrap_or(1.0) } };
    let mut m = IDENTITY;
    for f in style::words(&t) {
        let Some((name, args)) = f.split_once('(') else { continue };
        let args: Vec<&str> = args.trim_end_matches(')').split(',').map(str::trim).collect();
        let step: Affine = match name.trim().to_ascii_lowercase().as_str() {
            "translate" | "translate3d" => translation(len(args[0], w), args.get(1).map_or(0.0, |y| len(y, h))),
            "translatex" => translation(len(args[0], w), 0.0),
            "translatey" => translation(0.0, len(args[0], h)),
            "scale" | "scale3d" => { let sx = num(args[0]); let sy = args.get(1).map_or(sx, |y| num(y)); [sx, 0.0, 0.0, sy, 0.0, 0.0] }
            "scalex" => [num(args[0]), 0.0, 0.0, 1.0, 0.0, 0.0],
            "scaley" => [1.0, 0.0, 0.0, num(args[0]), 0.0, 0.0],
            "rotate" | "rotatez" => { let a = angle(args[0]); [a.cos(), a.sin(), -a.sin(), a.cos(), 0.0, 0.0] }
            "skew" => [1.0, angle(args.get(1).copied().unwrap_or("0")).tan(), angle(args[0]).tan(), 1.0, 0.0, 0.0],
            "skewx" => [1.0, 0.0, angle(args[0]).tan(), 1.0, 0.0, 0.0],
            "skewy" => [1.0, angle(args[0]).tan(), 0.0, 1.0, 0.0, 0.0],
            "matrix" if args.len() == 6 => { let v: Vec<f64> = args.iter().map(|a| a.parse::<f64>().unwrap_or(0.0)).collect(); [v[0], v[1], v[2], v[3], v[4], v[5]] }
            _ => IDENTITY,
        };
        m = mul(m, step);
    }
    (m != IDENTITY).then_some(m)
}
/// transform-origin as a point in the box (default its centre); keywords, lengths and percentages of the box
pub fn transform_origin(c: &Computed, w: f64, h: f64) -> (f64, f64) {
    let Some(v) = other(c, "transform-origin") else { return (w / 2.0, h / 2.0) };
    let words: Vec<String> = style::words(&v);
    let (mut x, mut y) = (None, None);
    let len = |v: &str, base: f64| -> f64 { if let Some(p) = v.strip_suffix('%') { p.parse::<f64>().unwrap_or(50.0) / 100.0 * base } else { style::length(v, c.font_size, c.root_font_size).and_then(|l| l.px()).unwrap_or(base / 2.0) } };
    for (i, word) in words.iter().take(2).enumerate() {
        match word.as_str() {
            "left" => x = Some(0.0), "right" => x = Some(w), "top" => y = Some(0.0), "bottom" => y = Some(h),
            "center" => { if i == 0 && x.is_none() { x = Some(w / 2.0) } else if y.is_none() { y = Some(h / 2.0) } else { x = Some(w / 2.0) } }
            other => { if i == 0 { x = Some(len(other, w)) } else { y = Some(len(other, h)) } }
        }
    }
    (x.unwrap_or(w / 2.0), y.unwrap_or(h / 2.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// a kept child that moves under a new anonymous wrapper (or a new element) leaves its old one; removing it and then
    /// its parent later frees each layout node once
    #[test]
    fn kept_children_moved_under_new_wrappers_are_freed_once() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        let par = p.create_element("div", false); p.append(body, par);
        let span = p.create_element("span", false); let tx = p.create_text("words"); p.append(span, tx); p.append(par, span);
        let block = p.create_element("div", false); p.append(par, block);
        p.layout(&PlainFonts);
        // a block before the span: the span's run gets a new wrapper, the old one goes
        let first = p.create_element("div", false); p.insert(par, first, Some(span)).unwrap();
        p.layout(&PlainFonts);
        // the span goes, then its parent: no layout node is freed twice or left listed in a freed parent
        p.detach(span); p.layout(&PlainFonts);
        let wrap = p.create_element("section", false); p.append(body, wrap);
        p.detach(par); p.append(wrap, par); p.layout(&PlainFonts);
        p.detach(wrap); p.layout(&PlainFonts);
        let again = p.create_element("div", false); p.append(body, again); p.layout(&PlainFonts);
        assert!(p.boxes_now(again).is_some());
    }
    /// a whole dock removed and built again, with its style element, several times in one page (a library's reset); by
    /// hand with AO_PAGE_BENCH as page_bench
    #[test]
    #[ignore]
    fn rebuild_cycles() {
        let Ok(dir) = std::env::var("AO_PAGE_BENCH") else { return };
        let body_html = std::fs::read_to_string(format!("{dir}/body.html")).unwrap();
        let css = std::fs::read_to_string(format!("{dir}/sheet.css")).unwrap();
        let mut p = Page::new(1200.0, 800.0);
        for round in 0..4 {
            let body = p.body().unwrap();
            for c in p.nodes[body].children.clone() { p.detach(c); }
            let head = p.head().unwrap();
            for c in p.nodes[head].children.clone() { p.detach(c); }
            let st = p.create_element("style", false); let t = p.create_text(&format!("html,body{{margin:0;height:100%}} #root{{height:100%}} {css}")); p.append(st, t); p.append(head, st);
            let root = p.create_element("div", false); p.append(body, root);
            let html = if round % 2 == 0 { body_html.clone() } else { body_html.replacen("dv-tab", "dv-tab x", 3) };
            p.set_inner_html(root, &html);
            p.layout(&PlainFonts);
            let tabs: Vec<usize> = (0..p.nodes.len()).filter(|&n| p.is_connected(n) && p.attr(n, "class").is_some_and(|c| c.split_ascii_whitespace().any(|w| w == "dv-tab"))).collect();
            for (i, tab) in tabs.iter().enumerate().take(5) { p.class_op(*tab, "toggle", "dv-active-tab", None); if i % 2 == 0 { p.layout(&PlainFonts); } }
            p.layout(&PlainFonts);
        }
    }
    /// speed check (run by hand): AO_PAGE_BENCH=<dir with body.html and a sheet.css> cargo test --release -- --ignored
    /// page_bench --nocapture; a class change then a size read, as a library's tab switch does
    #[test]
    #[ignore]
    fn page_bench() {
        let Ok(dir) = std::env::var("AO_PAGE_BENCH") else { return };
        let body_html = std::fs::read_to_string(format!("{dir}/body.html")).unwrap();
        let css = std::fs::read_to_string(format!("{dir}/sheet.css")).unwrap();
        let mut p = Page::new(1200.0, 800.0);
        let st = p.create_element("style", false); let t = p.create_text(&format!("html,body{{margin:0;height:100%}} #root{{height:100%}} {css}")); p.append(st, t); let head = p.head().unwrap(); p.append(head, st);
        let body = p.body().unwrap();
        p.set_inner_html(body, &body_html);
        let t0 = std::time::Instant::now(); p.layout(&PlainFonts); let first = t0.elapsed();
        let tabs: Vec<usize> = (0..p.nodes.len()).filter(|&n| p.attr(n, "class").is_some_and(|c| c.split_ascii_whitespace().any(|w| w == "dv-tab"))).collect();
        let n = 200;
        let t1 = std::time::Instant::now();
        for i in 0..n {
            let tab = tabs[i % tabs.len()];
            p.class_op(tab, "toggle", "dv-active-tab", None);
            let _ = p.boxes(tab, &PlainFonts);
        }
        let each = t1.elapsed() / n as u32;
        // a real size change: a tab's title text (its tab strip lays out again), a view's inline size (a sash drag)
        let titles: Vec<usize> = tabs.iter().filter_map(|&t| { let mut st = vec![t]; while let Some(x) = st.pop() { if p.nodes[x].kind == Kind::Text && !p.nodes[x].text.trim().is_empty() { return Some(x); } st.extend(p.nodes[x].children.iter().copied()); } None }).collect();
        let t3 = std::time::Instant::now();
        for i in 0..n { let x = titles[i % titles.len()]; p.set_text_content(x, if i % 2 == 0 { "a much longer title" } else { "short" }); let _ = p.boxes(x, &PlainFonts); }
        let text_each = t3.elapsed() / n as u32;
        let views: Vec<usize> = (0..p.nodes.len()).filter(|&n| p.attr(n, "class").is_some_and(|c| c.split_ascii_whitespace().any(|w| w == "dv-view"))).collect();
        let t4 = std::time::Instant::now();
        for i in 0..n { let v = views[i % views.len()]; let was = p.attr(v, "style").unwrap_or_default().to_string(); p.set_attr(v, "style", &format!("{was};min-height:{}px", 10 + i % 7)); let _ = p.boxes(v, &PlainFonts); p.set_attr(v, "style", &was); }
        let size_each = t4.elapsed() / n as u32;
        let t2 = std::time::Instant::now();
        for _ in 0..n { p.changed(); p.layout(&PlainFonts); }
        let whole = t2.elapsed() / n as u32;
        let t5 = std::time::Instant::now();
        for _ in 0..n { p.fonts_changed(); p.layout(&PlainFonts); }
        let fresh = t5.elapsed() / n as u32;
        eprintln!("elements {} tabs {} views {} first layout {first:?}, class change + read {each:?}, title change + read {text_each:?}, view size change + read {size_each:?}, whole restyle on the kept tree {whole:?}, whole restyle on a new tree {fresh:?}, counts {:?}", p.nodes.len(), tabs.len(), views.len(), (p.counts.part_restyles, p.counts.whole_restyles, p.counts.kept_trees));
    }
    /// restyling only what changed gives every element the style a whole-page restyle gives (concept tree.invalidate),
    /// with and without sibling selectors in the sheet, over a run of mixed changes
    #[test]
    fn restyling_only_what_changed_matches_a_whole_restyle() {
        for css in [
            "body{margin:0;color:red} .a{color:blue;padding:2px} .a .b{color:green} .a>.c{font-size:20px} .b::before{content:'x';color:navy} [data-x]{margin:3px} div.c.b{border:1px solid black}",
            "body{margin:0} .a + .b{color:blue} .c ~ .a{padding:4px} li:first-child{color:red} div:last-child{margin:1px} .b:nth-child(2n){font-size:18px}",
            "body{margin:0} .a:has(.b){color:blue} .c:has(> [data-x]) .b{padding:4px} div:has(li) > .a{font-size:19px} .b:has(.c .a)::after{content:'h'}",
            // :has() arguments naming only some of the classes that change (the rest keep the restyle where it is)
            "body{margin:0} .a:has(> .c){padding:3px} li:has([data-x]) .b{color:red;width:30px} .b:has(.c)::before{content:'q'} div{min-height:2px} .c + div{padding:1px} li:last-child{margin:2px} [data-x] ~ li{width:20px}",
            // states: :hover/:active on ancestors, :focus-within, a :has() and a sibling naming a state
            "body{margin:0} .a:hover .b{padding:6px} li:hover{margin:4px} div:focus-within > .c{width:33px} .b:has(:focus){border:2px solid red} li:focus + .a{padding:3px}",
            // inline style writes: descendants restyle only where what they inherit changed (style.inherited-stop);
            // em, currentColor and var() follow inherited values; a sheet making a property inherit turns the stop off
            "body{margin:0} .b{border:1px solid currentColor;padding:0.5em} .c{margin:var(--v, 1px)} .a::after{content:'z';font-size:2em}",
            "body{margin:0} .b{width:inherit} .c{padding:2px}",
            // compounds before + or ~ that flip with their element's own children, next to plain child-position selectors
            "body{margin:0} .a:empty + .b{color:blue} .c:not(:empty) ~ div{padding:2px} .a:has(> li) + div{margin:3px} li:first-child{color:red} li:last-child{width:20px} div:nth-child(3n+1){padding:5px} .b + .c{font-size:18px} .a ~ .b{border:1px solid red}",
        ] {
            let mut p = Page::new(400.0, 300.0);
            let body = p.body().unwrap();
            let st = p.create_element("style", false); let t = p.create_text(css); p.append(st, t); let head = p.head().unwrap(); p.append(head, st);
            let mut els = vec![body];
            let mut texts: Vec<usize> = vec![];
            let mut seed = 7u64;
            let mut rnd = |m: usize| { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((seed >> 33) as usize) % m.max(1) };
            for step in 0..300 {
                let pick = els[rnd(els.len())];
                match rnd(9) {
                    0 | 1 => { let e = p.create_element(if rnd(3) == 0 { "li" } else { "div" }, false); let cls = ["a", "b", "c", "a b", "b c", ""][rnd(6)]; if !cls.is_empty() { p.set_attr(e, "class", cls); } p.append(pick, e); els.push(e); }
                    2 => { if pick != body { p.set_attr(pick, "class", ["a", "b", "c", "a c", ""][rnd(5)]); } }
                    3 => { if pick != body { let (k, v) = [("color", "purple"), ("color", ""), ("background-color", "red"), ("width", "50px"), ("width", ""), ("cursor", "pointer"), ("display", "none"), ("display", ""), ("font-size", "1.4em"), ("padding", "inherit"), ("padding", "1em"), ("--v", "3px"), ("margin", "var(--v)"), ("margin", "")][rnd(14)]; p.style_set(pick, k, v, false); } }
                    4 => { if pick != body && p.nodes[pick].parent.is_some() { p.detach(pick); if rnd(2) == 0 { let to = els[rnd(els.len())]; if !p.contains(pick, to) { let _ = p.insert(to, pick, None); } } } }
                    5 => { if pick != body { if rnd(2) == 0 { p.set_attr(pick, "data-x", "1"); } else { p.remove_attr(pick, "data-x"); } } }
                    7 => { let on = rnd(2) == 0; let st = ["hover", "active"][rnd(2)]; if let Some(h) = p.holder(st) { p.set_state(h, st, false); } if on { p.set_state(pick, st, true); } }
                    8 => { if let Some(f) = p.holder("focus") { p.set_state(f, "focus", false); } if rnd(3) > 0 { p.set_state(pick, "focus", true); } }
                    _ => {
                        // a text in place (its leaf measures again) or a new one (the tree's shape changes)
                        if !texts.is_empty() && rnd(3) > 0 { let x = texts[rnd(texts.len())]; p.set_text_content(x, ["ab", "a longer text that wraps in a narrow box", ""][rnd(3)]); }
                        else { let x = p.create_text("words"); p.append(pick, x); texts.push(x); }
                    }
                }
                if step % 3 != 0 { continue; }
                p.layout(&PlainFonts);
                let part: Vec<Option<Computed>> = (0..p.nodes.len()).map(|n| p.computed_now(n).cloned()).collect();
                let part_boxes: Vec<Option<[f64; 4]>> = (0..p.nodes.len()).map(|n| p.boxes_now(n).map(|b| b.border)).collect();
                let gen_part: Vec<(usize, String, String)> = { let mut g: Vec<_> = p.generated.iter().map(|g| (g.0, g.1.clone(), format!("{:?}", g.3))).collect(); g.sort(); g };
                // a whole restyle and a layout from a new tree
                p.fonts_changed(); p.layout(&PlainFonts);
                for n in 0..p.nodes.len() { assert_eq!(part[n].as_ref(), p.computed_now(n), "step {step}: node {n} ({}) styled as a whole restyle does, sheet {css}", p.nodes[n].tag); }
                for n in 0..p.nodes.len() { assert_eq!(part_boxes[n], p.boxes_now(n).map(|b| b.border), "step {step}: node {n} ({}) laid out as a whole layout does, sheet {css}", p.nodes[n].tag); }
                let gen_all: Vec<(usize, String, String)> = { let mut g: Vec<_> = p.generated.iter().map(|g| (g.0, g.1.clone(), format!("{:?}", g.3))).collect(); g.sort(); g };
                assert_eq!(gen_part, gen_all, "step {step}: ::before/::after as a whole restyle makes them");
            }
            assert!(p.counts.part_restyles > 50, "the changes restyled only their parts ({:?})", (p.counts.part_restyles, p.counts.whole_restyles));
            assert!(p.counts.kept_layouts > 0, "some changes kept every box ({:?})", p.counts.kept_layouts);
            assert!(p.counts.kept_trees > 20, "layouts kept the layout tree ({:?})", p.counts.kept_trees);
        }
    }
    #[test]
    fn a_scaled_box_and_its_children_are_placed_about_the_transform_origin() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        p.set_style_text(body, "margin: 0");
        let a = p.create_element("div", false); p.set_style_text(a, "margin-left: 10px; width: 100px; height: 40px; transform: translate(4px, 6px) scale(0.5); transform-origin: top left"); p.append(body, a);
        let b = p.create_element("div", false); p.set_style_text(b, "margin-left: 20px; width: 40px; height: 20px"); p.append(a, b);
        let c = p.create_element("div", false); p.set_style_text(c, "width: 100px; height: 40px; transform: scale(2)"); p.append(body, c);
        assert_eq!(p.boxes(a, &PlainFonts).unwrap().border, [14.0, 6.0, 50.0, 20.0]);
        assert_eq!(p.boxes(b, &PlainFonts).unwrap().border, [24.0, 6.0, 20.0, 10.0]);
        assert_eq!(p.boxes(c, &PlainFonts).unwrap().border, [-50.0, 20.0, 200.0, 80.0]);
    }
    #[test]
    fn a_fieldset_legend_is_as_wide_as_its_text_and_sits_on_the_border() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        p.set_style_text(body, "margin: 0");
        let fs = p.create_element("fieldset", false); p.set_style_text(fs, "margin: 0; border: 1px solid; padding: 0 8px; width: 200px"); p.append(body, fs);
        let lg = p.create_element("legend", false); p.set_style_text(lg, "display: block; padding: 0; height: 11px; font-size: 10px"); p.append(fs, lg);
        let tx = p.create_text("Name"); p.append(lg, tx);
        let after = p.create_element("div", false); p.set_style_text(after, "height: 10px"); p.append(fs, after);
        assert_eq!(p.boxes(lg, &PlainFonts).unwrap().border, [9.0, 0.0, 20.0, 11.0]);
        assert_eq!(p.boxes(after, &PlainFonts).unwrap().border[1], 11.0);
    }
    #[test]
    fn flex_items_follow_order_and_sticky_boxes_stay_in_their_scrollport() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        p.set_style_text(body, "margin: 0");
        let row = p.create_element("div", false); p.set_style_text(row, "display: flex; width: 300px"); p.append(body, row);
        let items: Vec<usize> = ["order: 2", "order: -1", ""].iter().map(|s| { let d = p.create_element("div", false); p.set_style_text(d, &format!("width: 10px; height: 10px; {s}")); p.append(row, d); d }).collect();
        // -1 first, then 0, then 2: [1], [2], [0]
        assert_eq!([0, 1, 2].map(|i| p.boxes(items[i], &PlainFonts).unwrap().border[0]), [20.0, 0.0, 10.0]);
        let sc = p.create_element("div", false); p.set_style_text(sc, "overflow-y: auto; height: 100px"); p.append(body, sc);
        let sec = p.create_element("div", false); p.set_style_text(sec, "height: 300px"); p.append(sc, sec);
        let head = p.create_element("div", false); p.set_style_text(head, "position: sticky; top: 5px; height: 20px"); p.append(sec, head);
        let after = p.create_element("div", false); p.set_style_text(after, "height: 200px"); p.append(sc, after);
        let y0 = p.boxes(sc, &PlainFonts).unwrap().border[1];
        assert_eq!(p.boxes(head, &PlainFonts).unwrap().border[1], y0 + 5.0, "stuck 5px below the scrollport top");
        p.nodes[sc].scroll = (0.0, 150.0); p.scrolled();
        assert_eq!(p.boxes(head, &PlainFonts).unwrap().border[1], y0 + 5.0, "stays as its section scrolls by");
        p.nodes[sc].scroll = (0.0, 290.0); p.scrolled();
        assert_eq!(p.boxes(head, &PlainFonts).unwrap().border[1], y0 + 300.0 - 290.0 - 20.0, "never past its section's end");
    }
    /// writing-mode: vertical-rl (numbers from Chromium for the same page): a vertical flex row runs top to bottom,
    /// its lines stack from the right, logical properties follow the writing mode, and its box scrolls over its content
    #[test]
    fn vertical_writing_lays_out_down_and_from_the_right() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        p.set_style_text(body, "margin: 0");
        let h = p.create_element("div", false); p.set_style_text(h, "width: 40px; height: 300px; display: flex; flex-direction: column"); p.append(body, h);
        let r = p.create_element("div", false); p.set_style_text(r, "display: flex; writing-mode: vertical-rl; width: 100%; height: fit-content; max-height: 100%; overflow: auto; padding: 2px 3px 4px 5px; border: 1px solid red"); p.append(h, r);
        let kid = |p: &mut Page, s: &str| { let d = p.create_element("div", false); p.set_style_text(d, s); p.append(r, d); d };
        let a = kid(&mut p, "width: 20px; height: 50px; margin: 1px 2px 3px 4px; flex-shrink: 0");
        let b = kid(&mut p, "height: 60px; padding-top: 7px; flex-shrink: 0");
        let c = kid(&mut p, "inline-size: 200px; block-size: 10px; flex-shrink: 0");
        let w = p.create_element("div", false); p.set_style_text(w, "position: absolute; left: 100px; top: 0; width: 100px; height: 120px; writing-mode: vertical-rl; display: flex; flex-wrap: wrap; align-content: flex-start"); p.append(body, w);
        let ws: Vec<usize> = (0..3).map(|_| { let d = p.create_element("div", false); p.set_style_text(d, "width: 30px; height: 50px"); p.append(w, d); d }).collect();
        let bx = |p: &mut Page, n: usize| p.boxes(n, &PlainFonts).unwrap();
        assert_eq!(bx(&mut p, r).border, [0.0, 0.0, 50.0, 300.0]);
        assert_eq!(bx(&mut p, a).border, [24.0, 4.0, 20.0, 50.0]);
        assert_eq!(bx(&mut p, b).border, [6.0, 57.0, 40.0, 67.0]);
        assert_eq!(bx(&mut p, c).border, [36.0, 124.0, 10.0, 200.0]);
        assert_eq!(bx(&mut p, r).scroll_size[1], 327.0);
        assert_eq!(ws.iter().map(|n| { let b = bx(&mut p, *n).border; (b[0], b[1]) }).collect::<Vec<_>>(), vec![(170.0, 0.0), (170.0, 50.0), (140.0, 0.0)]);
        // scrolling the strip moves its content up
        p.nodes[r].scroll = (0.0, 20.0); p.scrolled();
        assert_eq!(bx(&mut p, a).border[1], 4.0 - 20.0);
    }
    /// transform transitions: matching lists move function by function (none as the identity), others through their
    /// decomposed matrices
    #[test]
    fn transforms_transition_between_lists_and_matrices() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        p.set_style_text(body, "margin: 0");
        let d = p.create_element("div", false); p.append(body, d);
        p.set_style_text(d, "width: 10px; height: 10px; transition: transform 100ms linear");
        p.clock = 1000.0; let _ = p.boxes(d, &PlainFonts);
        p.set_style_text(d, "width: 10px; height: 10px; transition: transform 100ms linear; transform: translateX(100px)");
        p.clock = 1000.0; assert_eq!(p.boxes(d, &PlainFonts).unwrap().border[0], 0.0);
        p.clock = 1050.0; assert_eq!(p.boxes(d, &PlainFonts).unwrap().border[0], 50.0);
        p.clock = 1100.0; assert_eq!(p.boxes(d, &PlainFonts).unwrap().border[0], 100.0);
        // translateX(100px) to rotate(90deg): halfway through the matrices is translate(50px) rotate(45deg)
        p.set_style_text(d, "width: 10px; height: 10px; transition: transform 100ms linear; transform: rotate(90deg)");
        p.clock = 1150.0; assert_eq!(p.boxes(d, &PlainFonts).unwrap().border[0], 100.0, "starts where it was");
        p.clock = 1200.0; let b = p.boxes(d, &PlainFonts).unwrap().border;
        let half = 5.0 * 2f64.sqrt();
        assert!((b[0] - (50.0 + 5.0 - half)).abs() < 1e-3 && (b[2] - 2.0 * half).abs() < 1e-3, "{b:?}");
        p.clock = 1300.0; let b = p.boxes(d, &PlainFonts).unwrap().border;
        assert!((b[0] - 0.0).abs() < 1e-3 && (b[2] - 10.0).abs() < 1e-3, "{b:?}");
    }
    #[test]
    fn transitions_run_their_time_on_the_page_clock() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        p.set_style_text(body, "margin: 0; position: relative");
        let d = p.create_element("div", false); p.append(body, d);
        p.set_style_text(d, "position: absolute; left: 0px; top: 0px; width: 10px; height: 10px; opacity: 1; transition: opacity 100ms linear, left 200ms cubic-bezier(0, 0, 1, 1) 0s");
        p.clock = 1000.0; p.layout(&PlainFonts);
        p.set_style_text(d, "position: absolute; left: 100px; top: 0px; width: 10px; height: 10px; opacity: 0; transition: opacity 100ms linear, left 200ms cubic-bezier(0, 0, 1, 1) 0s");
        p.layout(&PlainFonts);
        assert_eq!(p.computed_now(d).unwrap().opacity, 1.0, "starts where it was");
        assert_eq!(p.transitions_started.len(), 2);
        p.clock = 1050.0; p.layout(&PlainFonts);
        assert!((p.computed_now(d).unwrap().opacity - 0.5).abs() < 1e-6);
        assert!((p.boxes_now(d).unwrap().border[0] - 25.0).abs() < 0.01, "left moves with the clock and the box follows");
        p.clock = 1100.0; p.layout(&PlainFonts);
        assert_eq!(p.computed_now(d).unwrap().opacity, 0.0);
        assert_eq!(p.transitions_ended.iter().map(|e| e.1.as_str()).collect::<Vec<_>>(), vec!["opacity"]);
        // a change back midway starts from where it shows now
        p.set_style_text(d, "position: absolute; left: 0px; top: 0px; width: 10px; height: 10px; opacity: 0; transition: opacity 100ms linear, left 200ms linear");
        p.layout(&PlainFonts);
        assert!((p.boxes_now(d).unwrap().border[0] - 50.0).abs() < 0.01);
        p.clock = 1300.0; p.layout(&PlainFonts);
        assert_eq!(p.boxes_now(d).unwrap().border[0], 0.0);
        assert!(p.transitions.is_empty());
        assert!(transitions_of(p.computed_now(d).unwrap()).iter().any(|t| t.0 == "left" && t.1 == 200.0));
        assert_eq!(time_ms("calc(300ms * 0.5)"), Some(150.0));
    }
    /// a deep document lays out within a WebAssembly-sized stack (1 MB), first whole and then after a change deep
    /// inside (stack.bounded-frames: the frame that nests per level of the document stays small)
    #[test]
    fn a_deep_document_lays_out_in_a_one_megabyte_stack() {
        std::thread::Builder::new().stack_size(1 << 20).spawn(|| {
            let mut p = Page::new(800.0, 600.0);
            let body = p.body().unwrap();
            let st = p.create_element("style", false); let tx = p.create_text("body{margin:0} div{display:flex;flex-direction:column;padding:1px;position:relative} div::after{content:'';position:absolute;left:0;top:0;width:100%;height:100%}"); p.append(st, tx); let head = p.head().unwrap(); p.append(head, st);
            let mut at = body;
            for _ in 0..40 { let d = p.create_element("div", false); p.append(at, d); at = d; }
            let leaf = p.create_text("deep"); p.append(at, leaf);
            p.layout(&PlainFonts);
            assert!(p.boxes_now(at).is_some());
            p.set_style_text(at, "padding: 3px"); p.layout(&PlainFonts);
            assert!(p.boxes_now(at).is_some());
        }).unwrap().join().unwrap();
    }
    /// a clock step moves only the running transitions' own values (anim.own-values): nothing restyles, a paint value
    /// keeps every box, a box value lays out again; reads at one clock tick nothing
    #[test]
    fn a_clock_step_moves_only_the_transitions_values() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        p.set_style_text(body, "margin: 0; position: relative");
        let st = p.create_element("style", false); let tx = p.create_text(".t{transition: opacity 100ms linear, left 100ms linear} .k{color:red}"); p.append(st, tx); let head = p.head().unwrap(); p.append(head, st);
        let mut kids = vec![];
        for _ in 0..20 { let k = p.create_element("div", false); p.set_attr(k, "class", "k"); p.append(body, k); kids.push(k); }
        let d = p.create_element("div", false); p.set_attr(d, "class", "t"); p.set_style_text(d, "position: absolute; left: 0px; opacity: 1"); p.append(body, d);
        p.clock = 0.0; p.layout(&PlainFonts);
        p.set_style_text(d, "position: absolute; left: 0px; opacity: 0"); p.layout(&PlainFonts);
        assert_eq!(p.transitions.len(), 1);
        let (styled, restyles, kept) = (p.counts.styled_elements, p.counts.part_restyles + p.counts.whole_restyles, p.counts.kept_layouts);
        p.clock = 50.0; p.layout(&PlainFonts);
        assert!((p.computed_now(d).unwrap().opacity - 0.5).abs() < 1e-6);
        assert_eq!((p.counts.styled_elements, p.counts.part_restyles + p.counts.whole_restyles), (styled, restyles), "a clock step restyles nothing");
        assert_eq!(p.counts.kept_layouts, kept + 1, "an opacity value keeps every box");
        let kept_trees = p.counts.kept_trees;
        p.layout(&PlainFonts); p.layout(&PlainFonts);
        assert_eq!((p.counts.kept_layouts, p.counts.kept_trees), (kept + 1, kept_trees), "reads at the same clock do nothing");
        p.set_style_text(d, "position: absolute; left: 100px; opacity: 0"); p.layout(&PlainFonts);
        let trees = p.counts.kept_trees;
        p.clock = 100.0; p.layout(&PlainFonts);
        assert_eq!(p.counts.kept_trees, trees + 1, "a left value lays out again");
        assert!((p.boxes_now(d).unwrap().border[0] - 50.0).abs() < 0.01);
    }
    /// a transition between a percentage and px (Dockview's drop overlay: left 75% to 0px, width 25% to 100%) runs
    /// through the mixed values against its containing block
    #[test]
    fn percentage_and_px_lengths_transition_through_each_other() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        p.set_style_text(body, "margin: 0");
        let cb = p.create_element("div", false); p.set_style_text(cb, "position: relative; width: 200px; height: 100px"); p.append(body, cb);
        let d = p.create_element("div", false); p.append(cb, d);
        let tr = "position: absolute; top: 0px; height: 100%; transition: left 100ms linear, width 100ms linear";
        p.set_style_text(d, &format!("{tr}; left: 75%; width: 25%"));
        p.clock = 0.0; p.layout(&PlainFonts);
        assert_eq!(p.boxes_now(d).unwrap().border[0], 150.0);
        p.set_style_text(d, &format!("{tr}; left: 0px; width: 100%"));
        p.layout(&PlainFonts);
        // the same end written again (a drag's every move) leaves the running transition as it is
        for k in 1..5 { p.set_style_text(d, &format!("{tr}; left: 0px; width: 100%")); p.clock = k as f64 * 10.0; p.layout(&PlainFonts); }
        p.clock = 50.0; p.layout(&PlainFonts);
        let b = p.boxes_now(d).unwrap().border;
        assert!((b[0] - 75.0).abs() < 0.01 && (b[2] - 125.0).abs() < 0.01, "halfway: left 37.5% = 75px, width 62.5% = 125px, got {b:?}");
        p.clock = 100.0; p.layout(&PlainFonts);
        let b = p.boxes_now(d).unwrap().border;
        assert_eq!((b[0], b[2]), (0.0, 200.0));
    }
    #[test]
    fn nowrap_text_keeps_its_width_in_a_zero_width_box() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        p.set_style_text(body, "margin: 0");
        let fs = p.create_element("div", false); p.set_style_text(fs, "position: relative; width: 300px; height: 50px"); p.append(body, fs);
        let lg = p.create_element("div", false); p.set_style_text(lg, "display: block; max-width: 0.01px; overflow: hidden; white-space: nowrap; height: 11px; font-size: 10px"); p.append(fs, lg);
        let sp = p.create_element("span", false); p.set_style_text(sp, "display: inline-block; padding-left: 5px; padding-right: 5px"); p.append(lg, sp);
        let tx = p.create_text("Email"); p.append(sp, tx);
        assert_eq!(p.boxes(sp, &PlainFonts).unwrap().border[2], 35.0);
    }
    #[test]
    fn a_line_is_as_tall_as_its_strut_and_an_inline_box_with_a_shorter_line_height() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        p.set_style_text(body, "margin: 0");
        let part = p.create_element("div", false); p.set_style_text(part, "font-size: 16px; line-height: 24px"); p.append(body, part);
        let label = p.create_element("label", false); p.set_style_text(label, "line-height: 23px"); p.append(part, label);
        let tx = p.create_text("Label"); p.append(label, tx);
        assert_eq!(p.boxes(part, &PlainFonts).unwrap().border[3], 24.0);
        // the label's content area sits on the strut's baseline: 2px down (floor of half the leading of 24 less 18.4)
        let b = p.boxes(label, &PlainFonts).unwrap().border;
        assert!((b[1] - 2.0).abs() < 0.01, "{b:?}");
    }
    #[test]
    fn a_child_list_change_restyles_what_each_sibling_and_child_selector_reaches() {
        // P (.a) holds two li; its later sibling Q (.b) holds a deep subtree. Adding and removing P's children must restyle
        // what a whole restyle would change (P's children for child-position selectors, Q for :empty/:has() before + or ~),
        // and leave Q's subtree alone when no selector can carry the change past P (concept style.child-change-scope)
        for (name, css, reaches_q) in [
            (":empty", "body{margin:0} .a:empty + .b{color:blue}", true),
            (":not(:empty)", "body{margin:0} .a:not(:empty) ~ .b{padding:3px}", true),
            (":has", "body{margin:0} .a:has(> li + li + li) + .b{margin:4px}", true),
            (":first-child", "body{margin:0} li:first-child{color:red} .x + .y{color:green}", false),
            (":last-child", "body{margin:0} li:last-child{width:20px} .x + .y{color:green}", false),
            (":nth-child", "body{margin:0} li:nth-child(2n+1){padding:5px} .x + .y{color:green}", false),
            ("+", "body{margin:0} li + li{margin:2px}", false),
            ("~", "body{margin:0} li.first ~ li{font-size:18px}", false),
        ] {
            let mut p = Page::new(400.0, 300.0);
            let body = p.body().unwrap();
            let st = p.create_element("style", false); let t = p.create_text(css); p.append(st, t); let head = p.head().unwrap(); p.append(head, st);
            let a = p.create_element("div", false); p.set_attr(a, "class", "a"); p.append(body, a);
            let q = p.create_element("div", false); p.set_attr(q, "class", "b"); p.append(body, q);
            let mut under = q;
            for i in 0..40 { let d = p.create_element("div", false); if i % 2 == 0 { p.append(under, d); under = d; } else { p.append(q, d); } }
            p.layout(&PlainFonts);
            let check = |p: &mut Page, what: &str| {
                let part: Vec<Option<Computed>> = (0..p.nodes.len()).map(|n| p.computed_now(n).cloned()).collect();
                p.fonts_changed(); p.layout(&PlainFonts);
                for n in 0..p.nodes.len() { assert_eq!(part[n].as_ref(), p.computed_now(n), "{name}, {what}: node {n} ({} {:?}) styled as a whole restyle does", p.nodes[n].tag, p.attr(n, "class")); }
            };
            let mut lis = vec![];
            for step in 0..6 {
                let before = p.counts.styled_elements;
                let what = if step < 4 {
                    let li = p.create_element("li", false); if step == 0 { p.set_attr(li, "class", "first"); } p.append(a, li); lis.push(li); "a child added"
                } else { let li = lis.remove(0); p.detach(li); "a child removed" };
                p.layout(&PlainFonts);
                let styled = p.counts.styled_elements - before;
                if !reaches_q { assert!(styled < 20, "{name}, {what}: {styled} elements restyled; Q's subtree (41) can't change"); }
                check(&mut p, what);
            }
        }
    }
    #[test]
    fn flex_row_splits_its_width() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        let st = p.create_element("style", false);
        let css = p.create_text("html,body{margin:0;height:100%} .row{display:flex;height:100px} .a{flex:1} .b{width:100px;padding:5px;border:2px solid red}");
        p.append(st, css); let head = p.head().unwrap(); p.append(head, st);
        let row = p.create_element("div", false); p.set_attr(row, "class", "row"); p.append(body, row);
        let a = p.create_element("div", false); p.set_attr(a, "class", "a"); p.append(row, a);
        let b = p.create_element("div", false); p.set_attr(b, "class", "b"); p.append(row, b);
        let ba = p.boxes(a, &PlainFonts).unwrap(); let bb = p.boxes(b, &PlainFonts).unwrap();
        assert_eq!(bb.border, [286.0, 0.0, 114.0, 100.0]);
        assert_eq!(ba.border, [0.0, 0.0, 286.0, 100.0]);
        assert_eq!(p.element_from_point(300.0, 50.0, &PlainFonts), Some(b));
    }
    #[test]
    fn a_host_draws_its_shadow_tree_with_slotted_children_and_its_own_styles() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        p.set_style_text(body, "margin: 0");
        // the document's rule must not reach into the shadow tree; the tree's own rule must not reach out
        let st = p.create_element("style", false); let css = p.create_text(".box{height:7px} .light{height:11px}"); p.append(st, css); let head = p.head().unwrap(); p.append(head, st);
        let host = p.create_element("div", false); p.append(body, host);
        let light = p.create_element("div", false); p.set_attr(light, "class", "light"); p.set_attr(light, "slot", "a"); p.append(host, light);
        let root = p.attach_shadow(host, "open").unwrap();
        let sst = p.create_element("style", false); let scss = p.create_text(".box{height:20px}"); p.append(sst, scss); p.append(root, sst);
        let top = p.create_element("div", false); p.set_attr(top, "class", "box"); p.append(root, top);
        let slot = p.create_element("slot", false); p.set_attr(slot, "name", "a"); p.append(root, slot);
        assert_eq!(p.boxes(top, &PlainFonts).unwrap().border, [0.0, 0.0, 400.0, 20.0]);
        assert_eq!(p.boxes(light, &PlainFonts).unwrap().border, [0.0, 20.0, 400.0, 11.0]);
        assert_eq!(p.assigned_slot(light), Some(slot));
        assert!(p.is_connected(top));
        assert!(!p.contains(host, top));
        assert!(p.composed_contains(host, top));
        assert_eq!(p.retarget(top, DOCUMENT), host);
        assert_eq!(p.retarget(top, root), top);
        assert!(p.attach_shadow(host, "open").is_err());
    }
    #[test]
    fn inner_html_parses_as_the_html_parser_builds_a_fragment() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        let d = p.create_element("div", false); p.append(body, d);
        p.set_inner_html(d, "<P class='a' Data-X=1>x &amp; y<br>z</p><!--c--><svg viewBox=\"0 0 1 1\"><path d=\"M0 0\"/></svg><style>a > b {}</style>t&lt;");
        assert_eq!(p.html(d, false), "<p class=\"a\" data-x=\"1\">x &amp; y<br>z</p><!--c--><svg viewBox=\"0 0 1 1\"><path d=\"M0 0\"></path></svg><style>a > b {}</style>t&lt;");
        let svg = p.nodes[d].children[2];
        assert!(p.nodes[svg].svg && p.nodes[p.nodes[svg].children[0]].svg);
        assert_eq!(p.text_content(d), "x & yza > b {}t<");
    }
    #[test]
    fn an_absolute_box_with_auto_offsets_sits_where_it_would_flow() {
        let mut p = Page::new(420.0, 300.0);
        let body = p.body().unwrap();
        p.set_style_text(body, "margin: 0; height: 300px");
        let full = p.create_element("div", false); p.set_style_text(full, "position: absolute; width: 100%; height: 100%; top: 0px; left: 0px"); p.append(body, full);
        let hidden = p.create_element("div", false); p.set_style_text(hidden, "position: absolute; width: 1px; height: 1px; margin: -1px; overflow: hidden"); p.append(body, hidden);
        let flow = p.create_element("div", false); p.set_style_text(flow, "height: 50px"); p.append(body, flow);
        let after = p.create_element("div", false); p.set_style_text(after, "position: absolute; width: 1px; height: 1px"); p.append(body, after);
        assert_eq!(p.boxes(hidden, &PlainFonts).unwrap().border, [-1.0, -1.0, 1.0, 1.0]);
        assert_eq!(p.boxes(after, &PlainFonts).unwrap().border, [0.0, 50.0, 1.0, 1.0]);
    }
    #[test]
    fn absolute_boxes_sit_in_their_positioned_ancestor_and_translate() {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        p.set_style_text(body, "margin: 0");
        let outer = p.create_element("div", false); p.set_style_text(outer, "position: relative; margin-left: 50px; width: 200px; height: 200px"); p.append(body, outer);
        let mid = p.create_element("div", false); p.append(outer, mid);
        let abs = p.create_element("div", false); p.set_style_text(abs, "position: absolute; left: 10px; top: 20px; width: 30px; height: 40px; transform: translate(5px, 6px)"); p.append(mid, abs);
        assert_eq!(p.boxes(abs, &PlainFonts).unwrap().border, [65.0, 26.0, 30.0, 40.0]);
        p.style_set(abs, "left", "0px", false);
        assert_eq!(p.boxes(abs, &PlainFonts).unwrap().border[0], 55.0);
    }
}

/// <svg width height> as its size (presentation attributes; CSS wins when it sets one)
fn svg_size(n: &Node, st: &mut Style) {
    if n.tag != "svg" { return; }
    let num = |k: &str| n.attrs.iter().find(|(a, _)| a == k).and_then(|(_, v)| v.trim().trim_end_matches("px").parse::<f32>().ok());
    if st.size.width == Dimension::auto() { if let Some(w) = num("width") { st.size.width = Dimension::length(w); } }
    if st.size.height == Dimension::auto() { if let Some(h) = num("height") { st.size.height = Dimension::length(h); } }
    // an auto side follows the other through the viewBox's aspect ratio (SVG 2, the outermost svg element's sizing)
    let vb: Vec<f32> = n.attrs.iter().find(|(a, _)| a == "viewBox").map(|(_, v)| v.split(|c: char| c == ',' || c.is_whitespace()).filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    if vb.len() == 4 && vb[2] > 0.0 && vb[3] > 0.0 && st.aspect_ratio.is_none() { st.aspect_ratio = Some(vb[2] / vb[3]); }
}

/// a shape's bounds in user units: [x0, y0, x1, y1]
fn shape_bounds(p: &Page, n: usize) -> Option<[f64; 4]> {
    let a = |k: &str| Tree::attr(p, n, k).and_then(|v| v.trim().parse::<f64>().ok());
    let pts: Vec<(f64, f64)> = match p.nodes[n].tag.as_str() {
        // one path's data is read once: icons repeat the same d in every tab, and layout asks on every pass
        "path" => {
            thread_local! { static PATH_BOUNDS: std::cell::RefCell<std::collections::HashMap<String, Option<[f64; 4]>>> = Default::default(); }
            let d = Tree::attr(p, n, "d")?;
            if let Some(b) = PATH_BOUNDS.with(|m| m.borrow().get(d).copied()) { return b; }
            let pts = path_points(d);
            let b = if pts.is_empty() { None } else { let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN); for (x, y) in pts { x0 = x0.min(x); y0 = y0.min(y); x1 = x1.max(x); y1 = y1.max(y); } Some([x0, y0, x1, y1]) };
            PATH_BOUNDS.with(|m| { let mut m = m.borrow_mut(); if m.len() > 4096 { m.clear(); } m.insert(d.to_string(), b); });
            return b;
        }
        "rect" => { let (x, y, w, h) = (a("x").unwrap_or(0.0), a("y").unwrap_or(0.0), a("width")?, a("height")?); vec![(x, y), (x + w, y + h)] }
        "circle" => { let (x, y, r) = (a("cx").unwrap_or(0.0), a("cy").unwrap_or(0.0), a("r")?); vec![(x - r, y - r), (x + r, y + r)] }
        "ellipse" => { let (x, y, rx, ry) = (a("cx").unwrap_or(0.0), a("cy").unwrap_or(0.0), a("rx")?, a("ry")?); vec![(x - rx, y - ry), (x + rx, y + ry)] }
        "line" => vec![(a("x1").unwrap_or(0.0), a("y1").unwrap_or(0.0)), (a("x2").unwrap_or(0.0), a("y2").unwrap_or(0.0))],
        "polyline" | "polygon" => { let v: Vec<f64> = Tree::attr(p, n, "points")?.split(|c: char| c == ',' || c.is_whitespace()).filter_map(|x| x.parse().ok()).collect(); v.chunks(2).filter(|c| c.len() == 2).map(|c| (c[0], c[1])).collect() }
        _ => return None,
    };
    if pts.is_empty() { return None; }
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for (x, y) in pts { x0 = x0.min(x); y0 = y0.min(y); x1 = x1.max(x); y1 = y1.max(y); }
    Some([x0, y0, x1, y1])
}

/// the points a path's data passes through, its curves' end points and the extremes of their control polygons
/// sampled (good to a fraction of a pixel for icons)
pub fn path_points(d: &str) -> Vec<(f64, f64)> {
    let mut toks: Vec<String> = vec![];
    let mut cur = String::new();
    for c in d.chars() {
        if c.is_ascii_alphabetic() && c != 'e' && c != 'E' { if !cur.is_empty() { toks.push(std::mem::take(&mut cur)); } toks.push(c.to_string()); }
        else if c == ',' || c.is_whitespace() { if !cur.is_empty() { toks.push(std::mem::take(&mut cur)); } }
        else if c == '-' && !cur.is_empty() && !cur.ends_with(['e', 'E']) { toks.push(std::mem::take(&mut cur)); cur.push(c); }
        else if c == '.' && cur.contains('.') && !cur.contains(['e', 'E']) { toks.push(std::mem::take(&mut cur)); cur.push(c); }
        else { cur.push(c); }
    }
    if !cur.is_empty() { toks.push(cur); }
    let mut out = vec![];
    let (mut x, mut y, mut sx, mut sy) = (0.0, 0.0, 0.0, 0.0);
    let mut cmd = 'M';
    let mut i = 0;
    let num = |i: &mut usize| -> Option<f64> { let v = toks.get(*i)?.parse().ok()?; *i += 1; Some(v) };
    let cubic = |out: &mut Vec<(f64, f64)>, p0: (f64, f64), p1: (f64, f64), p2: (f64, f64), p3: (f64, f64)| {
        for k in 0..=16 { let t = k as f64 / 16.0; let u = 1.0 - t; out.push((u * u * u * p0.0 + 3.0 * u * u * t * p1.0 + 3.0 * u * t * t * p2.0 + t * t * t * p3.0, u * u * u * p0.1 + 3.0 * u * u * t * p1.1 + 3.0 * u * t * t * p2.1 + t * t * t * p3.1)); }
    };
    while i < toks.len() {
        if toks[i].chars().next().map_or(false, |c| c.is_ascii_alphabetic()) { cmd = toks[i].chars().next().unwrap(); i += 1; if cmd == 'Z' || cmd == 'z' { x = sx; y = sy; continue; } }
        let rel = cmd.is_ascii_lowercase();
        let (bx, by) = if rel { (x, y) } else { (0.0, 0.0) };
        let start = i;
        match cmd.to_ascii_uppercase() {
            'M' | 'L' | 'T' => { let (Some(a), Some(b)) = (num(&mut i), num(&mut i)) else { break }; x = bx + a; y = by + b; if cmd.to_ascii_uppercase() == 'M' { sx = x; sy = y; cmd = if rel { 'l' } else { 'L' }; } out.push((x, y)); }
            'H' => { let Some(a) = num(&mut i) else { break }; x = if rel { x + a } else { a }; out.push((x, y)); }
            'V' => { let Some(a) = num(&mut i) else { break }; y = if rel { y + a } else { a }; out.push((x, y)); }
            'C' => { let v: Vec<f64> = (0..6).filter_map(|_| num(&mut i)).collect(); if v.len() < 6 { break; } let p0 = (x, y); x = bx + v[4]; y = by + v[5]; cubic(&mut out, p0, (bx + v[0], by + v[1]), (bx + v[2], by + v[3]), (x, y)); }
            'S' | 'Q' => { let v: Vec<f64> = (0..4).filter_map(|_| num(&mut i)).collect(); if v.len() < 4 { break; } let p0 = (x, y); x = bx + v[2]; y = by + v[3]; let c = (bx + v[0], by + v[1]); cubic(&mut out, p0, c, c, (x, y)); }
            'A' => { let v: Vec<f64> = (0..7).filter_map(|_| num(&mut i)).collect(); if v.len() < 7 { break; } x = bx + v[5]; y = by + v[6]; out.push((x, y)); }
            _ => break,
        }
        if i == start { break; }
    }
    out
}

/// grid-template-columns / -rows: lengths, percentages, fr, auto, min-content, max-content, minmax() and repeat(n, ...)
fn grid_templates(c: &Computed, st: &mut Style) {
    fn track(t: &str, em: f64, rem: f64) -> Option<TrackSizingFunction> {
        let t = t.trim();
        if let Some(inner) = t.strip_prefix("minmax(").and_then(|x| x.strip_suffix(')')) {
            let (a, b) = inner.split_once(',')?;
            let lo = track(a, em, rem)?; let hi = track(b, em, rem)?;
            return Some(minmax(lo.min, hi.max));
        }
        Some(match t {
            "auto" => auto(), "min-content" => min_content(), "max-content" => max_content(),
            _ if t.ends_with("fr") => fr(t.trim_end_matches("fr").parse::<f32>().ok()?),
            _ => match style::length(t, em, rem)? { Len::Px(x) => length(x as f32), Len::Pct(p) => percent(p as f32 / 100.0), _ => return None },
        })
    }
    let list = |v: &str| -> Option<Vec<GridTemplateComponent<String>>> {
        let mut out = vec![];
        for w in style::words(v) {
            if let Some(inner) = w.strip_prefix("repeat(").and_then(|x| x.strip_suffix(')')) {
                let (n, body) = inner.split_once(',')?;
                let n: usize = n.trim().parse().ok()?;
                let tracks: Vec<TrackSizingFunction> = style::words(body).iter().filter_map(|x| track(x, c.font_size, c.root_font_size)).collect();
                for _ in 0..n { for t in &tracks { out.push(GridTemplateComponent::Single(*t)); } }
            } else if w.starts_with('[') { continue; } else { out.push(GridTemplateComponent::Single(track(&w, c.font_size, c.root_font_size)?)); }
        }
        Some(out)
    };
    if let Some(v) = other(c, "grid-template-columns") { if let Some(l) = list(&v) { st.grid_template_columns = l; } }
    if let Some(v) = other(c, "grid-template-rows") { if let Some(l) = list(&v) { st.grid_template_rows = l; } }
}

/// a calc()/min()/max()/clamp() length in px: % of `basis`, em/rem, vw/vh/vmin/vmax; + - * / with the usual precedence
pub fn calc_value(e: &str, basis: f64, em: f64, rem: f64, vw: f64, vh: f64) -> Option<f64> {
    struct P<'a> { s: &'a [u8], i: usize, basis: f64, em: f64, rem: f64, vw: f64, vh: f64 }
    impl<'a> P<'a> {
        fn ws(&mut self) { while self.i < self.s.len() && (self.s[self.i] as char).is_whitespace() { self.i += 1; } }
        fn sum(&mut self) -> Option<f64> {
            let mut v = self.prod()?;
            loop { self.ws(); match self.s.get(self.i) { Some(b'+') => { self.i += 1; v += self.prod()?; } Some(b'-') => { self.i += 1; v -= self.prod()?; } _ => return Some(v) } }
        }
        fn prod(&mut self) -> Option<f64> {
            let mut v = self.atom()?;
            loop { self.ws(); match self.s.get(self.i) { Some(b'*') => { self.i += 1; v *= self.atom()?; } Some(b'/') => { self.i += 1; let d = self.atom()?; v /= d; } _ => return Some(v) } }
        }
        fn args(&mut self) -> Option<Vec<f64>> { let mut out = vec![]; loop { out.push(self.sum()?); self.ws(); match self.s.get(self.i) { Some(b',') => self.i += 1, Some(b')') => { self.i += 1; return Some(out); } _ => return None } } }
        fn atom(&mut self) -> Option<f64> {
            self.ws();
            let rest = std::str::from_utf8(&self.s[self.i..]).ok()?;
            for (f, n) in [("calc(", 0), ("min(", 1), ("max(", 2), ("clamp(", 3), ("(", 0)] {
                if rest.starts_with(f) { self.i += f.len(); if n == 0 { let v = self.sum()?; self.ws(); if self.s.get(self.i) == Some(&b')') { self.i += 1; } return Some(v); } let a = self.args()?; return match n { 1 => a.into_iter().reduce(f64::min), 2 => a.into_iter().reduce(f64::max), _ => if a.len() == 3 { Some(a[1].max(a[0]).min(a[2])) } else { None } }; }
            }
            let start = self.i;
            if matches!(self.s.get(self.i), Some(b'-') | Some(b'+')) { self.i += 1; }
            while self.i < self.s.len() && (self.s[self.i].is_ascii_digit() || self.s[self.i] == b'.') { self.i += 1; }
            let n: f64 = std::str::from_utf8(&self.s[start..self.i]).ok()?.parse().ok()?;
            let us = self.i;
            while self.i < self.s.len() && (self.s[self.i].is_ascii_alphabetic() || self.s[self.i] == b'%') { self.i += 1; }
            Some(match std::str::from_utf8(&self.s[us..self.i]).ok()?.to_ascii_lowercase().as_str() {
                "" => n, "px" => n, "%" => n / 100.0 * self.basis, "em" => n * self.em, "rem" => n * self.rem,
                "vw" => n / 100.0 * self.vw, "vh" => n / 100.0 * self.vh, "vmin" => n / 100.0 * self.vw.min(self.vh), "vmax" => n / 100.0 * self.vw.max(self.vh),
                _ => return None,
            })
        }
    }
    let mut p = P { s: e.trim().as_bytes(), i: 0, basis, em, rem, vw, vh };
    p.sum()
}
