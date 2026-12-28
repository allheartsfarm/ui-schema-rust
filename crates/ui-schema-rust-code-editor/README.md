# ui-schema-rust-code-editor

**Early version (0.1.10).** Part of [ui-schema-rust](https://github.com/allheartsfarm/ui-schema-rust). Hand-written (not translated): the adapter the translated code editor widgets run on. Its proofs against CodeMirror live in the translator's repository (adapters/gates/code-editor).

The code-editor adapter for egui (adapter type `code-editor` in `adapters/contract/types.mjs`). It answers the part
of CodeMirror 6 that `@ui-schema/kit-codemirror` and `@ui-schema/material-code` call, so their screens can run in
egui with the same behaviour as in React.

What the two packages use, and where it lives here:

| Package call | CodeMirror | Here |
| --- | --- | --- |
| `createEditorView` | `EditorState.create({doc, extensions})`, `new EditorView` | `EditorState::create`, `EditorView::new` |
| `useCodeMirror` | `Compartment.of` / `.reconfigure`, `EditorView.editable` | `Compartment`, `Extension::Editable` |
| `useExtension` | `StateEffect.appendConfig`, `Prec.lowest`, `EditorView.editorAttributes` | `Effect::AppendConfig`, `Prec`, `Extension::EditorAttributes` |
| `replaceWholeDoc`, `isRemoteChange` | `dispatch({changes, annotations: Transaction.remote})`, `tr.annotation` | `TransactionSpec { remote, .. }`, `TransactionInfo::remote` |
| the change listener | `EditorView.updateListener`, `ViewUpdate.docChanged` | `Extension::UpdateListener`, `ViewUpdate` |
| `useHighlightStyle` | `@lezer/highlight` tags and modifiers, `HighlightStyle.define` | `highlight` (tag sets ported rule for rule) |
| `useEditorTheme` | `EditorView.theme(spec, {dark})` | `theme::Theme`, resolved per state into `theme::Look` |
| the editor on screen | the `cm-editor` element | `CodeEditor` (egui's multi-line text field) |
| the demo's languages | `json()`, `javascript()`, `css()`, `html()` (lezer parsers, `highlightTree`) | `lezer::Lang`, `lezer::tree::highlight_tree` |
| the demo's gutter | `lineNumbers()`, `highlightActiveLineGutter()`, `highlightActiveLine()` | `Extension::LineNumbers` ..., `gutter`, `theme::GutterLook` |
| the demo's keys | `history()`, `closeBrackets()`, `indentOnInput()`, `tabSize`, `keymap.of([...])` | `Extension::History` ..., `commands::demo_keymap`, `history`, `indent`, `syntax` |

Positions count UTF-16 units, as in the browser.

## Languages

`src/lezer/` is a port of `@lezer/lr` 1.4.2's runtime (GLR driver, token cache, error recovery) and of
`highlightTree`, running the grammars' own tables. `src/lezer/tables/*.rs` are generated from the lezer packages by
`node adapters/gates/code-editor/lezer-tables.mjs --node-modules <dir>` (data from `@lezer/json`, `@lezer/javascript`,
`@lezer/css`, `@lezer/html`, MIT licence, Marijn Haverbeke and others); the hand-written tokenizers are ported in
`src/lezer/tokens.rs`. HTML nests JavaScript and CSS as `@codemirror/lang-html` does (scripts by `type`, `style`
elements and attributes, `on*` event attributes).

## Keys and gutter

The demo's editor (react-codemirror's `CustomCodeMirror`) passes a keymap and editing extensions; with
`Extension::Keymap` in the state, `CodeEditor` sends key presses, typing, paste and cut through `commands` before
egui's field sees them. Ported: defaultKeymap with standardKeymap (Linux and Windows names; Mod is egui's command
key), historyKeymap with CodeMirror's grouping, closeBrackets and its Backspace, indentWithTab, indentOnInput,
indentation from the syntax tree with each language's rules, toggleComment, bracket matching, and lang-html's
autoCloseTags. Vertical moves keep a goal column in text columns (a monospace font).

Not bound, and why: the search, fold, completion and lint keys open panels and popups this editor does not draw;
PageUp/PageDown move by the editor's height on screen; the syntax moves (Alt-ArrowLeft/Right, Mod-i) and
toggleTabFocusMode. Not drawn: fold gutter, drop cursor, rectangular and multiple selections (egui's text field keeps
one range), selection-match highlighting, special-character placeholders, bracket-match highlighting. Languages the
demo's package.json lists but never passes: markdown, php, sql.

