// Where a popup goes: what @popperjs/core 2.11.8 answers for a reference box, a popup size and the area it must stay in
// (placement with offset, flip, preventOverflow, arrow and hide, run in Popper's own modifier order), so menus, selects
// and tooltips drawn by egui sit where Material UI's sit, and a translated Material UI's createPopper gets the same
// numbers with no DOM. Popper reads boxes from the DOM; here the caller hands them in (egui has them: the anchor
// widget's rect, the popup's measured size, the screen). Held to Popper running in Chromium by
// adapters/test/fixtures/ports/popper.ndjson (adapters/layout/record-popper.mjs; rust/ao-ui-adapters/tests/cases.rs).
// Popper is MIT licensed (Copyright (c) 2019 Federico Zivolo).
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect { pub x: f64, pub y: f64, pub width: f64, pub height: f64 }
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Sides { pub top: f64, pub right: f64, pub bottom: f64, pub left: f64 }
impl Sides { pub fn all(n: f64) -> Sides { Sides { top: n, right: n, bottom: n, left: n } } fn get(&self, s: &str) -> f64 { match s { "top" => self.top, "right" => self.right, "bottom" => self.bottom, _ => self.left } } }

#[derive(Clone, Debug)]
pub struct Options {
    pub placement: String,
    /// [skidding, distance] (the offset modifier); [0, 0] when not used
    pub offset: [f64; 2],
    pub flip: Option<Flip>,
    pub prevent_overflow: Option<Prevent>,
    /// the arrow's size and padding, when the popup has one
    pub arrow: Option<(f64, f64, Sides)>,
}
#[derive(Clone, Debug)]
pub struct Flip { pub fallback: Option<Vec<String>>, pub flip_variations: bool, pub padding: Sides, pub main_axis: bool, pub alt_axis: bool, pub allowed_auto: Option<Vec<String>> }
impl Default for Flip { fn default() -> Flip { Flip { fallback: None, flip_variations: true, padding: Sides::default(), main_axis: true, alt_axis: true, allowed_auto: None } } }
#[derive(Clone, Debug)]
pub struct Prevent { pub padding: Sides, pub main_axis: bool, pub alt_axis: bool, pub tether: bool, pub tether_offset: (f64, f64) }
impl Default for Prevent { fn default() -> Prevent { Prevent { padding: Sides::default(), main_axis: true, alt_axis: false, tether: true, tether_offset: (0.0, 0.0) } } }
impl Default for Options {
    /// createPopper's defaults: placement bottom, flip and preventOverflow on with their defaults, no offset
    fn default() -> Options { Options { placement: "bottom".into(), offset: [0.0, 0.0], flip: Some(Flip::default()), prevent_overflow: Some(Prevent::default()), arrow: None } }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub placement: String,
    /// the popup's top-left corner (unrounded; Popper's computeStyles rounds to device pixels when it writes)
    pub x: f64,
    pub y: f64,
    /// the arrow's offset along the popup's side (x for top/bottom, y for left/right) and how far it is from centred
    pub arrow: Option<(f64, f64)>,
    pub reference_hidden: bool,
    pub escaped: bool,
}

const BASE: [&str; 4] = ["top", "bottom", "right", "left"];
pub fn all_placements() -> Vec<String> {
    let mut v = vec![];
    for p in BASE.iter().chain(["auto"].iter()) { v.push(p.to_string()); v.push(format!("{p}-start")); v.push(format!("{p}-end")); }
    v
}
fn variation_placements() -> Vec<String> { BASE.iter().flat_map(|p| [format!("{p}-start"), format!("{p}-end")]).collect() }
pub fn base(p: &str) -> &str { p.split('-').next().unwrap_or(p) }
pub fn variation(p: &str) -> &str { p.split_once('-').map(|(_, v)| v).unwrap_or("") }
fn main_axis(b: &str) -> char { if b == "top" || b == "bottom" { 'x' } else { 'y' } }
pub fn opposite(p: &str) -> String { p.split('-').map(|w| match w { "left" => "right", "right" => "left", "bottom" => "top", "top" => "bottom", o => o }).collect::<Vec<_>>().join("-") }
pub fn opposite_variation(p: &str) -> String { p.split('-').map(|w| match w { "start" => "end", "end" => "start", o => o }).collect::<Vec<_>>().join("-") }
fn get(r: &Rect, k: char) -> f64 { if k == 'x' { r.x } else { r.y } }
fn len(r: &Rect, k: char) -> f64 { if k == 'x' { r.width } else { r.height } }
fn within(lo: f64, v: f64, hi: f64) -> f64 { lo.max(v.min(hi)) }

