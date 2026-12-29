// One drag-on-a-tree engine for every shell: the Rust side of tree-drag.bpmn (convert/src/steps/writers/rust-js/
// tree-drag.mjs), step for step. A shell feeds it a person's pointer and keys, with the target under the pointer (its
// kind, its path from the root and its box) and two answers, can_drag and can_drop; the engine keeps the drag's phase
// and says once per drag step, never per frame, what changed:
//   notices  begin, publish, hover, leave, drop, cancel, end (the HTML5 backend's order: begin past the threshold,
//            publish on the next move, hover when the target or its zone changes, on release drop + end or cancel + end)
//   result   the drop a target took when the pointer was let go (can_drop is asked again then; refused = a cancel)
//   marks    the branches the drop changed, for tree.invalidate: the old parent, the new parent, their deepest shared
//            ancestor; everything else keeps its styles, boxes and paint
// The pointer's direction is a drop-zone input; keys are one more input source (Space or Enter begins and drops, the
// arrows hover the next or previous target in drawing order, Escape cancels). Where to drop is drop-zone.dmn, written
// below as drop_zone() by tree-drag.mjs --write. convert/test/tree-drag.test.mjs plays the same cases on the BPMN and
// here and holds the two equal. No egui or page types: react-dnd's manager (adapters/dnd.rs) and the page layer's HTML
// drag (adapters/page_input.rs) both drive it.
// What react-dnd's HTML5 backend does is kept, so a shell driving it behaves as the original (tree-drag.mjs header):
// the drag begins on the innermost source under the press that can drag (press_from), every target under the pointer
// is hovered, outermost first, and each that takes it drops, innermost first (moved_in, drops), hover_each hovers on
// every move as dragover does, a release that says where it is hovers there first (release_at), and an arrow past
// the first or last target hovers nothing.

/// CSS px a press must move before a drag begins (tree-drag.mjs THRESHOLD)
pub const THRESHOLD: f64 = 4.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Target { pub id: String, pub kind: String, pub path: Vec<String>, pub rect: Option<(f64, f64, f64, f64)> }

#[derive(Clone, Debug, PartialEq)]
pub struct Dropped { pub source: String, pub target: String, pub zone: Option<String> }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase { Idle, Pressed, Dragging }

#[derive(Clone, Debug)]
pub struct TreeDrag {
    pub phase: Phase,
    source: Option<String>,
    source_path: Vec<String>,
    start: (f64, f64),
    last: (f64, f64),
    dir: &'static str,
    keys: bool,
    published: bool,
    over: Option<(String, Vec<String>)>,
    /// every target under the pointer at the last hover, outermost first (over is the innermost)
    stack: Vec<Target>,
    pub zone: Option<String>,
    /// hover on every move, as dragover does, not only when the target or zone changed
    pub hover_each: bool,
    /// the targets the last step hovered, outermost first
    pub hovered: Vec<String>,
    /// the targets the last drop dropped on, innermost first (result is the first)
    pub drops: Vec<String>,
    kix: Option<usize>,
    /// every notice so far; a shell reads the ones a step added (`notices[before..]`)
    pub notices: Vec<&'static str>,
    pub result: Option<Dropped>,
    pub marks: Vec<String>,
}

impl Default for TreeDrag {
    fn default() -> Self {
        TreeDrag { phase: Phase::Idle, source: None, source_path: vec![], start: (0.0, 0.0), last: (0.0, 0.0), dir: "none", keys: false,
            published: false, over: None, stack: vec![], zone: None, hover_each: false, hovered: vec![], drops: vec![], kix: None, notices: vec![], result: None, marks: vec![] }
    }
}

fn is_drop_key(k: &str) -> bool { k == " " || k == "Enter" }
fn is_arrow(k: &str) -> bool { matches!(k, "ArrowDown" | "ArrowUp" | "ArrowRight" | "ArrowLeft") }

impl TreeDrag {
    pub fn new() -> Self { Self::default() }
    /// the target hovered now, if any
    pub fn over(&self) -> Option<&str> { self.over.as_ref().map(|(id, _)| id.as_str()) }
    pub fn source(&self) -> Option<&str> { self.source.as_deref() }
    pub fn dragging(&self) -> bool { self.phase == Phase::Dragging }

    fn reset(&mut self) {
        self.phase = Phase::Idle; self.source = None; self.source_path.clear(); self.over = None; self.zone = None; self.stack.clear();
        self.published = false; self.keys = false; self.kix = None;
    }
    fn publish(&mut self) { if !self.published { self.published = true; self.notices.push("publish"); } }
    fn prev_for(&self, id: &str) -> Option<&str> { if self.over() == Some(id) { self.zone.as_deref() } else { None } }

    /// pointer.down on `target` (its path runs from the root to it)
    pub fn press(&mut self, target: &str, path: &[String], x: f64, y: f64, button: u8, can_drag: impl FnOnce(&str) -> bool) {
        let mut ask = Some(can_drag);
        self.press_from(&[(target, path)], x, y, button, |id| ask.take().map_or(false, |f| f(id)));
    }

