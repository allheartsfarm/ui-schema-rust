//! `@codemirror/view`'s `EditorView` and `ViewUpdate` without a DOM: dispatch, update listeners, destroy, and the
//! editor element's class attribute (`EditorView.editorAttributes`). egui draws the view (crate::widget).

use crate::state::{EditorState, TransactionInfo, TransactionSpec};

/// What `EditorView.updateListener` callbacks get.
pub struct ViewUpdate<'a> {
    /// `update.docChanged`
    pub doc_changed: bool,
    /// `update.transactions`
    pub transactions: Vec<TransactionInfo>,
    /// `update.state`
    pub state: &'a EditorState,
    /// `update.startState`
    pub start_state: &'a EditorState,
    /// `update.view.destroyed`
    pub view_destroyed: bool,
}

impl ViewUpdate<'_> {
    /// `update.state.doc.toString()`
    pub fn doc(&self) -> &str {
        self.state.doc.as_str()
    }
}

pub struct EditorView {
    pub state: EditorState,
    pub destroyed: bool,
    /// `cm-focused` on the editor element
    pub focused: bool,
    /// the pointer is over the editor (`:hover`)
    pub hovered: bool,
}

impl EditorView {
    /// `new EditorView({state})`
    pub fn new(state: EditorState) -> Self {
        EditorView { state, destroyed: false, focused: false, hovered: false }
    }

    /// `view.dispatch(spec)`: applies the transaction, then (unless destroyed) calls every update listener of the
    /// new state, in facet order.
    pub fn dispatch(&mut self, spec: TransactionSpec) -> Result<(), String> {
        let (next, info) = self.state.apply(&spec)?;
        let start = std::mem::replace(&mut self.state, next);
        if self.destroyed {
            return Ok(());
        }
        let update = ViewUpdate {
            doc_changed: info.doc_changed,
            transactions: vec![info],
            state: &self.state,
            start_state: &start,
            view_destroyed: false,
        };
        for l in self.state.resolved().listeners.clone() {
            l(&update);
        }
        Ok(())
    }

    /// `view.destroy()`
    pub fn destroy(&mut self) {
        self.destroyed = true;
    }

    /// The editor element's class attribute: `cm-editor`, `cm-focused` when focused, then each
    /// `editorAttributes` class, last facet value first (CodeMirror's `attrsFromFacet` walks the values backwards
    /// and `combineAttrs` appends). An empty class still adds its space, as in the browser.
    pub fn class_attribute(&self) -> String {
        let mut cls = String::from("cm-editor");
        if self.focused {
            cls.push_str(" cm-focused");
        }
        for attrs in self.state.resolved().attributes.iter().rev() {
            for (k, v) in attrs {
                if k == "class" {
                    cls.push(' ');
                    cls.push_str(v);
                }
            }
        }
        cls
    }

    /// The classes calling code added (`invalid`, ...), in the element's order.
    pub fn user_classes(&self) -> Vec<String> {
        self.class_attribute().split_whitespace().filter(|c| !c.starts_with("cm-")).map(String::from).collect()
    }

    /// Other editor attributes: the first facet value that sets a name wins (values are combined backwards).
    pub fn attribute(&self, name: &str) -> Option<String> {
        let mut found = None;
        for attrs in self.state.resolved().attributes.iter().rev() {
            for (k, v) in attrs {
                if k == name && k != "class" {
                    found = Some(v.clone());
                }
            }
        }
        found
    }

    /// A content attribute (`aria-label` ...): the first facet value that sets it wins, as for editor attributes.
    pub fn content_attribute(&self, name: &str) -> Option<String> {
        let mut found = None;
        for attrs in self.state.resolved().content_attributes.iter().rev() {
            for (k, v) in attrs {
                if k == name && k != "class" {
                    found = Some(v.clone());
                }
            }
        }
        found
    }

    pub fn has_class(&self, cls: &str) -> bool {
        self.class_attribute().split_whitespace().any(|c| c == cls)
    }
}
