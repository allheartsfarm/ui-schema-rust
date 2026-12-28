# ui-schema-rust-egui-material3

A temporary copy of [egui-material3](https://crates.io/crates/egui-material3) 0.37.1, unchanged except for two fixes that are offered upstream (pull request 90 at github.com/nikescar/egui-material3). ui-schema-rust's crates use it until egui-material3 releases those fixes, then go back to egui-material3 and this crate is no longer updated. Code in Rust still names it `egui_material3`.

All credit for egui-material3 goes to its authors (see `CREDITS.md`); its licences are kept unchanged (`LICENSE-MIT`, `LICENSE-Apache-2.0`).

## The fixes

| Patch | Why |
| --- | --- |
| `select-highlighted-option.patch` | With an open select menu and nothing chosen yet, egui-material3 highlights the first option but tells AccessKit nothing about it, so a screen reader can't hear where it is. Material Web (and Material UI) give that option as selected, the way a single-select list box's focused option is. Seen on UI Schema's demoMain screen, step 6. Material UI gives only the chosen option as selected (its highlighted option has focus only), so the patch reads the context's temporary bool `ao-select-highlight-selects` (unset: on, as Material Web); the Material UI look sets it off from the mapping's fact MenuItem `highlight-not-selected` (no new API, so the unpatched crate builds the same code). |
| `text-area-line-height.patch` | egui-material3 sizes a text area's rows by the glyphs' height (about 19 at Body Large) instead of Body Large's 24px line height, so a two-row text area is 70 high where Material Web's is 80. Seen on UI Schema's demoMain Comment field. |
| Patch | What to offer upstream |
| --- | --- |
| `select-highlighted-option.patch` | A builder option on `MaterialSelect` (say `highlight_selects(bool)`) choosing whether the option highlighted on open, with nothing chosen, is given to AccessKit as selected (Material Web) or only as focused (Material UI). Our copy reads a context bool instead so the crate's API stays upstream's. |