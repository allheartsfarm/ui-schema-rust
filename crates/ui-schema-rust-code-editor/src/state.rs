//! `@codemirror/state` as the two packages call it: extensions (arrays, `Compartment.of`, `Prec.*`, facet values,
//! `{extension}` wrappers), `EditorState.create`, transactions with changes, selection, effects
//! (`Compartment.reconfigure`, `StateEffect.appendConfig`) and the `Transaction.remote` annotation.
//! Extension trees are flattened the way CodeMirror's `flatten` does: by precedence bucket (highest first), then tree
//! order, a compartment standing for its current content.

use crate::highlight::HighlightStyle;
use crate::lezer::Lang as Language;
use crate::text::{len16, Doc};
use crate::theme::Theme;
use crate::view::ViewUpdate;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

pub type Listener = Rc<dyn Fn(&ViewUpdate)>;

/// `Prec.highest` .. `Prec.lowest`; `Default` is no wrapper.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Prec {
    Highest = 0,
    High = 1,
    Default = 2,
    Low = 3,
    Lowest = 4,
}

/// An extension value, as calling code builds them.
#[derive(Clone)]
pub enum Extension {
    /// `[a, b, ...]`
    List(Vec<Extension>),
    /// `compartment.of(inner)`
    Compartment(Compartment, Box<Extension>),
    /// `Prec.lowest(inner)` and friends
    Prec(Prec, Box<Extension>),
    /// `EditorView.editable.of(bool)`
    Editable(bool),
    /// `EditorView.updateListener.of(fn)`
    UpdateListener(Listener),
    /// `EditorView.editorAttributes.of({class, ...})`
    EditorAttributes(Vec<(String, String)>),
    /// `EditorView.contentAttributes.of({"aria-label", ...})`
    ContentAttributes(Vec<(String, String)>),
    /// `EditorView.theme(spec, {dark})`
    Theme(Rc<Theme>),
    /// `syntaxHighlighting(HighlightStyle.define(...))`
    Highlight(Rc<HighlightStyle>),
    /// A language (`json()`)
    Language(Language),
    /// `lineNumbers()` (with the gutters it brings), as the demo's CustomCodeMirror passes it
    LineNumbers,
    /// `highlightActiveLineGutter()`
    HighlightActiveLineGutter,
    /// `highlightActiveLine()`
    HighlightActiveLine,
    /// `history()` (crate::history)
    History,
    /// `closeBrackets()` (crate::commands::insert_bracket)
    CloseBrackets,
    /// `indentOnInput()`
    IndentOnInput,
    /// `EditorState.tabSize.of(n)`
    TabSize(usize),
    /// `keymap.of(bindings)` (crate::commands::KeyBinding)
    Keymap(Rc<Vec<crate::commands::KeyBinding>>),
    /// A value with an `extension` property (`{extension: inner}`)
    Wrapped(Box<Extension>),
    /// A value whose `extension` property is itself
    SelfWrapped(String),
    /// Anything else, with the text JavaScript's `${value}` gives for it
    Unknown(String),
}

impl Extension {
    pub fn none() -> Self {
        Extension::List(vec![])
    }
    pub fn prec(self, p: Prec) -> Self {
        Extension::Prec(p, Box::new(self))
    }
    pub fn class(cls: &str) -> Self {
        Extension::EditorAttributes(vec![("class".into(), cls.into())])
    }
    pub fn listener(f: impl Fn(&ViewUpdate) + 'static) -> Self {
        Extension::UpdateListener(Rc::new(f))
    }
}

impl From<Vec<Extension>> for Extension {
    fn from(v: Vec<Extension>) -> Self {
        Extension::List(v)
    }
}

/// `new Compartment()`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Compartment(u64);

impl Default for Compartment {
    fn default() -> Self {
        Self::new()
    }
}

impl Compartment {
    pub fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Compartment(NEXT.fetch_add(1, Ordering::Relaxed))
    }
    /// `compartment.of(ext)`
    pub fn of(&self, ext: impl Into<Extension>) -> Extension {
        Extension::Compartment(*self, Box::new(ext.into()))
    }
    /// `compartment.reconfigure(ext)`
    pub fn reconfigure(&self, ext: impl Into<Extension>) -> Effect {
        Effect::Reconfigure(*self, ext.into())
    }
}

