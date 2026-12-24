//! `EditorView.theme(spec, {dark})` as a small style resolver: selectors of the shapes CodeMirror themes use
//! (`&`, `&.cm-editor.cm-focused.invalid`, `&.cm-editor:hover`, `& .cm-content`, `&.cm-focused .cm-cursor`,
//! `& ::selection`, comma lists) matched against the editor's parts, with CSS's rule: higher specificity wins, then the
//! later rule. CodeMirror mounts its base theme first and the themes after it, last facet value first, so a theme
//! with higher precedence comes later and wins a tie. The base rules that touch what we draw are kept here
//! (from @codemirror/view's `baseTheme$1`). Colour, caret colour and line height inherit from the parent part.

use crate::css::{self, Outline, Rgba};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Any,
    Light,
    Dark,
}

#[derive(Clone, Debug)]
struct Compound {
    classes: Vec<String>,
    hover: bool,
    selection: bool,
}

#[derive(Clone, Debug)]
struct Selector {
    mode: Mode,
    root: Compound,
    descendants: Vec<Compound>,
}

impl Selector {
    fn specificity(&self) -> usize {
        let c = |x: &Compound| x.classes.len() + x.hover as usize;
        // `&` is the theme's scope class; `&light`/`&dark` stand for the mode class instead of it (`.ͼ2 .cm-content`)
        1 + c(&self.root) + self.descendants.iter().map(c).sum::<usize>()
    }
}

#[derive(Clone, Debug)]
struct Rule {
    selectors: Vec<Selector>,
    props: Vec<(String, String)>,
}

#[derive(Clone, Debug)]
pub struct Theme {
    rules: Vec<Rule>,
    pub dark: bool,
}

fn parse_compound(s: &str) -> Option<Compound> {
    let mut c = Compound { classes: vec![], hover: false, selection: false };
    if s == "::selection" {
        c.selection = true;
        return Some(c);
    }
    let (body, pseudo) = match s.find(':') {
        Some(i) => (&s[..i], Some(&s[i..])),
        None => (s, None),
    };
    match pseudo {
        None => {}
        Some(":hover") => c.hover = true,
        Some(_) => return None,
    }
    for part in body.split('.').skip(1) {
        if part.is_empty() {
            return None;
        }
        c.classes.push(part.to_string());
    }
    if !body.is_empty() && !body.starts_with('.') {
        return None;
    }
    Some(c)
}

fn parse_selector(s: &str, base: bool) -> Result<Selector, String> {
    let s = s.trim();
    let bad = || format!("Unsupported selector: {s}");
    let rest = s.strip_prefix('&').ok_or_else(bad)?;
    let (mode, rest) = if let Some(r) = rest.strip_prefix("light") {
        (Mode::Light, r)
    } else if let Some(r) = rest.strip_prefix("dark") {
        (Mode::Dark, r)
    } else {
        (Mode::Any, rest)
    };
    if mode != Mode::Any && !base {
        return Err(format!("Unsupported selector: &{}", if mode == Mode::Light { "light" } else { "dark" }));
    }
    let mut parts = rest.split_whitespace();
    let (root, descendants) = if rest.starts_with(char::is_whitespace) || rest.is_empty() {
        (Compound { classes: vec![], hover: false, selection: false }, parts.collect::<Vec<_>>())
    } else {
        let first = parts.next().unwrap_or("");
        (parse_compound(first).ok_or_else(bad)?, parts.collect())
    };
    let descendants = descendants.into_iter().map(|d| parse_compound(d).ok_or_else(bad)).collect::<Result<_, _>>()?;
    Ok(Selector { mode, root, descendants })
}

