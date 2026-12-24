//! `history()`, `undo`, `redo`, `undoSelection` and `redoSelection` from @codemirror/commands 6.8.1, for the one
//! selection range this editor keeps. The branches and their rules are CodeMirror's (HistoryState.addChanges,
//! addSelection, pop, the fromHistory path of historyField's update): an edit joins the event before it when both
//! are typing or deleting (`input.type`, `delete`), it comes within 500 ms (newGroupDelay), no selection change came
//! between, and the changes touch (isAdjacent); a selection-only transaction adds the selection before it to the last
//! event's selectionsAfter, unless it repeats a `select` of the same shape within 500 ms; any new edit clears the redo
//! branch. An event keeps the document to go back to (CodeMirror keeps the inverted changes; the text they give is the
//! same) and the changed ranges of the document after it, for isAdjacent.
//!
//! @node package-translation.bpmn pt_ports

use crate::state::{EditorState, Selection, TransactionSpec};
use crate::text::len16;

const NEW_GROUP_DELAY: f64 = 500.0;
const MIN_DEPTH: usize = 100;
const MAX_SELECTIONS_PER_EVENT: usize = 200;

#[derive(Clone, Debug, PartialEq)]
struct Changes {
    /// the document undoing this event gives back
    target: String,
    /// the changed ranges in the document after the event (the inverted changes' A side)
    after: Vec<(usize, usize)>,
}

#[derive(Clone, Debug, PartialEq)]
struct HistEvent {
    changes: Option<Changes>,
    start_selection: Option<Selection>,
    selections_after: Vec<Selection>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct History {
    done: Vec<HistEvent>,
    undone: Vec<HistEvent>,
    prev_time: f64,
    prev_user_event: Option<String>,
}

/// The fromHistory annotation: which branch the event came off, what is left of it, and the selection for the event
/// the other branch gets.
#[derive(Clone, Debug, PartialEq)]
pub struct FromHistory {
    side: usize,
    rest: Vec<HistEvent>,
    selection: Selection,
}

fn update_branch(branch: &[HistEvent], to: usize, max_len: usize, event: HistEvent) -> Vec<HistEvent> {
    let start = if to + 1 > max_len + 20 { to - max_len - 1 } else { 0 };
    let mut v = branch[start..to].to_vec();
    v.push(event);
    v
}

fn add_selection(branch: &[HistEvent], sel: Selection) -> Vec<HistEvent> {
    let Some(last) = branch.last() else {
        return vec![HistEvent { changes: None, start_selection: None, selections_after: vec![sel] }];
    };
    let mut sels = last.selections_after[last.selections_after.len().saturating_sub(MAX_SELECTIONS_PER_EVENT)..].to_vec();
    if sels.last().map(|s| eq(s, &sel)).unwrap_or(false) {
        return branch.to_vec();
    }
    sels.push(sel);
    let mut e = last.clone();
    e.selections_after = sels;
    update_branch(branch, branch.len() - 1, 1_000_000_000, e)
}

fn pop_selection(branch: &[HistEvent]) -> Vec<HistEvent> {
    let mut v = branch.to_vec();
    if let Some(last) = v.last_mut() {
        last.selections_after.pop();
    }
    v
}

fn eq(a: &Selection, b: &Selection) -> bool {
    a.anchor == b.anchor && a.head == b.head
}

/// eqSelectionShape: the same number of ranges, each empty or not alike
fn same_shape(a: &Selection, b: &Selection) -> bool {
    a.empty() == b.empty()
}

fn map_pos(pos: usize, (from, to, to_b): (usize, usize, usize), assoc: i8) -> usize {
    if pos < from || (pos == from && assoc < 0) {
        pos
    } else if pos > to || (pos == to && assoc > 0 && to > from) {
        pos + to_b - to
    } else if assoc < 0 {
        from
    } else {
        to_b
    }
}

/// isAdjacent(lastEvent.changes, event.changes) on the inverted changes: the last event's ranges in the document
/// before this edit, against the range this edit replaced
fn is_adjacent(last: &[(usize, usize)], replaced: (usize, usize)) -> bool {
    last.iter().any(|&(f, t)| replaced.1 >= f && replaced.0 <= t)
}

/// historyField's update for one transaction.
pub fn update(start: &EditorState, next: &EditorState, spec: &TransactionSpec, doc_changed: bool) -> History {
    let state = &start.history;
    // the transaction's changed span (from, to in the old document, to in the new): a replacement with the same text
    // still counts, as CodeMirror's non-empty change set does
    let _ = (next, doc_changed);
    let span = if spec.changes.is_empty() {
        None
    } else {
        let from = spec.changes.iter().map(|c| c.from).min().unwrap();
        let to = spec.changes.iter().map(|c| c.to.unwrap_or(c.from)).max().unwrap();
        let grow: isize = spec.changes.iter().map(|c| len16(&c.insert) as isize - (c.to.unwrap_or(c.from) - c.from) as isize).sum();
        Some((from, to, (to as isize + grow) as usize))
    };
    let event = span.map(|(from, _to, to_b)| HistEvent {
        changes: Some(Changes { target: start.doc.as_str().to_string(), after: vec![(from, to_b)] }),
        start_selection: None,
        selections_after: vec![],
    });
    if let Some(fh) = &spec.from_history {
        let item = event.map(|mut e| {
            e.start_selection = Some(fh.selection);
            e
        });
        let other = if fh.side == 0 { &state.undone } else { &state.done };
        let other = match item {
            Some(item) => update_branch(other, other.len(), MIN_DEPTH, item),
            None => add_selection(other, start.selection),
        };
        return if fh.side == 0 {
            History { done: fh.rest.clone(), undone: other, prev_time: 0.0, prev_user_event: None }
        } else {
            History { done: other, undone: fh.rest.clone(), prev_time: 0.0, prev_user_event: None }
        };
    }
    if spec.skip_history {
        return state.clone();
    }
    let time = spec.time.unwrap_or_else(now);
    let user_event = spec.user_event.clone();
    if let (Some(mut event), Some((from, to, _))) = (event, span) {
        event.start_selection = Some(start.selection);
        let joinable = user_event.as_deref().map(|u| {
            let ok = |p: &str| u == p || u.starts_with(&format!("{p}."));
            ok("input.type") || ok("delete")
        });
        let mut done = state.done.clone();
        let last = done.last().cloned();
        let join = match &last {
            Some(l) => {
                l.changes.as_ref().map(|c| !c.after.is_empty()).unwrap_or(false)
                    && joinable.unwrap_or(true)
                    && ((l.selections_after.is_empty() && time - state.prev_time < NEW_GROUP_DELAY && is_adjacent(&l.changes.as_ref().unwrap().after, (from, to)))
                        || user_event.as_deref() == Some("input.type.compose"))
            }
            None => false,
        };
        if join {
            let l = last.unwrap();
            let lc = l.changes.unwrap();
            let s = span.unwrap();
            let mut after: Vec<(usize, usize)> = lc.after.iter().map(|&(f, t)| (map_pos(f, s, -1), map_pos(t, s, 1))).collect();
            after.push((s.0, s.2));
            after.sort_unstable();
            let mut merged: Vec<(usize, usize)> = vec![];
            for r in after {
                match merged.last_mut() {
                    Some(m) if r.0 <= m.1 => m.1 = m.1.max(r.1),
                    _ => merged.push(r),
                }
            }
            let joined = HistEvent { changes: Some(Changes { target: lc.target, after: merged }), start_selection: l.start_selection, selections_after: vec![] };
            let n = done.len();
            done = update_branch(&done, n - 1, MIN_DEPTH, joined);
        } else {
            let n = done.len();
            done = update_branch(&done, n, MIN_DEPTH, event);
        }
        return History { done, undone: vec![], prev_time: time, prev_user_event: user_event };
    }
    if spec.selection.is_some() {
        let last = state.done.last().map(|e| e.selections_after.as_slice()).unwrap_or(&[]);
        if let Some(l) = last.last() {
            let is_select = user_event.as_deref().map(|u| u == "select" || u.starts_with("select.")).unwrap_or(false);
            if time - state.prev_time < NEW_GROUP_DELAY && user_event == state.prev_user_event && is_select && same_shape(l, &start.selection) {
                return state.clone();
            }
        }
        return History { done: add_selection(&state.done, start.selection), undone: state.undone.clone(), prev_time: time, prev_user_event: user_event };
    }
    state.clone()
}

fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64() * 1000.0).unwrap_or(0.0)
}

