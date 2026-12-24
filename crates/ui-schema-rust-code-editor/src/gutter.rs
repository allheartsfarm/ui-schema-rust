//! `lineNumbers()`, `highlightActiveLineGutter()` and `highlightActiveLine()` from @codemirror/view 6.38.1, as the
//! demo's CustomCodeMirror passes them: what the gutter shows for a state. The widget draws it; the look (colours,
//! padding, border) comes from the themes (crate::theme::GutterLook).
//! - Each line gets its number (`formatNumber` is the default `String(n)`; the demo passes none).
//! - The spacer, a hidden element that keeps the gutter wide enough, holds `maxLineNumber(lines)`: 9, 99, 999 ...
//! - The active line (gutter and content) is the line of each selection range's head: here the main range, the only
//!   one this editor keeps.
//!
//! @node package-translation.bpmn pt_ports

use crate::state::EditorState;
use crate::text::byte_at16;

/// What the line-number gutter shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineGutter {
    pub spacer: String,
    pub numbers: Vec<String>,
}

/// `maxLineNumber(lines)`: the widest number the gutter makes room for.
pub fn max_line_number(lines: usize) -> usize {
    let mut last = 9usize;
    while last < lines {
        last = last * 10 + 9;
    }
    last
}

/// The line-number gutter for a state, when `lineNumbers()` is configured.
pub fn line_gutter(state: &EditorState) -> Option<LineGutter> {
    if !state.resolved().line_numbers {
        return None;
    }
    let lines = state.doc.lines();
    Some(LineGutter { spacer: max_line_number(lines).to_string(), numbers: (1..=lines).map(|n| n.to_string()).collect() })
}

/// The line (1-based) holding the selection's head: `doc.lineAt(range.head).number`.
pub fn head_line(state: &EditorState) -> usize {
    let text = state.doc.as_str();
    text[..byte_at16(text, state.selection.head)].matches('\n').count() + 1
}

/// The lines `highlightActiveLineGutter()` marks (`cm-activeLineGutter`).
pub fn active_gutter_lines(state: &EditorState) -> Vec<usize> {
    if state.resolved().active_line_gutter { vec![head_line(state)] } else { vec![] }
}

/// The lines `highlightActiveLine()` marks (`cm-activeLine`).
pub fn active_lines(state: &EditorState) -> Vec<usize> {
    if state.resolved().active_line { vec![head_line(state)] } else { vec![] }
}