/// computeOffsets: where the popup's corner goes for a placement, before any modifier
pub fn compute_offsets(reference: &Rect, w: f64, h: f64, placement: &str) -> (f64, f64) {
    let b = base(placement);
    let (cx, cy) = (reference.x + reference.width / 2.0 - w / 2.0, reference.y + reference.height / 2.0 - h / 2.0);
    let (mut x, mut y) = match b { "top" => (cx, reference.y - h), "bottom" => (cx, reference.y + reference.height), "right" => (reference.x + reference.width, cy), "left" => (reference.x - w, cy), _ => (reference.x, reference.y) };
    // Popper's main axis is x for top and bottom, else y: an auto placement's variation shifts it along y
    {
        let axis = main_axis(b);
        let d = len(reference, axis) / 2.0 - if axis == 'x' { w } else { h } / 2.0;
        let shift = match variation(placement) { "start" => -d, "end" => d, _ => 0.0 };
        if axis == 'x' { x += shift } else { y += shift }
    }
    (x, y)
}
/// distanceAndSkiddingToXY: the offset modifier's shift for a placement
fn offset_xy(placement: &str, off: [f64; 2]) -> (f64, f64) {
    let b = base(placement);
    let invert = if b == "left" || b == "top" { -1.0 } else { 1.0 };
    let (skid, dist) = (off[0], off[1] * invert);
    if b == "left" || b == "right" { (dist, skid) } else { (skid, dist) }
}