/// HistoryState.pop: the undo or redo transaction, if the branch has one.
fn pop(state: &EditorState, side: usize, only_selection: bool) -> Option<TransactionSpec> {
    if !state.resolved().history {
        return None;
    }
    let h = &state.history;
    let branch = if side == 0 { &h.done } else { &h.undone };
    let event = branch.last()?;
    let selection = event.selections_after.first().copied().unwrap_or(state.selection);
    if only_selection && !event.selections_after.is_empty() {
        let sel = *event.selections_after.last().unwrap();
        return Some(TransactionSpec {
            selection: Some((sel.anchor, Some(sel.head))),
            from_history: Some(FromHistory { side, rest: pop_selection(branch), selection }),
            user_event: Some(if side == 0 { "select.undo" } else { "select.redo" }.into()),
            ..Default::default()
        });
    }
    let changes = event.changes.as_ref()?;
    let rest = branch[..branch.len() - 1].to_vec();
    let (from, to, insert) = crate::widget::one_change(state.doc.as_str(), &changes.target);
    let sel = event.start_selection.unwrap_or_default();
    Some(TransactionSpec {
        changes: if from == to && insert.is_empty() { vec![] } else { vec![crate::state::Change::new(from, to, &insert)] },
        selection: Some((sel.anchor, Some(sel.head))),
        from_history: Some(FromHistory { side, rest, selection }),
        user_event: Some(if side == 0 { "undo" } else { "redo" }.into()),
        ..Default::default()
    })
}

pub fn undo(state: &EditorState) -> Option<TransactionSpec> {
    pop(state, 0, false)
}
pub fn redo(state: &EditorState) -> Option<TransactionSpec> {
    pop(state, 1, false)
}
pub fn undo_selection(state: &EditorState) -> Option<TransactionSpec> {
    pop(state, 0, true)
}
pub fn redo_selection(state: &EditorState) -> Option<TransactionSpec> {
    pop(state, 1, true)
}