    /// pointer.down over several parts (innermost first): the drag is held on the first that can drag
    pub fn press_from(&mut self, sources: &[(&str, &[String])], x: f64, y: f64, button: u8, mut can_drag: impl FnMut(&str) -> bool) {
        self.hovered.clear();
        if self.phase != Phase::Idle || button != 0 { return; }
        let Some((target, path)) = sources.iter().find(|(id, _)| can_drag(id)) else { return };
        self.phase = Phase::Pressed; self.source = Some(target.to_string()); self.source_path = path.to_vec();
        self.start = (x, y); self.last = (x, y); self.keys = false;
    }

    /// pointer.move, with the target under the pointer
    pub fn moved(&mut self, x: f64, y: f64, over: Option<&Target>) {
        self.moved_in(x, y, over.map(std::slice::from_ref).unwrap_or(&[]));
    }

    /// where the pointer is: which way it goes, the targets under it (outermost first), a hover when they or the
    /// innermost one's zone changed (or always, with hover_each), a leave when it left them all
    fn look(&mut self, x: f64, y: f64, under: &[Target]) {
        self.dir = if y > self.last.1 { "down" } else if y < self.last.1 { "up" } else if x > self.last.0 { "right" } else if x < self.last.0 { "left" } else { self.dir };
        self.last = (x, y);
        match under.last() {
            Some(t) => {
                let (fx, fy) = match t.rect { Some((rx, ry, w, h)) => ((x - rx) / w, (y - ry) / h), None => self.dir_fractions() };
                let candidate = drop_zone(&t.kind, fx, fy, self.dir, self.prev_for(&t.id));
                let same_stack = under.len() == self.stack.len() && under.iter().zip(&self.stack).all(|(a, b)| a.id == b.id);
                if self.hover_each || self.over() != Some(t.id.as_str()) || candidate != self.zone || !same_stack {
                    self.over = Some((t.id.clone(), t.path.clone())); self.zone = candidate; self.stack = under.to_vec();
                    self.hovered = under.iter().map(|t| t.id.clone()).collect(); self.notices.push("hover");
                }
            }
            None => if self.over.is_some() { self.over = None; self.zone = None; self.stack.clear(); self.notices.push("leave"); },
        }
    }

    /// pointer.move, with every target under the pointer, outermost first
    pub fn moved_in(&mut self, x: f64, y: f64, under: &[Target]) {
        self.hovered.clear();
        match self.phase {
            Phase::Pressed => {
                if (x - self.start.0).abs() + (y - self.start.1).abs() >= THRESHOLD {
                    self.phase = Phase::Dragging; self.published = false; self.notices.push("begin");
                }
            }
            Phase::Dragging => { self.publish(); self.look(x, y, under); }
            Phase::Idle => {}
        }
    }

    fn dir_fractions(&self) -> (f64, f64) { (if self.dir == "right" { 1.0 } else { 0.0 }, if self.dir == "down" { 1.0 } else { 0.0 }) }

    /// pointer.up
    pub fn release(&mut self, can_drop: impl FnMut(&str, &str, Option<&str>) -> bool) {
        self.hovered.clear();
        match self.phase {
            Phase::Pressed => self.reset(),
            Phase::Dragging if self.over.is_some() => self.finish(can_drop),
            Phase::Dragging => self.cancel(),
            Phase::Idle => {}
        }
    }

    /// pointer.up where the pointer is (every target under it, outermost first): the browser's last dragover hovers
    /// there first when that changed, so can_drop sees the target it drops on
    pub fn release_at(&mut self, x: f64, y: f64, under: &[Target], can_drop: impl FnMut(&str, &str, Option<&str>) -> bool) {
        self.hovered.clear();
        if self.phase != Phase::Dragging { return self.release(can_drop); }
        self.look(x, y, under);
        if self.over.is_some() { self.finish(can_drop) } else { self.cancel() }
    }

    /// key.down; `target` is the focused part (for Space or Enter to begin), `targets` every target in drawing order
    pub fn key(&mut self, key: &str, target: Option<(&str, &[String])>, targets: &[Target], can_drag: impl FnOnce(&str) -> bool, can_drop: impl FnMut(&str, &str, Option<&str>) -> bool) {
        self.hovered.clear();
        if self.phase == Phase::Idle && is_drop_key(key) {
            let Some((id, path)) = target else { return };
            if !can_drag(id) { return; }
            self.phase = Phase::Dragging; self.keys = true; self.source = Some(id.to_string()); self.source_path = path.to_vec();
            self.published = false; self.kix = targets.iter().position(|t| t.id == id).map(|i| i + 1);
            self.notices.push("begin");
        } else if self.dragging() && self.keys && is_arrow(key) {
            self.publish();
            self.dir = match key { "ArrowDown" => "down", "ArrowUp" => "up", "ArrowRight" => "right", _ => "left" };
            let step: isize = if self.dir == "down" || self.dir == "right" { 1 } else { -1 };
            // past the first or last target: nothing is hovered, nothing moves
            // a source outside every target: forward goes to the first target, back to the last
            let k = match self.kix { Some(k) => k as isize + step, None if step > 0 => 1, None => targets.len() as isize };
            if k < 1 || k > targets.len() as isize { return; }
            let k = k as usize;
            self.kix = Some(k);
            let t = &targets[k - 1];
            let (fx, fy) = self.dir_fractions();
            let candidate = drop_zone(&t.kind, fx, fy, self.dir, self.prev_for(&t.id));
            self.over = Some((t.id.clone(), t.path.clone())); self.zone = candidate; self.stack = vec![t.clone()];
            self.hovered = vec![t.id.clone()]; self.notices.push("hover");
        } else if self.dragging() && self.keys && is_drop_key(key) {
            if self.over.is_some() { self.finish(can_drop) } else { self.cancel() }
        } else if self.dragging() && key == "Escape" {
            self.cancel();
        }
    }