impl Theme {
    /// `EditorView.theme(spec, {dark})`: spec is (selector, [(property, value)]) in the spec's order.
    pub fn new(spec: &[(String, Vec<(String, String)>)], dark: bool) -> Result<Theme, String> {
        Self::build(spec, dark, false)
    }
    fn build(spec: &[(String, Vec<(String, String)>)], dark: bool, base: bool) -> Result<Theme, String> {
        let mut rules = vec![];
        for (sel, props) in spec {
            let selectors = sel.split(',').map(|s| parse_selector(s, base)).collect::<Result<Vec<_>, _>>()?;
            rules.push(Rule { selectors, props: props.clone() });
        }
        Ok(Theme { rules, dark })
    }
    /// The base rules of @codemirror/view that set what we draw.
    pub fn base() -> Theme {
        let s = |k: &str, v: &[(&str, &str)]| (k.to_string(), v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect());
        Self::build(
            &[
                s("&.cm-focused", &[("outline", "1px dotted #212121")]),
                s("& .cm-scroller", &[("lineHeight", "1.4")]),
                s("& .cm-content", &[("padding", "4px 0"), ("outline", "none")]),
                s("&light .cm-content", &[("caretColor", "black")]),
                s("&dark .cm-content", &[("caretColor", "white")]),
                s("& .cm-line", &[("padding", "0 2px 0 6px")]),
                s("&light .cm-activeLine", &[("backgroundColor", "#cceeff44")]),
                s("&dark .cm-activeLine", &[("backgroundColor", "#99eeff33")]),
                s("&light .cm-gutters", &[("backgroundColor", "#f5f5f5"), ("color", "#6c6c6c"), ("border", "0px solid #ddd")]),
                s("&light .cm-gutters.cm-gutters-before", &[("borderRightWidth", "1px")]),
                s("&dark .cm-gutters", &[("backgroundColor", "#333338"), ("color", "#ccc")]),
                s("& .cm-lineNumbers .cm-gutterElement", &[("padding", "0 3px 0 5px"), ("minWidth", "20px"), ("textAlign", "right")]),
                s("&light .cm-activeLineGutter", &[("backgroundColor", "#e2f2ff")]),
                s("&dark .cm-activeLineGutter", &[("backgroundColor", "#222227")]),
            ],
            false,
            true,
        )
        .expect("base theme parses")
    }
}

/// The editor's parts we draw, by their classes; each lists its ancestors up to (not including) the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Editor,
    Scroller,
    Content,
    Line,
    ActiveLine,
    Cursor,
    SelectionBackground,
    Gutters,
    /// a line number (`.cm-gutterElement` in `.cm-gutter.cm-lineNumbers`)
    GutterElement,
    /// the active line's number (`.cm-gutterElement.cm-activeLineGutter`)
    ActiveLineGutter,
}

impl Part {
    fn chain(self) -> Vec<Vec<&'static str>> {
        // innermost first: the part itself, then its ancestors below the editor
        match self {
            Part::Editor => vec![],
            Part::Scroller => vec![vec!["cm-scroller"]],
            Part::Content => vec![vec!["cm-content"], vec!["cm-scroller"]],
            Part::Line => vec![vec!["cm-line"], vec!["cm-content"], vec!["cm-scroller"]],
            Part::ActiveLine => vec![vec!["cm-line", "cm-activeLine"], vec!["cm-content"], vec!["cm-scroller"]],
            Part::Cursor => vec![vec!["cm-cursor", "cm-cursor-primary"], vec!["cm-cursorLayer"], vec!["cm-scroller"]],
            Part::SelectionBackground => vec![vec!["cm-selectionBackground"], vec!["cm-selectionLayer"], vec!["cm-scroller"]],
            Part::Gutters => vec![vec!["cm-gutters", "cm-gutters-before"], vec!["cm-scroller"]],
            Part::GutterElement => vec![vec!["cm-gutterElement"], vec!["cm-gutter", "cm-lineNumbers"], vec!["cm-gutters", "cm-gutters-before"], vec!["cm-scroller"]],
            Part::ActiveLineGutter => vec![
                vec!["cm-gutterElement", "cm-activeLineGutter"],
                vec!["cm-gutter", "cm-lineNumbers"],
                vec!["cm-gutters", "cm-gutters-before"],
                vec!["cm-scroller"],
            ],
        }
    }
    fn parent(self) -> Option<Part> {
        match self {
            Part::Editor => None,
            Part::Scroller => Some(Part::Editor),
            Part::Content | Part::Cursor | Part::SelectionBackground | Part::Gutters => Some(Part::Scroller),
            Part::GutterElement | Part::ActiveLineGutter => Some(Part::Gutters),
            Part::Line | Part::ActiveLine => Some(Part::Content),
        }
    }
}