/// State effects the packages dispatch.
#[derive(Clone)]
pub enum Effect {
    Reconfigure(Compartment, Extension),
    /// `StateEffect.appendConfig.of(ext)`
    AppendConfig(Extension),
}

/// One change in a transaction spec, in positions of the document before the transaction.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub from: usize,
    pub to: Option<usize>,
    pub insert: String,
}

impl Change {
    pub fn new(from: usize, to: usize, insert: &str) -> Self {
        Change { from, to: Some(to), insert: insert.into() }
    }
}

/// What `view.dispatch({...})` takes.
#[derive(Clone, Default)]
pub struct TransactionSpec {
    pub changes: Vec<Change>,
    /// `selection: {anchor, head?}` in positions of the new document
    pub selection: Option<(usize, Option<usize>)>,
    pub effects: Vec<Effect>,
    /// `annotations: Transaction.remote.of(true)`
    pub remote: bool,
    /// `userEvent: "input.type"` ...
    pub user_event: Option<String>,
    /// `Transaction.time` in ms (Date.now() when None)
    pub time: Option<f64>,
    /// the new main range's goal column (vertical moves set it)
    pub goal_column: Option<usize>,
    /// `closeBracketEffect.of(pos)`: a closing bracket closeBrackets inserted at pos (in the new document)
    pub close_bracket_at: Option<usize>,
    /// `Transaction.addToHistory.of(false)`
    pub skip_history: bool,
    /// set by undo and redo (the fromHistory annotation)
    pub from_history: Option<crate::history::FromHistory>,
}

/// What a listener can read about each transaction of an update.
#[derive(Clone, Debug, PartialEq)]
pub struct TransactionInfo {
    pub doc_changed: bool,
    /// `tr.annotation(Transaction.remote)`
    pub remote: bool,
    pub user_event: Option<String>,
    pub reconfigured: bool,
}

/// The selection's main range (anchor, head).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Selection {
    pub anchor: usize,
    pub head: usize,
}

impl Selection {
    pub fn from(&self) -> usize {
        self.anchor.min(self.head)
    }
    pub fn to(&self) -> usize {
        self.anchor.max(self.head)
    }
    pub fn empty(&self) -> bool {
        self.anchor == self.head
    }
}

/// The facet values the adapter reads, after flattening.
#[derive(Clone, Default)]
pub struct Resolved {
    pub editable: Vec<bool>,
    pub listeners: Vec<Listener>,
    pub attributes: Vec<Vec<(String, String)>>,
    pub content_attributes: Vec<Vec<(String, String)>>,
    pub themes: Vec<Rc<Theme>>,
    pub highlighters: Vec<Rc<HighlightStyle>>,
    pub languages: Vec<Language>,
    pub line_numbers: bool,
    pub active_line_gutter: bool,
    pub active_line: bool,
    pub history: bool,
    pub close_brackets: bool,
    pub indent_on_input: bool,
    pub tab_size: Vec<usize>,
    pub keymaps: Vec<Rc<Vec<crate::commands::KeyBinding>>>,
}

#[derive(Clone)]
pub struct EditorState {
    pub doc: Doc,
    pub selection: Selection,
    /// the base configuration: the extensions given to create, then each appendConfig
    config: Vec<Extension>,
    compartments: HashMap<Compartment, Extension>,
    resolved: Resolved,
    /// the main range's goal column for vertical moves (SelectionRange.goalColumn), in columns
    pub goal_column: Option<usize>,
    /// `history()`'s state
    pub history: crate::history::History,
    /// `closeBrackets()`'s bracketState: positions of closing brackets it inserted
    pub closed_brackets: Vec<usize>,
}

/// The changes of one transaction as CodeMirror's sections: (length, inserted length or None when unchanged).
struct ChangeSet {
    sections: Vec<(usize, Option<usize>)>,
}

