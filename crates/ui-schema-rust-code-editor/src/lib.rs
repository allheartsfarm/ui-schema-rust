//! The code-editor adapter for egui (adapter type `code-editor`, adapters/contract/types.mjs): the part of CodeMirror 6
//! that @ui-schema/kit-codemirror and @ui-schema/material-code call, answered in Rust and drawn with egui.
//!
//! | CodeMirror | here |
//! | --- | --- |
//! | `EditorState.create({doc, extensions})`, `Text` (UTF-16 positions) | [`state::EditorState::create`], [`text::Doc`] |
//! | `Compartment`, `.of`, `.reconfigure`, `StateEffect.appendConfig`, `Prec.*` | [`state::Compartment`], [`state::Effect`], [`state::Prec`] |
//! | `Transaction.remote`, `userEvent`, `changes`, `selection` | [`state::TransactionSpec`] |
//! | `new EditorView`, `dispatch`, `destroy`, `destroyed` | [`view::EditorView`] |
//! | `EditorView.updateListener`, `ViewUpdate` (`docChanged`, `transactions`, `state`) | [`state::Extension::UpdateListener`], [`view::ViewUpdate`] |
//! | `EditorView.editable`, `EditorView.editorAttributes` | [`state::Extension::Editable`], [`state::Extension::EditorAttributes`] |
//! | `EditorView.theme(spec, {dark})` | [`theme::Theme`], resolved per state by [`theme::Look`] |
//! | `@lezer/highlight` `tags` and modifiers, `HighlightStyle.define` | [`highlight`] |
//! | `@lezer/lr` and the lezer grammars, `@codemirror/lang-json`, `-javascript`, `-css`, `-html` (nesting), `highlightTree` | [`lezer`] |
//! | the editor element on screen | [`widget::CodeEditor`] (egui's multi-line text field) |
//!
//! Proof: adapters/gates/code-editor/compare.mjs runs the same stories on the original CodeMirror and on this crate
//! (tests/stories.rs) and needs the same log; tests/languages.rs holds the parser to CodeMirror's trees and
//! highlighting; tests/keys.rs holds the keys to CodeMirror's answers in Chromium. Not drawn or bound (see README):
//! search, folding, completion and lint panels, multiple selections.
// The egui line: Cargo features egui-0-37, egui-0-38 (with several on, the newest wins); `egui::` below names it.
#[cfg(feature = "egui-0-38")]
extern crate egui_0_38 as egui;
#[cfg(all(feature = "egui-0-37", not(any(feature = "egui-0-38"))))]
extern crate egui_0_37 as egui;
#[cfg(not(any(feature = "egui-0-38", feature = "egui-0-37")))]
compile_error!("choose an egui line: turn on one of the features egui-0-37, egui-0-38");


pub mod commands;
pub mod css;
pub mod gutter;
pub mod highlight;
pub mod history;
pub mod indent;
pub mod lezer;
pub mod material;
pub mod state;
pub mod syntax;
pub mod text;
pub mod theme;
pub mod tokens;
pub mod view;
pub mod widget;

pub use state::{Change, Compartment, Effect, EditorState, Extension, Prec, TransactionSpec};
pub use view::{EditorView, ViewUpdate};
pub use widget::CodeEditor;