const INHERITED: &[&str] = &["color", "caretColor", "lineHeight"];

fn compound_matches(c: &Compound, classes: &[&str], hovered: bool) -> bool {
    !c.selection && (!c.hover || hovered) && c.classes.iter().all(|x| classes.contains(&x.as_str()))
}

fn matches(sel: &Selector, part: Part, root_classes: &[&str], hovered: bool, dark: bool) -> bool {
    if (sel.mode == Mode::Light && dark) || (sel.mode == Mode::Dark && !dark) {
        return false;
    }
    if !compound_matches(&sel.root, root_classes, hovered) {
        return false;
    }
    let chain = part.chain();
    if sel.descendants.is_empty() {
        return part == Part::Editor;
    }
    if chain.is_empty() {
        return false;
    }
    let mut ds = sel.descendants.iter().rev();
    let last = ds.next().unwrap();
    if !compound_matches(last, &chain[0], false) {
        return false;
    }
    let mut ancestors = chain[1..].iter();
    for d in ds {
        if !ancestors.any(|a| compound_matches(d, a, false)) {
            return false;
        }
    }
    true
}

/// The editor's state for selector matching.
#[derive(Clone, Debug)]
pub struct EditorLookState {
    /// the editor element's class attribute (crate::view::EditorView::class_attribute)
    pub classes: String,
    pub hovered: bool,
}

/// Resolves a property for a part: the matching declaration with the highest (specificity, order), else inherited.
pub fn resolve(themes: &[&Theme], dark: bool, st: &EditorLookState, part: Part, prop: &str) -> Option<String> {
    match resolve_any(themes, dark, st, part, &[prop]) {
        Some((_, v)) => Some(v),
        None if INHERITED.contains(&prop) => part.parent().and_then(|p| resolve(themes, dark, st, p, prop)),
        None => None,
    }
}

/// The winning declaration among several property names (a longhand and the shorthands that set it): which name
/// won and its value. Declarations count in order, so a later one in the same rule wins a tie, as in CSS.
pub fn resolve_any(themes: &[&Theme], dark: bool, st: &EditorLookState, part: Part, props: &[&str]) -> Option<(String, String)> {
    let root: Vec<&str> = st.classes.split_whitespace().collect();
    let base = Theme::base();
    let mut ordered: Vec<&Theme> = vec![&base];
    ordered.extend(themes.iter().rev().copied());
    let mut best: Option<((usize, usize), (String, String))> = None;
    let mut order = 0;
    for th in ordered {
        for rule in &th.rules {
            for (k, value) in &rule.props {
                order += 1;
                if !props.contains(&k.as_str()) {
                    continue;
                }
                for sel in &rule.selectors {
                    if matches(sel, part, &root, st.hovered, dark) {
                        let key = (sel.specificity(), order);
                        if best.as_ref().map(|(b, _)| key > *b).unwrap_or(true) {
                            best = Some((key, (k.clone(), value.clone())));
                        }
                    }
                }
            }
        }
    }
    best.map(|(_, d)| d)
}

const BORDER_STYLES: &[&str] = &["none", "hidden", "dotted", "dashed", "solid", "double", "groove", "ridge", "inset", "outset"];

/// One side of a four-value shorthand (`padding: 0 3px 0 5px`, `borderWidth: 1px 2px`): 0 top, 1 right, 2 bottom, 3 left.
fn box_side(v: &str, side: usize) -> Option<&str> {
    let p: Vec<&str> = v.split_whitespace().collect();
    let i = match (p.len(), side) {
        (1, _) => 0,
        (2, s) => s % 2,
        (3, 3) => 1,
        (3, s) => s,
        (4, s) => s,
        _ => return None,
    };
    p.get(i).copied()
}

