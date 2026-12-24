// Enter and exit transitions: what react-transition-group 4.4.5's Transition, CSSTransition and TransitionGroup do, as
// a state machine over time (no React, no DOM), so Material UI's Fade, Grow, Collapse, Slide, Zoom and its ripples run
// their phases on egui frames, and a translated Material UI's <Transition> answers the same statuses and callbacks in
// the same order. egui asks `progress(now)` each frame to animate, and `tick(now)` runs the callbacks whose timeout has
// passed (a frame stands for setTimeout: egui-stories rule A3). Held to the library running under react-dom by
// adapters/test/fixtures/ports/transition.ndjson (adapters/layout/record-transition.mjs; rust/ao-ui-adapters/tests/cases.rs).
// react-transition-group is BSD-3-Clause licensed (Copyright (c) 2018, React Community).
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status { Unmounted, Exited, Entering, Entered, Exiting }
impl Status {
    pub fn name(&self) -> &'static str { match self { Status::Unmounted => "unmounted", Status::Exited => "exited", Status::Entering => "entering", Status::Entered => "entered", Status::Exiting => "exiting" } }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event { Enter(bool), Entering(bool), Entered(bool), Exit, Exiting, Exited }
impl Event {
    pub fn name(&self) -> String { match self { Event::Enter(a) => format!("onEnter({a})"), Event::Entering(a) => format!("onEntering({a})"), Event::Entered(a) => format!("onEntered({a})"), Event::Exit => "onExit".into(), Event::Exiting => "onExiting".into(), Event::Exited => "onExited".into() } }
}

/// timeout: a number for all three, or {appear?, enter?, exit?} (appear falls back to enter); None = no timeout given
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Timeouts { pub appear: Option<f64>, pub enter: Option<f64>, pub exit: Option<f64> }
impl Timeouts { pub fn all(ms: f64) -> Timeouts { Timeouts { appear: Some(ms), enter: Some(ms), exit: Some(ms) } } }

#[derive(Clone, Debug)]
pub struct Props {
    pub shown: bool, pub appear: bool, pub enter: bool, pub exit: bool,
    pub mount_on_enter: bool, pub unmount_on_exit: bool,
    pub timeout: Timeouts,
    /// addEndListener given: the caller ends the phase itself (`end_phase`), with the timeout as a backstop when given
    pub end_listener: bool,
    /// CSSTransition's classNames: a prefix ("fade" -> fade-enter, fade-enter-active ...) or None for a plain Transition
    pub class_names: Option<String>,
}
impl Default for Props { fn default() -> Props { Props { shown: false, appear: false, enter: true, exit: true, mount_on_enter: false, unmount_on_exit: false, timeout: Timeouts::default(), end_listener: false, class_names: None } } }

#[derive(Clone, Copy, Debug, PartialEq)]
enum Next { Entered(bool), Exited }

/// One <Transition>. Each call answers the callbacks it ran, in order.
#[derive(Clone, Debug)]
pub struct Transition {
    pub props: Props,
    pub status: Status,
    appear_status: Option<Status>,
    /// the pending end of a phase: when it is due (None: when the caller ends it), and what it does
    pending: Option<(Option<f64>, Next)>,
    phase_start: f64,
    phase_len: Option<f64>,
    /// CSSTransition's classes on the node, in classList order
    pub classes: Vec<String>,
    applied: [[Option<String>; 3]; 3],
    /// a parent TransitionGroup still mounting (its children appear as it mounts)
    pub group_mounting: Option<bool>,
    timer_seq: u64,
}
fn flat(v: Vec<(u8, Event)>) -> Vec<Event> { v.into_iter().map(|(_, e)| e).collect() }
thread_local! { static TIMERS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
fn next_timer() -> u64 { TIMERS.with(|t| { let n = t.get() + 1; t.set(n); n }) }

impl Transition {
    pub fn new(props: Props) -> Transition { Transition::in_group(props, None) }
    /// a child of a TransitionGroup: one added after the group mounted enters as it mounts when `enter` is on (the
    /// group's context makes its appear the enter prop)
    pub fn in_group(props: Props, group_mounting: Option<bool>) -> Transition {
        let appear = if group_mounting == Some(false) { props.enter } else { props.appear };
        let (status, appear_status) = if props.shown { if appear { (Status::Exited, Some(Status::Entering)) } else { (Status::Entered, None) } }
            else if props.unmount_on_exit || props.mount_on_enter { (Status::Unmounted, None) } else { (Status::Exited, None) };
        Transition { props, status, appear_status, pending: None, phase_start: 0.0, phase_len: None, classes: vec![], applied: Default::default(), group_mounting, timer_seq: 0 }
    }
    /// componentDidMount
    pub fn mount(&mut self, now: f64) -> Vec<Event> { flat(self.mount_phased(now)) }
    /// the callbacks with their commit phase: 0 while mounting or updating (onEnter, onExit), 1 in the state update's
    /// callback after it (onEntering, onExiting, and onEntered/onExited when there is no transition); a group runs every
    /// child's phase 0 before any child's phase 1, as React commits them
    pub fn mount_phased(&mut self, now: f64) -> Vec<(u8, Event)> { let s = self.appear_status.take(); let mut out = vec![]; self.update_status(true, s, now, &mut out); out }
    /// new props (componentDidUpdate after getDerivedStateFromProps)
    pub fn set_props(&mut self, props: Props, now: f64) -> Vec<Event> { flat(self.set_props_phased(props, now)) }
    pub fn set_props_phased(&mut self, props: Props, now: f64) -> Vec<(u8, Event)> {
        if props.shown && self.status == Status::Unmounted { self.status = Status::Exited; }
        self.props = props;
        let next = if self.props.shown { if self.status != Status::Entering && self.status != Status::Entered { Some(Status::Entering) } else { None } }
            else if self.status == Status::Entering || self.status == Status::Entered { Some(Status::Exiting) } else { None };
        let mut out = vec![];
        self.update_status(false, next, now, &mut out);
        out
    }
    pub fn set_in(&mut self, shown: bool, now: f64) -> Vec<Event> { flat(self.set_in_phased(shown, now)) }
    pub fn set_in_phased(&mut self, shown: bool, now: f64) -> Vec<(u8, Event)> { let mut p = self.props.clone(); p.shown = shown; self.set_props_phased(p, now) }
    /// run the phase end that is due by `now` (a frame at or after its time)
    pub fn tick(&mut self, now: f64) -> Vec<Event> {
        let mut out = vec![];
        if let Some((Some(due), next)) = self.pending { if now >= due { self.pending = None; self.finish(next, now, &mut out); } }
        flat(out)
    }
    /// the caller's own end of the phase (addEndListener's done)
    pub fn end_phase(&mut self, now: f64) -> Vec<Event> { let mut out = vec![]; if let Some((_, next)) = self.pending.take() { self.finish(next, now, &mut out); } flat(out) }
    /// when the pending phase end is due, if a timer holds it, and the timer's order among timers made at that time
    pub fn due(&self) -> Option<f64> { self.pending.and_then(|(d, _)| d) }
    pub fn timer_order(&self) -> u64 { self.timer_seq }
    /// how far through its phase the transition is, 0 to 1 (1 when settled); egui animates with it
    pub fn progress(&self, now: f64) -> f64 {
        match self.status {
            Status::Entering | Status::Exiting => match self.phase_len { Some(l) if l > 0.0 => ((now - self.phase_start) / l).clamp(0.0, 1.0), _ => 0.0 },
            _ => 1.0,
        }
    }
    /// how shown the content is, 0 (gone) to 1 (fully in), for a fade or a grow
    pub fn shown_amount(&self, now: f64) -> f64 {
        match self.status { Status::Entered => 1.0, Status::Entering => self.progress(now), Status::Exiting => 1.0 - self.progress(now), _ => 0.0 }
    }
    pub fn rendered(&self) -> bool { self.status != Status::Unmounted }
    pub fn class_text(&self) -> String { self.classes.join(" ") }

    fn update_status(&mut self, mounting: bool, next: Option<Status>, now: f64, out: &mut Vec<(u8, Event)>) {
        match next {
            Some(n) => { self.pending = None; if n == Status::Entering { self.perform_enter(mounting, now, out) } else { self.perform_exit(now, out) } }
            None => if self.props.unmount_on_exit && self.status == Status::Exited { self.status = Status::Unmounted },
        }
    }
    fn perform_enter(&mut self, mounting: bool, now: f64, out: &mut Vec<(u8, Event)>) {
        let appearing = self.group_mounting.unwrap_or(mounting);
        let t = self.props.timeout;
        let ms = if appearing { t.appear.or(t.enter) } else { t.enter };
        if !mounting && !self.props.enter { self.status = Status::Entered; self.on(1, Event::Entered(appearing), out); return; }
        self.on(0, Event::Enter(appearing), out);
        self.status = Status::Entering;
        self.on(1, Event::Entering(appearing), out);
        self.wait(ms, Next::Entered(appearing), now);
    }
    fn perform_exit(&mut self, now: f64, out: &mut Vec<(u8, Event)>) {
        if !self.props.exit { self.status = Status::Exited; self.on(1, Event::Exited, out); if self.props.unmount_on_exit { self.status = Status::Unmounted; } return; }
        self.on(0, Event::Exit, out);
        self.status = Status::Exiting;
        self.on(1, Event::Exiting, out);
        self.wait(self.props.timeout.exit, Next::Exited, now);
    }
    /// onTransitionEnd: the end listener ends it, else the timeout, else the next turn (setTimeout 0)
    fn wait(&mut self, ms: Option<f64>, next: Next, now: f64) {
        self.phase_start = now;
        self.phase_len = ms;
        let due = match (ms, self.props.end_listener) { (None, false) => Some(now), (Some(m), _) => Some(now + m), (None, true) => None };
        self.pending = Some((due, next));
        self.timer_seq = next_timer();
    }
    fn finish(&mut self, next: Next, now: f64, out: &mut Vec<(u8, Event)>) {
        match next {
            Next::Entered(a) => { self.status = Status::Entered; self.on(0, Event::Entered(a), out); }
            Next::Exited => {
                self.status = Status::Exited;
                self.on(0, Event::Exited, out);
                // componentDidUpdate after the exited state: unmountOnExit takes the content away
                if self.props.unmount_on_exit { self.status = Status::Unmounted; }
            }
        }
        let _ = now;
    }

    // CSSTransition: each callback moves the node's classes, then the event is reported
    fn on(&mut self, phase: u8, e: Event, out: &mut Vec<(u8, Event)>) {
        if self.props.class_names.is_some() {
            match &e {
                Event::Enter(a) => { self.remove_classes(2); self.add_class(if *a { 0 } else { 1 }, 0); }
                Event::Entering(a) => self.add_class(if *a { 0 } else { 1 }, 1),
                Event::Entered(a) => { let t = if *a { 0 } else { 1 }; self.remove_classes(t); self.add_class(t, 2); }
                Event::Exit => { self.remove_classes(0); self.remove_classes(1); self.add_class(2, 0); }
                Event::Exiting => self.add_class(2, 1),
                Event::Exited => { self.remove_classes(2); self.add_class(2, 2); }
            }
        }
        out.push((phase, e));
    }
    fn class_name(&self, kind: usize, phase: usize) -> String {
        let prefix = self.props.class_names.clone().unwrap_or_default();
        let base = format!("{}{}", if prefix.is_empty() { String::new() } else { format!("{prefix}-") }, ["appear", "enter", "exit"][kind]);
        match phase { 0 => base, 1 => format!("{base}-active"), _ => format!("{base}-done") }
    }
    fn add_class(&mut self, kind: usize, phase: usize) {
        let mut name = self.class_name(kind, phase);
        if kind == 0 && phase == 2 { name = format!("{} {}", name, self.class_name(1, 2)); }
        self.applied[kind][phase] = Some(name.clone());
        for c in name.split(' ').filter(|c| !c.is_empty()) { if !self.classes.iter().any(|x| x == c) { self.classes.push(c.to_string()); } }
    }
    fn remove_classes(&mut self, kind: usize) {
        let names: Vec<String> = self.applied[kind].iter().flatten().cloned().collect();
        self.applied[kind] = Default::default();
        for n in names { for c in n.split(' ') { self.classes.retain(|x| x != c); } }
    }
}

// ---- TransitionGroup: which keyed children are drawn, in what order, and which are leaving ----------------------------
/// mergeChildMappings(prev, next): every key from both, in an order that keeps each list's own order, prev keys that
/// left placed before the next key that follows them in prev
pub fn merge_keys(prev: &[String], next: &[String]) -> Vec<String> {
    let in_next = |k: &String| next.contains(k);
    let mut pending: std::collections::HashMap<String, Vec<String>> = Default::default();
    let mut waiting: Vec<String> = vec![];
    for k in prev {
        if in_next(k) { if !waiting.is_empty() { pending.insert(k.clone(), std::mem::take(&mut waiting)); } }
        else { waiting.push(k.clone()); }
    }
    let mut out = vec![];
    for k in next {
        if let Some(before) = pending.get(k) { for b in before { if !out.contains(b) { out.push(b.clone()); } } }
        if !out.contains(k) { out.push(k.clone()); }
    }
    for w in waiting { if !out.contains(&w) { out.push(w); } }
    out
}

fn by_phase(v: Vec<(u8, String, Event)>) -> Vec<(String, Event)> {
    let mut out: Vec<(String, Event)> = v.iter().filter(|x| x.0 == 0).map(|x| (x.1.clone(), x.2.clone())).collect();
    out.extend(v.iter().filter(|x| x.0 != 0).map(|x| (x.1.clone(), x.2.clone())));
    out
}

/// A TransitionGroup: children by key; a removed child stays (shown = false) until its exit ends
#[derive(Clone, Debug)]
pub struct Group { pub children: Vec<(String, Transition)>, template: Props, mounted: bool }
impl Group {
    /// the first render: each child appears when `template.appear` (the group passes appear/enter/exit down)
    pub fn new(keys: &[String], template: Props) -> Group {
        let children = keys.iter().map(|k| { let mut p = template.clone(); p.shown = true; (k.clone(), Transition::in_group(p, Some(true))) }).collect();
        Group { children, template, mounted: false }
    }
    pub fn mount(&mut self, now: f64) -> Vec<(String, Event)> {
        let mut out = vec![];
        for (k, t) in &mut self.children { for (ph, e) in t.mount_phased(now) { out.push((ph, k.clone(), e)); } t.group_mounting = Some(false); }
        self.mounted = true;
        by_phase(out)
    }
    /// new children: kept ones stay, new ones enter, missing ones exit and leave when their exit ends
    pub fn set_keys(&mut self, keys: &[String], now: f64) -> Vec<(String, Event)> {
        let prev: Vec<String> = self.children.iter().map(|(k, _)| k.clone()).collect();
        let order = merge_keys(&prev, keys);
        let mut old: Vec<(String, Transition)> = std::mem::take(&mut self.children);
        let mut out = vec![];
        for k in order {
            let had = old.iter().position(|(x, _)| *x == k).map(|i| old.remove(i));
            let now_in = keys.contains(&k);
            match (had, now_in) {
                (None, true) => { let mut p = self.template.clone(); p.shown = true; let mut t = Transition::in_group(p, Some(false)); for (ph, e) in t.mount_phased(now) { out.push((ph, k.clone(), e)); } self.children.push((k, t)); }
                (Some((_, mut t)), shown) => { if t.props.shown != shown { for (ph, e) in t.set_in_phased(shown, now) { out.push((ph, k.clone(), e)); } } self.children.push((k, t)); }
                (None, false) => {}
            }
        }
        self.drop_exited();
        by_phase(out)
    }
    /// every timer due by `now`, in the order they come due (time, then the order they were set), each its own commit
    pub fn tick(&mut self, now: f64) -> Vec<(String, Event)> {
        let mut out = vec![];
        loop {
            let next = self.children.iter().enumerate().filter_map(|(i, (_, t))| t.due().filter(|d| *d <= now).map(|d| (d, t.timer_order(), i))).min_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)));
            let Some((_, _, i)) = next else { break };
            let (k, t) = &mut self.children[i];
            for e in t.tick(now) { out.push((k.clone(), e)); }
            self.drop_exited();
        }
        out
    }
    /// handleExited: a child that left and finished exiting is no longer drawn
    fn drop_exited(&mut self) { self.children.retain(|(_, t)| t.props.shown || t.status != Status::Exited && t.status != Status::Unmounted); }
    pub fn statuses(&self) -> Vec<(String, Status)> { self.children.iter().map(|(k, t)| (k.clone(), t.status)).collect() }
    pub fn keys(&self) -> Vec<String> { self.children.iter().map(|(k, _)| k.clone()).collect() }
}