struct State<'a> { reference: Rect, w: f64, h: f64, boundary: Rect, opts: &'a Options }
impl State<'_> {
    /// detectOverflow for the popup at a placement (positive = past that side of the boundary), with the offset applied
    fn overflow(&self, placement: &str, padding: &Sides) -> Sides {
        let (x, y) = compute_offsets(&self.reference, self.w, self.h, placement);
        let el = Rect { x, y, width: self.w, height: self.h };
        let b = &self.boundary;
        let mut o = Sides { top: b.y - el.y + padding.top, bottom: (el.y + el.height) - (b.y + b.height) + padding.bottom, left: b.x - el.x + padding.left, right: (el.x + el.width) - (b.x + b.width) + padding.right };
        let (ox, oy) = offset_xy(placement, self.opts.offset);
        o.top -= oy; o.bottom += oy; o.left -= ox; o.right += ox;
        o
    }
    fn overflow_of(&self, el: &Rect, padding: &Sides) -> Sides {
        let b = &self.boundary;
        Sides { top: b.y - el.y + padding.top, bottom: (el.y + el.height) - (b.y + b.height) + padding.bottom, left: b.x - el.x + padding.left, right: (el.x + el.width) - (b.x + b.width) + padding.right }
    }
    fn auto_placements(&self, placement: &str, f: &Flip) -> Vec<String> {
        let v = variation(placement);
        let ps: Vec<String> = if !v.is_empty() { if f.flip_variations { variation_placements() } else { variation_placements().into_iter().filter(|p| variation(p) == v).collect() } } else { BASE.iter().map(|s| s.to_string()).collect() };
        let allowed: Vec<String> = match &f.allowed_auto { Some(a) => { let x: Vec<String> = ps.iter().filter(|p| a.contains(p)).cloned().collect(); if x.is_empty() { ps.clone() } else { x } } None => ps.clone() };
        let mut scored: Vec<(String, f64)> = allowed.into_iter().map(|p| { let o = self.overflow(&p, &f.padding).get(base(&p)); (p, o) }).collect();
        scored.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        scored.into_iter().map(|(p, _)| p).collect()
    }
    fn flip(&self, f: &Flip, current: &str) -> String {
        let preferred = self.opts.placement.as_str();
        let b = base(preferred);
        let fallbacks = match &f.fallback {
            Some(fb) => fb.clone(),
            None => if b == preferred || !f.flip_variations { vec![opposite(preferred)] } else if b == "auto" { vec![] } else { let o = opposite(preferred); vec![opposite_variation(preferred), o.clone(), opposite_variation(&o)] },
        };
        let mut placements = vec![];
        for p in std::iter::once(preferred.to_string()).chain(fallbacks) { if base(&p) == "auto" { placements.extend(self.auto_placements(&p, f)); } else { placements.push(p); } }
        let mut checks_map: Vec<(String, Vec<bool>)> = vec![];
        let mut first = placements.first().cloned().unwrap_or_else(|| current.to_string());
        let mut fallback_checks = true;
        for p in &placements {
            let pb = base(p);
            let start = variation(p) == "start";
            let vertical = pb == "top" || pb == "bottom";
            let o = self.overflow(p, &f.padding);
            let mut main_var = if vertical { if start { "right" } else { "left" } } else if start { "bottom" } else { "top" }.to_string();
            let (rl, pl) = if vertical { (self.reference.width, self.w) } else { (self.reference.height, self.h) };
            if rl > pl { main_var = opposite(&main_var); }
            let alt_var = opposite(&main_var);
            let mut checks = vec![];
            if f.main_axis { checks.push(o.get(pb) <= 0.0); }
            if f.alt_axis { checks.push(o.get(&main_var) <= 0.0); checks.push(o.get(&alt_var) <= 0.0); }
            if checks.iter().all(|c| *c) { first = p.clone(); fallback_checks = false; break; }
            checks_map.push((p.clone(), checks));
        }
        if fallback_checks {
            let n = if f.flip_variations { 3 } else { 1 };
            'outer: for i in (1..=n).rev() {
                for p in &placements {
                    if let Some((_, c)) = checks_map.iter().find(|(q, _)| q == p) { if c.iter().take(i).all(|x| *x) { first = p.clone(); break 'outer; } }
                }
            }
        }
        first
    }
}