    fn finish(&mut self, mut can_drop: impl FnMut(&str, &str, Option<&str>) -> bool) {
        let (source, (over, over_path)) = (self.source.clone().unwrap_or_default(), self.over.clone().unwrap_or_default());
        // every target under the pointer, innermost first; each that takes it drops
        let queue: Vec<(String, Vec<String>)> = if self.stack.is_empty() { vec![(over.clone(), over_path.clone())] } else { self.stack.iter().rev().map(|t| (t.id.clone(), t.path.clone())).collect() };
        let accepted: Vec<(String, Vec<String>)> = queue.into_iter().filter(|(id, _)| can_drop(&source, id, self.zone.as_deref())).collect();
        let Some((took, took_path)) = accepted.first().cloned() else { return self.cancel() };
        self.drops = accepted.iter().map(|(id, _)| id.clone()).collect();
        let zone = if took == over { self.zone.clone() } else { None };
        self.result = Some(Dropped { source, target: took.clone(), zone: zone.clone() });
        let parent = |p: &[String]| if p.len() >= 2 { Some(p[p.len() - 2].clone()) } else { None };
        let old_parent = parent(&self.source_path);
        let new_parent = if took == over && matches!(zone.as_deref(), Some("inside") | Some("center")) { Some(took) } else { parent(&took_path) };
        let shared = self.source_path.iter().filter(|x| took_path.contains(x)).last().cloned();
        let mut marks: Vec<String> = vec![];
        for m in [old_parent, new_parent, shared].into_iter().flatten() { if !marks.contains(&m) { marks.push(m); } }
        self.marks = marks;
        self.notices.push("drop"); self.notices.push("end");
        self.reset();
    }

    fn cancel(&mut self) {
        self.result = None; self.marks.clear(); self.drops.clear();
        self.notices.push("cancel"); self.notices.push("end");
        self.reset();
    }
}

// ---- drop-zone.dmn (written by node convert/src/steps/writers/rust-js/tree-drag.mjs --write) ----
/// where a drag over a target would drop (drop-zone.dmn, first rule that matches)
pub fn drop_zone(kind: &str, fx: f64, fy: f64, dir: &str, prev: Option<&str>) -> Option<String> {
    if kind == "list-item" && fy < 0.5 && dir == "down" && prev.is_some() { return prev.map(str::to_string); } // drop_zone_r0
    if kind == "list-item" && fy >= 0.5 && dir == "up" && prev.is_some() { return prev.map(str::to_string); } // drop_zone_r1
    if kind == "list-item" && fy < 0.5 { return Some("before".to_string()); } // drop_zone_r2
    if kind == "list-item" && fy >= 0.5 { return Some("after".to_string()); } // drop_zone_r3
    if kind == "row-item" && fx < 0.5 && dir == "right" && prev.is_some() { return prev.map(str::to_string); } // drop_zone_r4
    if kind == "row-item" && fx >= 0.5 && dir == "left" && prev.is_some() { return prev.map(str::to_string); } // drop_zone_r5
    if kind == "row-item" && fx < 0.5 { return Some("before".to_string()); } // drop_zone_r6
    if kind == "row-item" && fx >= 0.5 { return Some("after".to_string()); } // drop_zone_r7
    if kind == "tree-node" && fy < 0.25 { return Some("before".to_string()); } // drop_zone_r8
    if kind == "tree-node" && fy > 0.75 { return Some("after".to_string()); } // drop_zone_r9
    if kind == "tree-node" { return Some("inside".to_string()); } // drop_zone_r10
    if kind == "container" { return Some("inside".to_string()); } // drop_zone_r11
    if kind == "panel" && fx < 0.2 { return Some("split-left".to_string()); } // drop_zone_r12
    if kind == "panel" && fx > 0.8 { return Some("split-right".to_string()); } // drop_zone_r13
    if kind == "panel" && fy < 0.2 { return Some("split-top".to_string()); } // drop_zone_r14
    if kind == "panel" && fy > 0.8 { return Some("split-bottom".to_string()); } // drop_zone_r15
    if kind == "panel" { return Some("center".to_string()); } // drop_zone_r16
    None
}
// ---- end drop-zone.dmn ----