impl ChangeSet {
    /// `ChangeDesc.mapPos(pos, assoc)` in MapMode.Simple
    fn map_pos(&self, pos: usize, assoc: i8) -> usize {
        let (mut pos_a, mut pos_b) = (0usize, 0usize);
        for (len, ins) in &self.sections {
            let end_a = pos_a + len;
            match ins {
                None => {
                    if end_a > pos {
                        return pos_b + (pos - pos_a);
                    }
                    pos_b += len;
                }
                Some(ins) => {
                    if end_a > pos || (end_a == pos && assoc < 0 && *len == 0) {
                        return if pos == pos_a || assoc < 0 { pos_b } else { pos_b + ins };
                    }
                    pos_b += ins;
                }
            }
            pos_a = end_a;
        }
        pos_b
    }
}

impl EditorState {
    /// `EditorState.create({doc, extensions})`; an extension value CodeMirror does not know throws its message.
    pub fn create(doc: &str, extensions: impl Into<Extension>) -> Result<Self, String> {
        let mut s = EditorState {
            doc: Doc::new(doc),
            selection: Selection::default(),
            config: vec![extensions.into()],
            compartments: HashMap::new(),
            resolved: Resolved::default(),
            goal_column: None,
            history: Default::default(),
            closed_brackets: vec![],
        };
        s.configure(HashMap::new())?;
        Ok(s)
    }

    pub fn resolved(&self) -> &Resolved {
        &self.resolved
    }

    /// `state.facet(EditorView.editable)`: the first value, true when none
    pub fn editable(&self) -> bool {
        self.resolved.editable.first().copied().unwrap_or(true)
    }

    fn configure(&mut self, overrides: HashMap<Compartment, Extension>) -> Result<(), String> {
        let mut buckets: [Vec<Extension>; 5] = Default::default();
        let mut new_compartments: HashMap<Compartment, Extension> = HashMap::new();
        let old = std::mem::take(&mut self.compartments);
        let root = Extension::List(self.config.clone());
        flatten(&root, Prec::Default, &old, &overrides, &mut new_compartments, &mut buckets)?;
        self.compartments = new_compartments;
        let mut r = Resolved::default();
        for ext in buckets.iter().flatten() {
            match ext {
                Extension::Editable(b) => r.editable.push(*b),
                Extension::UpdateListener(l) => r.listeners.push(l.clone()),
                Extension::EditorAttributes(a) => r.attributes.push(a.clone()),
                Extension::ContentAttributes(a) => r.content_attributes.push(a.clone()),
                Extension::Theme(t) => r.themes.push(t.clone()),
                Extension::Highlight(h) => r.highlighters.push(h.clone()),
                Extension::Language(l) => r.languages.push(*l),
                Extension::LineNumbers => r.line_numbers = true,
                Extension::HighlightActiveLineGutter => r.active_line_gutter = true,
                Extension::HighlightActiveLine => r.active_line = true,
                Extension::History => r.history = true,
                Extension::CloseBrackets => r.close_brackets = true,
                Extension::IndentOnInput => r.indent_on_input = true,
                Extension::TabSize(n) => r.tab_size.push(*n),
                Extension::Keymap(k) => r.keymaps.push(k.clone()),
                _ => {}
            }
        }
        self.resolved = r;
        Ok(())
    }