/// The right border a part draws: (width, style, colour), or None when its style is none or its width 0.
pub fn border_right(themes: &[&Theme], dark: bool, st: &EditorLookState, part: Part) -> Option<(f32, String, Option<Rgba>)> {
    let r = |names: &[&str]| resolve_any(themes, dark, st, part, names);
    let from_short = |v: &str, pick: &dyn Fn(&str) -> bool| v.split_whitespace().find(|t| pick(t)).map(str::to_string);
    let is_style = |t: &str| BORDER_STYLES.contains(&t);
    let is_width = |t: &str| css::parse_px(t).is_some();
    let style = match r(&["border", "borderRight", "borderStyle", "borderRightStyle"]) {
        Some((k, v)) if k == "border" || k == "borderRight" => from_short(&v, &is_style).unwrap_or("none".into()),
        Some((k, v)) if k == "borderStyle" => box_side(&v, 1).unwrap_or("none").to_string(),
        Some((_, v)) => v,
        None => "none".into(),
    };
    let width = match r(&["border", "borderRight", "borderWidth", "borderRightWidth"]) {
        Some((k, v)) if k == "border" || k == "borderRight" => from_short(&v, &is_width).and_then(|t| css::parse_px(&t)).unwrap_or(3.0),
        Some((k, v)) if k == "borderWidth" => box_side(&v, 1).and_then(css::parse_px).unwrap_or(3.0),
        Some((_, v)) => css::parse_px(&v).unwrap_or(3.0),
        None => 3.0,
    };
    if style == "none" || style == "hidden" || width == 0.0 {
        return None;
    }
    let color = match r(&["border", "borderRight", "borderColor", "borderRightColor"]) {
        Some((k, v)) if k == "border" || k == "borderRight" => v.split_whitespace().find_map(css::parse_color),
        Some((k, v)) if k == "borderColor" => box_side(&v, 1).and_then(css::parse_color),
        Some((_, v)) => css::parse_color(&v),
        None => None,
    }
    .or_else(|| resolve(themes, dark, st, part, "color").and_then(|c| css::parse_color(&c)));
    Some((width, style, color))
}

/// A part's padding from `padding` and the `padding<Side>` longhands.
pub fn padding(themes: &[&Theme], dark: bool, st: &EditorLookState, part: Part) -> [f32; 4] {
    let mut out = [0.0; 4];
    for (i, side) in ["Top", "Right", "Bottom", "Left"].iter().enumerate() {
        let long = format!("padding{side}");
        out[i] = match resolve_any(themes, dark, st, part, &["padding", long.as_str()]) {
            Some((k, v)) if k == "padding" => box_side(&v, i).and_then(css::parse_px).unwrap_or(0.0),
            Some((_, v)) => css::parse_px(&v).unwrap_or(0.0),
            None => 0.0,
        };
    }
    out
}

/// A line height: `1.43125em`, `1.4`, `20px`. The browser keeps the spelling given (jsdom does too).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineHeight {
    Em(f64),
    Number(f64),
    Px(f64),
}

impl LineHeight {
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        if let Some(v) = s.strip_suffix("em") {
            return v.parse().ok().map(LineHeight::Em);
        }
        if let Some(v) = s.strip_suffix("px") {
            return v.parse().ok().map(LineHeight::Px);
        }
        s.parse().ok().map(LineHeight::Number)
    }
    pub fn points(&self, font_size: f32) -> f32 {
        match self {
            LineHeight::Em(v) | LineHeight::Number(v) => *v as f32 * font_size,
            LineHeight::Px(v) => *v as f32,
        }
    }
}

impl std::fmt::Display for LineHeight {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LineHeight::Em(v) => write!(f, "{}em", css::num(*v)),
            LineHeight::Number(v) => write!(f, "{}", css::num(*v)),
            LineHeight::Px(v) => write!(f, "{}px", css::num(*v)),
        }
    }
}

/// Everything the egui widget draws with, resolved for one state.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub outline: Option<Outline>,
    pub color: Option<Rgba>,
    pub background: Option<Rgba>,
    pub radius: f32,
    pub line_height: Option<LineHeight>,
    pub content_padding: [f32; 4],
    pub caret: Option<Rgba>,
    pub line_padding: [f32; 4],
    pub active_line: Option<Rgba>,
    pub selection: Option<Rgba>,
}