/// Popper's place for a popup of size (w, h) at `reference`, kept inside `boundary` (the viewport and clipping parents)
pub fn place(reference: Rect, w: f64, h: f64, boundary: Rect, opts: &Options) -> Placed {
    let st = State { reference, w, h, boundary, opts };
    let mut placement = opts.placement.clone();
    let mut flip_skip = false;
    loop {
        let (mut x, mut y) = compute_offsets(&reference, w, h, &placement);
        let (ox, oy) = offset_xy(&placement, opts.offset);
        x += ox; y += oy;
        if let (Some(f), false) = (&opts.flip, flip_skip) {
            let chosen = st.flip(f, &placement);
            if chosen != placement { placement = chosen; flip_skip = true; continue; }
        }
        let b = base(&placement).to_string();
        let var = variation(&placement).to_string();
        let mut prevented = (0.0, 0.0);
        if let Some(pv) = &opts.prevent_overflow {
            let ov = st.overflow(&placement, &pv.padding);
            let axis = main_axis(&b);
            let alt = if axis == 'x' { 'y' } else { 'x' };
            let off_state = offset_xy(&placement, opts.offset);
            let off_of = |k: char| if k == 'x' { off_state.0 } else { off_state.1 };
            let popper = Rect { x: 0.0, y: 0.0, width: w, height: h };
            if pv.main_axis {
                let (main_side, alt_side) = if axis == 'y' { ("top", "bottom") } else { ("left", "right") };
                let offset = if axis == 'x' { x } else { y };
                let (min, max) = (offset + ov.get(main_side), offset - ov.get(alt_side));
                let additive = if pv.tether { -len(&popper, axis) / 2.0 } else { 0.0 };
                let min_len = if var == "start" { len(&reference, axis) } else { len(&popper, axis) };
                let max_len = if var == "start" { -len(&popper, axis) } else { -len(&reference, axis) };
                let arrow_len = match (&opts.arrow, pv.tether) { (Some((aw, ah, _)), true) => within(0.0, len(&reference, axis), if axis == 'x' { *aw } else { *ah }), _ => 0.0 };
                let tm = pv.tether_offset.0;
                let min_offset = if var.is_empty() { len(&reference, axis) / 2.0 - additive - arrow_len - tm } else { min_len - arrow_len - tm };
                let max_offset = if var.is_empty() { -len(&reference, axis) / 2.0 + additive + arrow_len + tm } else { max_len + arrow_len + tm };
                let tether_min = offset + min_offset - off_of(axis);
                let tether_max = offset + max_offset - off_of(axis);
                let p = within(if pv.tether { min.min(tether_min) } else { min }, offset, if pv.tether { max.max(tether_max) } else { max });
                if axis == 'x' { prevented.0 = p - x; x = p; } else { prevented.1 = p - y; y = p; }
            }
            if pv.alt_axis {
                let (main_side, alt_side) = if axis == 'x' { ("top", "bottom") } else { ("left", "right") };
                let offset = if alt == 'x' { x } else { y };
                let (min, max) = (offset + ov.get(main_side), offset - ov.get(alt_side));
                let origin = b == "top" || b == "left";
                let ta = pv.tether_offset.1;
                let tmin = if origin { min } else { offset - len(&reference, alt) - len(&popper, alt) - off_of(alt) + ta };
                let tmax = if origin { offset + len(&reference, alt) + len(&popper, alt) - off_of(alt) - ta } else { max };
                let p = if pv.tether && origin { let v = if offset < tmin { tmin } else { offset }; if v > tmax { tmax } else { v } } else { within(if pv.tether { tmin } else { min }, offset, if pv.tether { tmax } else { max }) };
                if alt == 'x' { prevented.0 = p - x; x = p; } else { prevented.1 = p - y; y = p; }
            }
        }
        // arrow: centred on the reference, kept inside the popup by its padding
        let arrow = opts.arrow.as_ref().map(|(aw, ah, pad)| {
            let axis = main_axis(&b);
            let vertical = b == "left" || b == "right";
            let l = if vertical { 'y' } else { 'x' };
            let alen = if l == 'x' { *aw } else { *ah };
            let (pos, rlen, plen) = (if axis == 'x' { x } else { y }, len(&reference, l), if l == 'x' { w } else { h });
            let end_diff = rlen + get(&reference, axis) - pos - plen;
            let start_diff = pos - get(&reference, axis);
            let client = plen;
            let centre_to_ref = end_diff / 2.0 - start_diff / 2.0;
            let (min_p, max_p) = if axis == 'y' { (pad.top, pad.bottom) } else { (pad.left, pad.right) };
            let center = client / 2.0 - alen / 2.0 + centre_to_ref;
            let o = within(min_p, center, client - alen - max_p);
            (o, o - center)
        });
        // hide: is the reference out of view, has the popup escaped its boundary
        let none = Sides::default();
        let ro = st.overflow_of(&reference, &none);
        let side = |o: &Sides, r: &Rect, pr: (f64, f64)| Sides { top: o.top - r.height - pr.1, right: o.right - r.width + pr.0, bottom: o.bottom - r.height + pr.1, left: o.left - r.width - pr.0 };
        let clipped = |s: &Sides| s.top >= 0.0 || s.right >= 0.0 || s.bottom >= 0.0 || s.left >= 0.0;
        let rc = side(&ro, &reference, (0.0, 0.0));
        let po = st.overflow(&placement, &none);
        let pe = side(&po, &Rect { x: 0.0, y: 0.0, width: w, height: h }, prevented);
        return Placed { placement, x, y, arrow, reference_hidden: clipped(&rc), escaped: clipped(&pe) };
    }
}