    /// Applies a transaction spec: the new state and what listeners read about it. Invalid ranges fail with
    /// CodeMirror's RangeError text.
    pub fn apply(&self, spec: &TransactionSpec) -> Result<(EditorState, TransactionInfo), String> {
        let mut next = self.clone();
        let len = self.doc.len();
        let mut changes = spec.changes.clone();
        changes.sort_by_key(|c| c.from);
        let mut sections = vec![];
        let mut at = 0;
        for c in &changes {
            let to = c.to.unwrap_or(c.from);
            if c.from > to || to > len || c.from < at {
                return Err(format!("Invalid change range {} to {} (in doc of length {})", c.from, to, len));
            }
            if c.from > at {
                sections.push((c.from - at, None));
            }
            sections.push((to - c.from, Some(len16(&crate::text::normalize_breaks(&c.insert)))));
            at = to;
        }
        if len > at {
            sections.push((len - at, None));
        }
        let doc_changed = changes.iter().any(|c| c.to.unwrap_or(c.from) > c.from || !c.insert.is_empty());
        for c in changes.iter().rev() {
            next.doc.replace(c.from, c.to.unwrap_or(c.from), &c.insert);
        }
        let set = ChangeSet { sections };
        next.selection = match spec.selection {
            Some((anchor, head)) => Selection { anchor, head: head.unwrap_or(anchor) },
            None if self.selection.empty() => {
                let p = set.map_pos(self.selection.head, -1);
                Selection { anchor: p, head: p }
            }
            None => {
                let (from, to) = (set.map_pos(self.selection.from(), 1), set.map_pos(self.selection.to(), -1));
                if self.selection.anchor <= self.selection.head { Selection { anchor: from, head: to } } else { Selection { anchor: to, head: from } }
            }
        };
        if spec.selection.is_some() {
            next.goal_column = spec.goal_column;
        }
        let new_len = next.doc.len();
        if next.selection.anchor > new_len || next.selection.head > new_len {
            return Err("Selection points outside of document".into());
        }
        let mut overrides = HashMap::new();
        let mut reconfigured = false;
        for e in &spec.effects {
            match e {
                Effect::Reconfigure(c, ext) => {
                    overrides.insert(*c, ext.clone());
                    reconfigured = true;
                }
                Effect::AppendConfig(ext) => {
                    next.config.push(ext.clone());
                    reconfigured = true;
                }
            }
        }
        if reconfigured {
            next.configure(overrides)?;
        }
        // closeBrackets' bracketState: mapped, kept only on the cursor's line when the selection is set, then the new one
        if self.resolved.close_brackets || next.resolved.close_brackets {
            let mut kept: Vec<usize> = self.closed_brackets.iter().filter_map(|&p| {
                let (a, b) = (set.map_pos(p, 1), set.map_pos(p + 1, -1));
                (a < b).then_some(a)
            }).collect();
            if spec.selection.is_some() {
                let text = next.doc.as_str();
                let head = crate::text::byte_at16(text, next.selection.head);
                let line_from = len16(&text[..text[..head].rfind('\n').map(|i| i + 1).unwrap_or(0)]);
                let line_to = line_from + len16(text[crate::text::byte_at16(text, line_from)..].split('\n').next().unwrap_or(""));
                kept.retain(|&p| p >= line_from && p <= line_to);
            }
            if let Some(p) = spec.close_bracket_at {
                kept.push(p);
            }
            kept.sort_unstable();
            next.closed_brackets = kept;
        }
        if self.resolved.history || next.resolved.history {
            next.history = crate::history::update(self, &next, spec, doc_changed);
        }
        Ok((next, TransactionInfo { doc_changed, remote: spec.remote, user_event: spec.user_event.clone(), reconfigured }))
    }
}

fn flatten(
    ext: &Extension,
    prec: Prec,
    old: &HashMap<Compartment, Extension>,
    overrides: &HashMap<Compartment, Extension>,
    new_compartments: &mut HashMap<Compartment, Extension>,
    out: &mut [Vec<Extension>; 5],
) -> Result<(), String> {
    match ext {
        Extension::List(v) => {
            for e in v {
                flatten(e, prec, old, overrides, new_compartments, out)?;
            }
        }
        Extension::Compartment(c, inner) => {
            if new_compartments.contains_key(c) {
                return Err("Duplicate use of compartment in extensions".into());
            }
            let content = overrides.get(c).or_else(|| old.get(c)).cloned().unwrap_or_else(|| (**inner).clone());
            new_compartments.insert(*c, content.clone());
            flatten(&content, prec, old, overrides, new_compartments, out)?;
        }
        Extension::Prec(p, inner) => flatten(inner, *p, old, overrides, new_compartments, out)?,
        Extension::Wrapped(inner) => flatten(inner, prec, old, overrides, new_compartments, out)?,
        // @codemirror/state 6.5.2 (what kit-codemirror and material-code were recorded with): a value whose
        // `extension` is itself was already seen at this precedence, so it adds nothing; any value with no
        // `extension` gets the one long message. (6.7 splits the message in two and throws for the self case.)
        Extension::SelfWrapped(_) => {}
        Extension::Unknown(text) => {
            return Err(format!(
                "Unrecognized extension value in extension set ({text}). This sometimes happens because multiple instances of @codemirror/state are loaded, breaking instanceof checks."
            ))
        }
        other => out[prec as usize].push(other.clone()),
    }
    Ok(())
}