impl Look {
    pub fn resolve(themes: &[&Theme], dark: bool, st: &EditorLookState) -> Look {
        let r = |part, prop| resolve(themes, dark, st, part, prop);
        Look {
            outline: r(Part::Editor, "outline").and_then(|v| css::parse_outline(&v)).flatten(),
            color: r(Part::Editor, "color").and_then(|v| css::parse_color(&v)),
            background: r(Part::Editor, "backgroundColor").and_then(|v| css::parse_color(&v)),
            radius: r(Part::Editor, "borderRadius").and_then(|v| css::parse_px(&v)).unwrap_or(0.0),
            line_height: r(Part::Content, "lineHeight").and_then(|v| LineHeight::parse(&v)),
            content_padding: r(Part::Content, "padding").and_then(|v| css::parse_box(&v)).unwrap_or([0.0; 4]),
            caret: r(Part::Content, "caretColor").and_then(|v| css::parse_color(&v)),
            line_padding: r(Part::Line, "padding").and_then(|v| css::parse_box(&v)).unwrap_or([0.0; 4]),
            active_line: r(Part::ActiveLine, "backgroundColor").and_then(|v| css::parse_color(&v)),
            selection: r(Part::SelectionBackground, "backgroundColor").and_then(|v| css::parse_color(&v)),
        }
    }
    /// The stories' spelling of the parts they compare.
    pub fn describe(&self) -> String {
        let c = |v: Option<Rgba>| v.map(|c| c.to_string()).unwrap_or("-".into());
        format!(
            "outline={} color={} background={} radius={} lineHeight={} padding={} caret={} line padding={}",
            css::fmt_outline(self.outline),
            c(self.color),
            c(self.background),
            css::num(self.radius as f64),
            self.line_height.map(|l| l.to_string()).unwrap_or("-".into()),
            css::fmt_box(self.content_padding),
            c(self.caret),
            css::fmt_box(self.line_padding)
        )
    }
}

/// The line-number gutter's look for one state (`lineNumbers()`, `highlightActiveLineGutter()`,
/// `highlightActiveLine()` with CodeMirror's base rules and the view's themes).
#[derive(Clone, Debug, PartialEq)]
pub struct GutterLook {
    pub background: Option<Rgba>,
    pub color: Option<Rgba>,
    pub border_right: Option<(f32, String, Option<Rgba>)>,
    pub number_padding: [f32; 4],
    pub min_width: f32,
    pub align: String,
    pub active_gutter: Option<Rgba>,
    pub active_line: Option<Rgba>,
}

impl GutterLook {
    pub fn resolve(themes: &[&Theme], dark: bool, st: &EditorLookState) -> GutterLook {
        let r = |part, prop| resolve(themes, dark, st, part, prop);
        // a transparent background draws nothing
        let bg = |part| r(part, "backgroundColor").and_then(|v| css::parse_color(&v)).filter(|c: &Rgba| c.a > 0.0);
        GutterLook {
            background: bg(Part::Gutters),
            color: r(Part::Gutters, "color").and_then(|v| css::parse_color(&v)),
            border_right: border_right(themes, dark, st, Part::Gutters),
            number_padding: padding(themes, dark, st, Part::GutterElement),
            min_width: r(Part::GutterElement, "minWidth").and_then(|v| css::parse_px(&v)).unwrap_or(0.0),
            align: r(Part::GutterElement, "textAlign").unwrap_or("start".into()),
            active_gutter: bg(Part::ActiveLineGutter),
            active_line: bg(Part::ActiveLine),
        }
    }
    /// The stories' spelling (E15).
    pub fn describe(&self) -> String {
        let c = |v: Option<Rgba>| v.map(|c| c.to_string()).unwrap_or("-".into());
        let border = match &self.border_right {
            None => "none".to_string(),
            Some((w, s, col)) => format!("{}px {} {}", css::num(*w as f64), s, c(*col)),
        };
        format!(
            "gutters background={} color={} border-right={} number padding={} min-width={} align={} active gutter={} active line={}",
            c(self.background),
            c(self.color),
            border,
            css::fmt_box(self.number_padding),
            css::num(self.min_width as f64),
            self.align,
            c(self.active_gutter),
            c(self.active_line)
        )
    }
}
