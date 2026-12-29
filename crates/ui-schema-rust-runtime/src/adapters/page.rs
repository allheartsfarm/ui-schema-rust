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
use crate::adapters::style::{self, Computed, Len};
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
pub struct Counts { pub calc: usize, pub unknown_selectors: usize }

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
    sheet_cache: Option<Vec<Sheet>>,
    dirty: bool,
    pub counts: Counts,
    /// elements whose class or inline style changed since the shell last looked (their transitions end next frame)
    pub touched: Vec<usize>,
    /// the nodes of the layout being built whose lengths use calc(): (taffy node, [(field, expression)], em, rem)
    calc_nodes: Vec<(NodeId, Vec<(&'static str, String)>, f64, f64)>,
    /// absolute boxes laid out in a containing block other than their parent: (element, an empty in-flow box left at
    /// its place in the parent), so an auto inset can take its static position (CSS 2 10.3.7 / 10.6.4)
    static_marks: Vec<(usize, NodeId)>,
}

const DOCUMENT: usize = 0;

/// the browser's default style sheet, the parts a layout depends on (HTML's rendering section): margins of the body,
/// paragraphs, headings and lists, heading sizes and weights, list indents, bold, italic and monospace tags
const UA_SHEET: &str = "body{margin:8px} p,blockquote,figure,dl,pre{margin-top:1em;margin-bottom:1em} blockquote,figure{margin-left:40px;margin-right:40px} \
h1{font-size:2em;margin-top:.67em;margin-bottom:.67em} h2{font-size:1.5em;margin-top:.83em;margin-bottom:.83em} h3{font-size:1.17em;margin-top:1em;margin-bottom:1em} \
h4{margin-top:1.33em;margin-bottom:1.33em} h5{font-size:.83em;margin-top:1.67em;margin-bottom:1.67em} h6{font-size:.67em;margin-top:2.33em;margin-bottom:2.33em} \
h1,h2,h3,h4,h5,h6,b,strong,th{font-weight:bold} ul,ol,menu{margin-top:1em;margin-bottom:1em;padding-left:40px} ul ul,ul ol,ol ul,ol ol{margin-top:0;margin-bottom:0} \
em,i,cite,var,dfn{font-style:italic} pre,code,kbd,samp,tt{font-family:monospace} pre{white-space:pre} \
hr{margin:.5em auto;border-style:inset;border-width:1px} center{text-align:center}";
thread_local! { static UA: Sheet = { let mut s = Sheet::default(); s.insert(UA_SHEET); s }; }

impl Default for Page { fn default() -> Self { Page::new(1024.0, 768.0) } }

impl Page {
    /// a document with <html><head></head><body></body></html>, laid out in a viewport w x h
    pub fn new(w: f64, h: f64) -> Page {
        let mut p = Page { nodes: vec![], media: Media { width: w, height: h, ..Media::default() }, states: vec![], extra_sheets: vec![], computed: vec![], boxes: vec![], generated: vec![], text_boxes: vec![], sheet_cache: None, dirty: true, counts: Counts::default(), calc_nodes: vec![], static_marks: vec![], touched: vec![] };
        p.nodes.push(Node { kind: Kind::Document, tag: "#document".into(), svg: false, attrs: vec![], style: vec![], parent: None, children: vec![], text: String::new(), scroll: (0.0, 0.0) });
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
    pub fn set_viewport(&mut self, w: f64, h: f64) { if self.media.width != w || self.media.height != h { self.media.width = w; self.media.height = h; self.dirty = true; } }
    pub fn changed(&mut self) { self.dirty = true; }
    pub fn is_dirty(&self) -> bool { self.dirty }

    // ---- building ----
    fn push(&mut self, n: Node) -> usize { self.nodes.push(n); self.dirty = true; self.nodes.len() - 1 }
    pub fn create_element(&mut self, tag: &str, svg: bool) -> usize {
        let tag = if svg { tag.to_string() } else { tag.to_ascii_lowercase() };
        self.push(Node { kind: Kind::Element, tag, svg, attrs: vec![], style: vec![], parent: None, children: vec![], text: String::new(), scroll: (0.0, 0.0) })
    }
    pub fn create_text(&mut self, t: &str) -> usize { self.push(Node { kind: Kind::Text, tag: "#text".into(), svg: false, attrs: vec![], style: vec![], parent: None, children: vec![], text: t.into(), scroll: (0.0, 0.0) }) }
    pub fn create_comment(&mut self, t: &str) -> usize { self.push(Node { kind: Kind::Comment, tag: "#comment".into(), svg: false, attrs: vec![], style: vec![], parent: None, children: vec![], text: t.into(), scroll: (0.0, 0.0) }) }
    pub fn create_fragment(&mut self) -> usize { self.push(Node { kind: Kind::Fragment, tag: "#document-fragment".into(), svg: false, attrs: vec![], style: vec![], parent: None, children: vec![], text: String::new(), scroll: (0.0, 0.0) }) }

    /// is `a` an inclusive ancestor of `b` (Node.contains)
    pub fn contains(&self, a: usize, b: usize) -> bool { let mut x = Some(b); while let Some(n) = x { if n == a { return true; } x = self.nodes[n].parent; } false }
    pub fn detach(&mut self, n: usize) {
        if let Some(p) = self.nodes[n].parent.take() { self.nodes[p].children.retain(|c| *c != n); self.dirty = true; self.sheet_cache = None; }
    }
    /// insert `n` into `parent` before `before` (None = at the end); a fragment moves its children; Err on a cycle
    pub fn insert(&mut self, parent: usize, n: usize, before: Option<usize>) -> Result<(), &'static str> {
        if self.contains(n, parent) { return Err("HierarchyRequestError"); }
        if let Some(b) = before { if self.nodes[b].parent != Some(parent) { return Err("NotFoundError"); } }
        let moving: Vec<usize> = if self.nodes[n].kind == Kind::Fragment { std::mem::take(&mut self.nodes[n].children) } else { self.detach(n); vec![n] };
        let mut at = match before { Some(b) => self.nodes[parent].children.iter().position(|c| *c == b).unwrap_or(self.nodes[parent].children.len()), None => self.nodes[parent].children.len() };
        for m in moving { self.nodes[m].parent = Some(parent); self.nodes[parent].children.insert(at, m); at += 1; }
        self.dirty = true; self.sheet_cache = None;
        Ok(())
    }
    pub fn append(&mut self, parent: usize, n: usize) { let _ = self.insert(parent, n, None); }
    /// a copy of `n` (and its subtree when deep), unattached
    pub fn clone_node(&mut self, n: usize, deep: bool) -> usize {
        let mut c = self.nodes[n].clone(); c.parent = None; c.children = vec![]; c.scroll = (0.0, 0.0);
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
        let name = if self.nodes[n].svg { name.to_string() } else { name.to_ascii_lowercase() };
        if name == "style" { self.nodes[n].style = style::declarations(v); }
        if name == "style" || name == "class" { self.touched.push(n); }
        let a = &mut self.nodes[n].attrs;
        match a.iter_mut().find(|(k, _)| *k == name) { Some(x) => x.1 = v.to_string(), None => a.push((name.clone(), v.to_string())) }
        self.dirty = true;
        if self.nodes[n].tag == "style" { self.sheet_cache = None; }
    }
    pub fn remove_attr(&mut self, n: usize, name: &str) {
        let name = name.to_ascii_lowercase();
        if name == "style" { self.nodes[n].style.clear(); }
        self.nodes[n].attrs.retain(|(k, _)| *k != name); self.dirty = true;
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
        self.dirty = true;
    }

    // ---- text ----
    pub fn text_content(&self, n: usize) -> String {
        match self.nodes[n].kind { Kind::Text | Kind::Comment => self.nodes[n].text.clone(), _ => self.nodes[n].children.iter().filter(|c| self.nodes[**c].kind != Kind::Comment).map(|c| self.text_content(*c)).collect() }
    }
    pub fn set_text_content(&mut self, n: usize, t: &str) {
        match self.nodes[n].kind {
            Kind::Text | Kind::Comment => self.nodes[n].text = t.to_string(),
            _ => { for c in self.nodes[n].children.clone() { self.detach(c); } if !t.is_empty() { let x = self.create_text(t); self.append(n, x); } }
        }
        self.dirty = true;
        if self.is_in_style(n) { self.sheet_cache = None; }
    }
    fn is_in_style(&self, n: usize) -> bool { let mut x = Some(n); while let Some(k) = x { if self.nodes[k].tag == "style" { return true; } x = self.nodes[k].parent; } false }

    // ---- states ----
    pub fn set_state(&mut self, n: usize, state: &str, on: bool) {
        let has = self.states.iter().any(|(k, s)| *k == n && s == state);
        if on && !has { self.states.push((n, state.into())); self.dirty = true; }
        if !on && has { self.states.retain(|(k, s)| !(*k == n && s == state)); self.dirty = true; }
    }
    /// the one node holding a state (focus, hover target ...)
    pub fn holder(&self, state: &str) -> Option<usize> { self.states.iter().find(|(_, s)| s == state).map(|(k, _)| *k) }
    pub fn is_connected(&self, n: usize) -> bool { let mut x = Some(n); while let Some(k) = x { if k == DOCUMENT { return true; } x = self.nodes[k].parent; } false }

    // ---- queries ----
    /// elements under `root` (not root itself) matching a selector list, in tree order
    pub fn query(&self, root: usize, selectors: &str, first: bool) -> Result<Vec<usize>, &'static str> {
        let list = page_css::selector_list(selectors).ok_or("SyntaxError")?;
        let mut out = vec![];
        let mut stack: Vec<usize> = self.nodes[root].children.iter().rev().copied().collect();
        while let Some(n) = stack.pop() {
            if self.nodes[n].kind == Kind::Element {
                if list.iter().any(|c| c.element.is_none() && page_css::matches(self, c, n)) { out.push(n); if first { break; } }
            }
            stack.extend(self.nodes[n].children.iter().rev().copied());
        }
        Ok(out)
    }
    pub fn closest(&self, n: usize, selectors: &str) -> Result<Option<usize>, &'static str> {
        let list = page_css::selector_list(selectors).ok_or("SyntaxError")?;
        let mut x = Some(n);
        while let Some(k) = x { if self.nodes[k].kind == Kind::Element && list.iter().any(|c| page_css::matches(self, c, k)) { return Ok(Some(k)); } x = self.nodes[k].parent; }
        Ok(None)
    }
    pub fn matches_selector(&self, n: usize, selectors: &str) -> Result<bool, &'static str> {
        let list = page_css::selector_list(selectors).ok_or("SyntaxError")?;
        Ok(list.iter().any(|c| page_css::matches(self, c, n)))
    }

    // ---- style ----
    fn sheets(&mut self) -> Vec<Sheet> {
        if let Some(s) = &self.sheet_cache { return s.clone(); }
        let mut out = vec![];
        let mut stack = vec![DOCUMENT];
        while let Some(n) = stack.pop() {
            if self.nodes[n].tag == "style" && self.nodes[n].kind == Kind::Element { let mut s = Sheet::default(); s.insert(&self.text_content(n)); out.push(s); }
            stack.extend(self.nodes[n].children.iter().rev().copied());
        }
        out.extend(self.extra_sheets.iter().cloned());
        self.sheet_cache = Some(out.clone());
        out
    }
    /// getComputedStyle (laid out first when anything changed)
    pub fn computed(&mut self, n: usize, fonts: &dyn Fonts) -> Option<Computed> { self.layout(fonts); self.computed.get(n).cloned().flatten() }
    pub fn computed_now(&self, n: usize) -> Option<&Computed> { self.computed.get(n).and_then(|c| c.as_ref()) }
    pub fn boxes(&mut self, n: usize, fonts: &dyn Fonts) -> Option<Boxes> { self.layout(fonts); self.boxes.get(n).copied().flatten() }
    pub fn boxes_now(&self, n: usize) -> Option<Boxes> { self.boxes.get(n).copied().flatten() }

    fn cascade_all(&mut self) {
        let sheets = self.sheets();
        let refs: Vec<&Sheet> = sheets.iter().collect();
        self.computed = vec![None; self.nodes.len()];
        self.generated.clear();
        let root = Computed::root(16.0);
        let mut gen = vec![];
        let mut stack: Vec<(usize, Computed)> = vec![];
        if let Some(h) = self.document_element() { stack.push((h, root)); }
        while let Some((n, parent)) = stack.pop() {
            if self.nodes[n].kind != Kind::Element { continue; }
            // the browser's own sheet first: any author declaration comes after it and wins
            let mut decls = UA.with(|ua| page_css::cascade(&[ua], self, n, None, &[], &self.media));
            decls.extend(page_css::cascade(&refs, self, n, None, &self.nodes[n].style, &self.media));
            let mut c = style::style_of(&page_css::declaration_text(&decls), &parent);
            if self.nodes[n].tag == "head" || self.nodes[n].tag == "style" || self.nodes[n].tag == "script" || self.nodes[n].tag == "title" || self.nodes[n].tag == "template" || self.attr(n, "hidden").is_some() && !decls.iter().any(|d| d.0 == "display") { c.display = "none".into(); }
            // inline by default for phrasing tags (a sheet with no rule for them leaves display at its initial value)
            if !decls.iter().any(|d| d.0 == "display") && self.attr(n, "hidden").is_none() { if let Some(d) = default_display(&self.nodes[n].tag, self.nodes[n].svg) { c.display = d.into(); } }
            for pe in ["before", "after"] {
                let d = page_css::cascade(&refs, self, n, Some(pe), &[], &self.media);
                if d.is_empty() { continue; }
                let mut pc = style::style_of(&page_css::declaration_text(&d), &c);
                // a generated box is inline unless a rule says otherwise (style.rs starts every box at block)
                if !d.iter().any(|x| x.0 == "display") && pc.position != "absolute" && pc.position != "fixed" { pc.display = "inline".into(); }
                let content = other(&pc, "content").unwrap_or_default();
                // only none and normal make no box: content "" or " " still makes one (a library's 1px separator line)
                let c = content.trim();
                if c.is_empty() || c == "none" || c == "normal" { continue; }
                gen.push((n, pe.to_string(), pc, unquote(&content)));
            }
            for ch in self.nodes[n].children.iter().rev() { stack.push((*ch, c.clone())); }
            self.computed[n] = Some(c);
        }
        self.generated = gen.into_iter().map(|(n, p, c, t)| (n, p, Boxes::default(), c, t)).collect();
    }

    /// lay the page out if anything changed since the last time
    pub fn layout(&mut self, fonts: &dyn Fonts) {
        if !self.dirty && self.computed.len() == self.nodes.len() { return; }
        self.dirty = false;
        self.cascade_all();
        self.counts.calc = 0;
        let mut t: TaffyTree<Leaf> = TaffyTree::new();
        t.disable_rounding();
        let vw = self.media.width as f32; let vh = self.media.height as f32;
        let viewport = t.new_leaf(Style { display: Display::Block, size: Size { width: length(vw), height: length(vh) }, ..Style::default() }).unwrap();
        let mut map: Vec<Option<NodeId>> = vec![None; self.nodes.len()];
        let mut gen_ids: Vec<Option<NodeId>> = vec![None; self.generated.len()];
        let mut text_ids: Vec<(usize, NodeId)> = vec![];
        // containing block of absolute boxes: nearest positioned (or transformed) ancestor's node, else the viewport
        let mut pending_abs: Vec<(usize, usize)> = vec![]; // (node, containing block element or usize::MAX)
        if let Some(h) = self.document_element() {
            if let Some(id) = self.build(&mut t, h, &mut map, &mut gen_ids, &mut text_ids, &mut pending_abs) { t.add_child(viewport, id).unwrap(); }
        }
        for (n, cb) in pending_abs {
            if let Some(id) = map[n] { let parent = if cb == usize::MAX { Some(viewport) } else { map[cb] }; if let Some(p) = parent { t.add_child(p, id).unwrap(); } }
        }
        let calc_nodes = std::mem::take(&mut self.calc_nodes);
        let static_marks = std::mem::take(&mut self.static_marks);
        // which of their axes have both insets auto (read once: the passes below fill them in)
        let static_marks: Vec<(usize, NodeId, bool, bool)> = static_marks.into_iter().filter_map(|(n, m)| { let st = t.style(map[n]?).ok()?; Some((n, m, st.inset.top.is_auto() && st.inset.bottom.is_auto(), st.inset.left.is_auto() && st.inset.right.is_auto())) }).collect();
        for pass in 0..3 {
        let nodes = &self.nodes;
        let computed = &self.computed;
        t.compute_layout_with_measure(viewport, Size { width: AvailableSpace::Definite(vw), height: AvailableSpace::Definite(vh) }, |input, _id, ctx, style| {
            taffy::compute_leaf_layout(input, style, |_, _| 0.0, |known, avail| {
                if let (Some(w), Some(h)) = (known.width, known.height) { return Size { width: w, height: h }; }
                match ctx {
                    Some(Leaf::Text(n)) => {
                        let parent = nodes[*n].parent.and_then(|p| computed[p].as_ref());
                        let Some(s) = parent else { return Size::ZERO };
                        let text = collapse(&nodes[*n].text, &s.white_space);
                        let max = known.width.map(|w| w as f64).or(match avail.width { AvailableSpace::Definite(w) => Some(w as f64), AvailableSpace::MinContent => Some(0.0), _ => None });
                        let nowrap = s.white_space == "nowrap" || s.white_space == "pre";
                        let (w, h) = fonts.measure(&text, s, if nowrap { None } else { max });
                        // a line is as tall as the line-height when one is set
                        let h = match s.line_height_px() { Some(lh) => { let one = fonts.measure(&text, s, None).1.max(1.0); (h / one).round().max(1.0) * lh } None => h };
                        Size { width: known.width.unwrap_or(w as f32), height: known.height.unwrap_or(h as f32) }
                    }
                    Some(Leaf::Generated(text, s)) => { let (w, h) = if text.is_empty() { (0.0, 0.0) } else { fonts.measure(text, s, None) }; Size { width: known.width.unwrap_or(w as f32), height: known.height.unwrap_or(h as f32) } }
                    None => Size::ZERO,
                }
            })
        }).unwrap();
        // calc() lengths: resolved against the containing block this pass gave, then laid out again
        if (calc_nodes.is_empty() && static_marks.is_empty()) || pass == 2 { break; }
        let mut changed = false;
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
            if st != was { t.set_style(id, st).unwrap(); changed = true; }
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
                    _ => {}
                }
            }
            if &st != t.style(*id).unwrap() { t.set_style(*id, st).unwrap(); changed = true; }
        }
        if !changed { break; }
        }
        // absolute positions: taffy's locations are relative to the taffy parent
        self.boxes = vec![None; self.nodes.len()];
        self.text_boxes.clear();
        let mut origin: std::collections::HashMap<NodeId, (f64, f64)> = std::collections::HashMap::new();
        let mut stack = vec![(viewport, 0.0f64, 0.0f64)];
        let mut back: std::collections::HashMap<NodeId, usize> = std::collections::HashMap::new();
        for (i, id) in map.iter().enumerate() { if let Some(id) = id { back.insert(*id, i); } }
        while let Some((id, x, y)) = stack.pop() {
            let l = t.layout(id).unwrap();
            let (mut ax, mut ay) = (x + l.location.x as f64, y + l.location.y as f64);
            if let Some(n) = back.get(&id) {
                if let Some(c) = &self.computed[*n] { let (tx, ty) = translate_of(c, l.size.width as f64, l.size.height as f64); ax += tx; ay += ty; }
            }
            origin.insert(id, (ax, ay));
            // children scroll with their parent's scroll offset
            let (sx, sy) = back.get(&id).map(|n| self.nodes[*n].scroll).unwrap_or((0.0, 0.0));
            for ch in t.children(id).unwrap() { stack.push((ch, ax - sx, ay - sy)); }
        }
        for (n, id) in map.iter().enumerate() {
            let Some(id) = id else { continue };
            let l = t.layout(*id).unwrap();
            let (x, y) = origin[id];
            let inner = [l.size.width as f64 - (l.border.left + l.border.right) as f64, l.size.height as f64 - (l.border.top + l.border.bottom) as f64];
            self.boxes[n] = Some(Boxes {
                border: [x, y, l.size.width as f64, l.size.height as f64],
                borders: [l.border.top as f64, l.border.right as f64, l.border.bottom as f64, l.border.left as f64],
                padding: [l.padding.top as f64, l.padding.right as f64, l.padding.bottom as f64, l.padding.left as f64],
                scroll_size: [inner[0] + l.scroll_width() as f64, inner[1] + l.scroll_height() as f64],
                offset_parent: None, clip: None,
            });
        }
        // an inline element's box is its content area, centred in the line box its line-height makes
        for n in 0..self.nodes.len() {
            let (Some(c), Some(b)) = (self.computed[n].as_ref(), self.boxes[n].as_mut()) else { continue };
            if c.display != "inline" || self.nodes[n].svg { continue; }
            if let Some(lh) = c.line_height_px() { let ch = fonts.content_height(c); let lines = (b.border[3] / lh).round().max(1.0); if lines == 1.0 && ch < b.border[3] { b.border[1] += (b.border[3] - ch) / 2.0; b.border[3] = ch; } }
        }
        for (n, id) in &text_ids { let l = t.layout(*id).unwrap(); let (x, y) = origin[id]; self.text_boxes.push((*n, [x, y, l.size.width as f64, l.size.height as f64])); }
        for (i, id) in gen_ids.iter().enumerate() { if let Some(id) = id { let l = t.layout(*id).unwrap(); let (x, y) = origin[id]; self.generated[i].2.border = [x, y, l.size.width as f64, l.size.height as f64]; } }
        self.svg_boxes();
        // offset parents and clips, top-down
        let mut stack: Vec<(usize, Option<usize>, Option<[f64; 4]>)> = self.document_element().map(|h| vec![(h, None, None)]).unwrap_or_default();
        while let Some((n, op, clip)) = stack.pop() {
            let Some(c) = self.computed[n].clone() else { continue };
            if let Some(b) = self.boxes[n].as_mut() { b.offset_parent = op; b.clip = clip; }
            let positioned = c.position != "static";
            let next_op = if positioned || matches!(self.nodes[n].tag.as_str(), "body" | "td" | "th" | "table") { Some(n) } else { op };
            let next_clip = if c.overflow_x != "visible" || c.overflow_y != "visible" {
                self.boxes[n].map(|b| { let r = [b.border[0] + b.borders[3], b.border[1] + b.borders[0], b.border[2] - b.borders[1] - b.borders[3], b.border[3] - b.borders[0] - b.borders[2]]; match clip { Some(k) => intersect(k, r), None => r } })
            } else { clip };
            for ch in &self.nodes[n].children { stack.push((*ch, next_op, next_clip)); }
        }
    }

    /// the taffy node for element n and its in-flow subtree (absolute descendants go to `abs`)
    fn build(&mut self, t: &mut TaffyTree<Leaf>, n: usize, map: &mut Vec<Option<NodeId>>, gen_ids: &mut Vec<Option<NodeId>>, text_ids: &mut Vec<(usize, NodeId)>, abs: &mut Vec<(usize, usize)>) -> Option<NodeId> {
        let c = self.computed[n].clone()?;
        if c.display == "none" { return None; }
        let mut kids = vec![];
        let mut any_block = false;
        let gen_before: Vec<usize> = self.generated.iter().enumerate().filter(|(_, g)| g.0 == n && g.1 == "before").map(|(i, _)| i).collect();
        let gen_after: Vec<usize> = self.generated.iter().enumerate().filter(|(_, g)| g.0 == n && g.1 == "after").map(|(i, _)| i).collect();
        for i in gen_before { if let Some(id) = self.gen_node(t, i) { gen_ids[i] = Some(id); let inl = inline_level(&self.generated[i].3); if !inl { any_block = true; } kids.push((id, inl)); } }
        let in_svg = self.nodes[n].svg;
        for ch in self.nodes[n].children.clone() {
            if in_svg { continue; } // an SVG's shapes are drawn in its viewport, not laid out (their boxes: svg_boxes)
            match self.nodes[ch].kind {
                Kind::Text => {
                    let txt = &self.nodes[ch].text;
                    if txt.trim().is_empty() && !c.white_space.starts_with("pre") { continue; }
                    let id = t.new_leaf_with_context(Style::default(), Leaf::Text(ch)).unwrap();
                    text_ids.push((ch, id));
                    kids.push((id, true));
                }
                Kind::Element => {
                    let Some(cc) = self.computed[ch].clone() else { continue };
                    if cc.display == "none" { continue; }
                    let Some(id) = self.build(t, ch, map, gen_ids, text_ids, abs) else { continue };
                    let cb = if cc.position == "fixed" { usize::MAX } else { self.containing_block(ch) };
                    if (cc.position == "absolute" || cc.position == "fixed") && cb != n {
                        abs.push((ch, cb));
                        // where it would have flowed: a box of no size in its place (not in a flex or grid parent,
                        // whose gaps it would add to; there the static position is the content box's start)
                        let st = t.style(id).unwrap();
                        let auto_axis = (st.inset.top.is_auto() && st.inset.bottom.is_auto()) || (st.inset.left.is_auto() && st.inset.right.is_auto());
                        if auto_axis && !c.display.contains("flex") && !c.display.contains("grid") {
                            let mark = t.new_leaf(Style { display: Display::Block, size: Size { width: length(0.0), height: length(0.0) }, ..Style::default() }).unwrap();
                            kids.push((mark, false));
                            self.static_marks.push((ch, mark));
                        }
                    } else if cc.position == "absolute" { kids.push((id, false)); } else { if !inline_level(&cc) { any_block = true; } kids.push((id, inline_level(&cc))); }
                }
                _ => {}
            }
        }
        for i in gen_after { if let Some(id) = self.gen_node(t, i) { gen_ids[i] = Some(id); let inl = inline_level(&self.generated[i].3); if !inl { any_block = true; } kids.push((id, inl)); } }
        let (mut st, calcs) = self.taffy_style(&c);
        if self.nodes[n].svg { svg_size(&self.nodes[n], &mut st); }
        // inline formatting, approximated: an all-inline block lays its children out in a wrapping row; mixed
        // content puts each inline run in an anonymous wrapping row
        let ids: Vec<NodeId> = if matches!(st.display, Display::Block) && !kids.is_empty() && !any_block {
            st.display = Display::Flex; st.flex_direction = FlexDirection::Row; st.flex_wrap = if c.white_space == "nowrap" { FlexWrap::NoWrap } else { FlexWrap::Wrap };
            st.align_items = AlignItems::FLEX_START;
            st.justify_content = match c.text_align.as_str() { "center" => JustifyContent::CENTER, "right" | "end" => JustifyContent::FLEX_END, _ => JustifyContent::FLEX_START };
            for (id, _) in &kids { let mut s = t.style(*id).unwrap().clone(); s.flex_shrink = if self_is_text(t, *id) { 1.0 } else { s.flex_shrink }; t.set_style(*id, s).unwrap(); }
            kids.iter().map(|k| k.0).collect()
        } else if matches!(st.display, Display::Block) && kids.iter().any(|k| k.1) {
            let mut out = vec![]; let mut run = vec![];
            let anon = |t: &mut TaffyTree<Leaf>, run: &mut Vec<NodeId>| { let id = t.new_with_children(Style { display: Display::Flex, flex_wrap: FlexWrap::Wrap, align_items: AlignItems::FLEX_START, ..Style::default() }, run).unwrap(); run.clear(); id };
            for (id, inl) in kids { if inl { run.push(id); } else { if !run.is_empty() { out.push(anon(t, &mut run)); } out.push(id); } }
            if !run.is_empty() { out.push(anon(t, &mut run)); }
            out
        } else { kids.iter().map(|k| k.0).collect() };
        let id = t.new_with_children(st, &ids).unwrap();
        if !calcs.is_empty() { self.calc_nodes.push((id, calcs, c.font_size, c.root_font_size)); }
        map[n] = Some(id);
        Some(id)
    }
    fn gen_node(&mut self, t: &mut TaffyTree<Leaf>, i: usize) -> Option<NodeId> {
        let c = self.generated[i].3.clone();
        if c.display == "none" { return None; }
        let (st, _) = self.taffy_style(&c);
        let text = self.generated[i].4.clone();
        Some(t.new_leaf_with_context(st, Leaf::Generated(text, c)).unwrap())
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
            ("width", &c.width), ("height", &c.height), ("min-width", &c.min_width), ("min-height", &c.min_height), ("max-width", &c.max_width), ("max-height", &c.max_height), ("flex-basis", &c.flex_basis)];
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
            inset: if c.position == "static" { Rect { top: LengthPercentageAuto::auto(), right: LengthPercentageAuto::auto(), bottom: LengthPercentageAuto::auto(), left: LengthPercentageAuto::auto() } } else { inset },
            size, min_size, max_size, margin,
            padding: Rect { top: lp(&c.padding[0]), right: lp(&c.padding[1]), bottom: lp(&c.padding[2]), left: lp(&c.padding[3]) },
            border: Rect { top: LengthPercentage::length(b[0] as f32), right: LengthPercentage::length(b[1] as f32), bottom: LengthPercentage::length(b[2] as f32), left: LengthPercentage::length(b[3] as f32) },
            flex_direction: match c.flex_direction.as_str() { "column" => FlexDirection::Column, "row-reverse" => FlexDirection::RowReverse, "column-reverse" => FlexDirection::ColumnReverse, _ => FlexDirection::Row },
            flex_wrap: match c.flex_wrap.as_str() { "wrap" => FlexWrap::Wrap, "wrap-reverse" => FlexWrap::WrapReverse, _ => FlexWrap::NoWrap },
            flex_grow: c.flex_grow as f32, flex_shrink: c.flex_shrink as f32, flex_basis,
            align_items: align_items(&c.align_items).unwrap_or(AlignItems::NORMAL), align_self: align_items(&c.align_self),
            justify_content: justify(&c.justify_content).unwrap_or(JustifyContent::NORMAL),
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
        for ch in self.nodes[n].children.iter().copied() {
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
enum Leaf { Text(usize), Generated(String, Computed) }
fn self_is_text(t: &TaffyTree<Leaf>, id: NodeId) -> bool { t.child_count(id) == 0 }

impl Tree for Page {
    fn parent(&self, n: usize) -> Option<usize> { self.nodes[n].parent.filter(|p| self.nodes[*p].kind == Kind::Element) }
    fn element_children(&self, n: usize) -> Vec<usize> { self.nodes[n].children.iter().copied().filter(|c| self.nodes[*c].kind == Kind::Element).collect() }
    fn tag(&self, n: usize) -> &str { &self.nodes[n].tag }
    fn attr(&self, n: usize, name: &str) -> Option<&str> { self.nodes[n].attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str()) }
    fn state(&self, n: usize, state: &str) -> bool {
        match state {
            "empty" => self.nodes[n].children.iter().all(|c| self.nodes[*c].kind == Kind::Comment || (self.nodes[*c].kind == Kind::Text && self.nodes[*c].text.is_empty())),
            "disabled" => Tree::attr(self, n, "disabled").is_some() || self.states.iter().any(|(k, s)| *k == n && s == state),
            "checked" => Tree::attr(self, n, "checked").is_some() || self.states.iter().any(|(k, s)| *k == n && s == state),
            "focus-within" => self.states.iter().any(|(k, s)| s == "focus" && self.contains(n, *k)),
            "hover" | "active" => self.states.iter().any(|(k, s)| s == state && self.contains(n, *k)),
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
fn collapse(t: &str, ws: &str) -> String { if ws.starts_with("pre") { t.to_string() } else { t.split_whitespace().collect::<Vec<_>>().join(" ") } }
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

#[cfg(test)]
mod tests {
    use super::*;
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
}

/// a shape's bounds in user units: [x0, y0, x1, y1]
fn shape_bounds(p: &Page, n: usize) -> Option<[f64; 4]> {
    let a = |k: &str| Tree::attr(p, n, k).and_then(|v| v.trim().parse::<f64>().ok());
    let pts: Vec<(f64, f64)> = match p.nodes[n].tag.as_str() {
        "path" => path_points(Tree::attr(p, n, "d")?),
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
