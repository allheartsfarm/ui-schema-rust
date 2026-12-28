# ui-schema-rust

**an unofficial Rust translation of UI Schema.** 

[UI Schema](https://github.com/ui-schema/ui-schema) is Michael Becker's ([bemit](https://bemit.codes)) set of
TypeScript packages for building forms from JSON Schema. This folder holds `@ui-schema/json-pointer`, `@ui-schema/ui-schema`, `@ui-schema/json-schema`, `@ui-schema/dictionary`, `@ui-schema/react`, `@ui-schema/ds-material`, `@ui-schema/pro`, `@ui-schema/kit-dnd`, `@ui-schema/material-pickers`, `@ui-schema/material-dnd`, `@ui-schema/ds-bootstrap`
translated to Rust, from commit [`7c943fef9`](https://github.com/ui-schema/ui-schema/tree/7c943fef9b148cffa0dad7f3dd6ebbb35aa5f774). It is
**not** an official UI Schema release and is not endorsed by its author. It covers 11 of UI Schema's
15 published packages so far.

What works and what is still missing: see "What's missing" below.

## Use

```rust
use ui_schema_rust_json_pointer::{escape_pointer, pointer_to_key_seq, resolve_pointer};
use ui_schema_rust_json_pointer::{Key, Value};

let data = Value::from_json(r#"{"a": {"b/c": [10, 20]}}"#)?;
assert_eq!(escape_pointer("b/c")?, "b~1c");
assert_eq!(resolve_pointer("/a/b~1c/1", &data)?.as_f64(), Some(20.0));
assert_eq!(pointer_to_key_seq("/a/0")?, vec![Key::from("a"), Key::from("0")]);
# Ok::<(), ui_schema_rust_json_pointer::Error>(())
```

One crate per original package, with the same dependencies as the original's `package.json` files:

| Crate | From | Depends on |
| --- | --- | --- |
| `ui-schema-rust-json-pointer` | `@ui-schema/json-pointer` | (none in the set) |
| `ui-schema-rust` | `@ui-schema/ui-schema` | `ui-schema-rust-json-pointer` |
| `ui-schema-rust-json-schema` | `@ui-schema/json-schema` | `ui-schema-rust-json-pointer`, `ui-schema-rust` |
| `ui-schema-rust-dictionary` | `@ui-schema/dictionary` | `ui-schema-rust-json-schema`, `ui-schema-rust` |
| `ui-schema-rust-engine` | `@ui-schema/react` | `ui-schema-rust` |
| `ui-schema-rust-ds-material` | `@ui-schema/ds-material` | `ui-schema-rust-engine`, `ui-schema-rust` |
| `ui-schema-rust-pro` | `@ui-schema/pro` | `ui-schema-rust-engine`, `ui-schema-rust` |
| `ui-schema-rust-kit-dnd` | `@ui-schema/kit-dnd` | (none in the set) |
| `ui-schema-rust-material-pickers` | `@ui-schema/material-pickers` | `ui-schema-rust-engine` |
| `ui-schema-rust-material-dnd` | `@ui-schema/material-dnd` | `ui-schema-rust-ds-material`, `ui-schema-rust-kit-dnd`, `ui-schema-rust-engine`, `ui-schema-rust` |
| `ui-schema-rust-ds-bootstrap` | `@ui-schema/ds-bootstrap` | `ui-schema-rust-engine`, `ui-schema-rust` |
| `ui-schema-rust-runtime` | (the runtime they all run on: JavaScript's value rules, Immutable.js over imbl, the typed values) | |

Each crate's exports are at its root. Each
exported function keeps its original name in snake_case. Its parameter and return types come from the original's
TypeScript declaration: 239 of 362 exports get plain Rust types (`&str`, `f64`, `bool`, `Key`, slices,
`Option`, closures); the rest take and give `Value`, the translated code's own value (JSON values,
`undefined`, functions and Immutable.js-style collections, which UI Schema keeps schemas in). The docs of each export carry the
original's JSDoc, its TypeScript declaration and a link to its source. `API.md` lists every export and its Rust form.

`Value` is not `Send`: one library's values stay on one thread, as they would in one JavaScript realm.

## How it is made

Nothing in this folder is written or edited by hand after generation. One command in the translator's repository
rebuilds all of it from UI Schema's source at the pinned commit:

```sh
node convert/cli.mjs package release ui-schema-rust
```

1. Each package's TypeScript is read into BPMN step models (one process per function; decisions, loops, calls and
   library calls as steps), and its unit tests into cases.
2. A writer turns the step models into Rust (`src/model.rs`, 8342 lines). It keeps JavaScript's semantics
   (strict equality, UTF-16 string lengths, `undefined`), because the proof is that it answers exactly as the original.
   That makes `model.rs` read like translated JavaScript, not like hand-written Rust; the typed modules are the API.
3. The typed API modules, the tests, this README, `API.md`, `PARITY.md`, the licence files and `Cargo.toml` are
   written by the same command, which then builds the crate and runs its tests and writes the counts below.

### What is generated and what is hand-written

Generated from UI Schema's source: `src/model.rs`, `src/json_pointer.rs`, `src/ui_schema.rs`, `src/json_schema.rs`,
`src/lib.rs`, `tests/json_pointer.rs`, `tests/ui_schema.rs`, `tests/json_schema.rs`, and every document here.

Hand-written once, the same for every package the pipeline translates (copied from the translator unchanged):

| Path | What it is |
| --- | --- |
| `src/rt.rs` | JavaScript's value model and operators in Rust (numbers, strings as UTF-16, objects, errors, regular expressions through `regress`) |
| `src/bridge.rs` | JSON encoding of values; the WebAssembly entry the proof harness calls |
| `src/adapters/` | the libraries the original imports, written in Rust: Immutable.js collections (over `imbl`), JavaScript built-ins, and, for the UI crates, the parts of React and Material UI the widgets call, answered in Rust and drawn with egui (no React or browser needed) |
| `src/support.rs` | `Value`, `Key`, `Error` and the conversions the typed API uses |
| `tests/support/mod.rs` | the matchers (jest's toBe, toStrictEqual) the generated tests call |
| `crates/ui-schema-rust-form/src/form.rs` | `Form`: builds the root element and hands it to the egui drawing each frame |
| `crates/ui-schema-rust-form/examples/demo/main.rs` | the eframe demo window (schema list, form, values) |
| `crates/ui-schema-rust-form/tests/screens.rs` | test template that draws every demo screen headlessly (its screen list is generated) |
| `the form's host component` | the demo's binding and providers as one component (ours, TSX), translated by the pipeline with the packages |
| `crates/ui-schema-rust-form/examples/quickstart.rs` | the smallest complete app (one schema, the form, its values) |

## What matches the original, and what doesn't yet

`cargo test` here runs **1054** of the original's unit-test assertions translated to Rust: **1054 pass, 0 fail**.
0 of the original's 1333 test cases are not translated to Rust tests yet, by reason:

| Package | Test cases | As Rust tests | Not yet, and why |
| --- | --- | --- | --- |
| `@ui-schema/json-pointer` | 59 | 59 | none |
| `@ui-schema/ui-schema` | 334 | 334 | none |
| `@ui-schema/json-schema` | 661 | 661 | none |
| `@ui-schema/dictionary` | 0 | 0 | none |
| `@ui-schema/react` | 190 | 190 | none |
| `@ui-schema/ds-material` | 68 | 68 | none |
| `@ui-schema/pro` | 0 | 0 | none |
| `@ui-schema/kit-dnd` | 13 | 13 | none |
| `@ui-schema/material-pickers` | 0 | 0 | none |
| `@ui-schema/material-dnd` | 0 | 0 | none |
| `@ui-schema/ds-bootstrap` | 8 | 8 | none |

Those cases are not unproven: the translator's repository runs the original's whole jest suite against this same
Rust code compiled to WebAssembly (the original's tests unchanged, only the package swapped), plus thousands of calls
recorded from the original's own test runs, replayed on both sides. That harness needs Node and the original
repository, so it lives with the translator, not here. `PARITY.md` has the details and the list of known gaps.

## Known differences

The original's whole test run recorded and replayed with each package swapped for this Rust code (compiled to WebAssembly); each call matched with the original's answer. Writer commit 4d83377c, Dec 24 2026.

| Package | Same | Different | Not compared |
| --- | --- | --- | --- |
| `@ui-schema/json-pointer` | 559 | 0 | 4 |
| `@ui-schema/ui-schema` | 2821 | 52 | 1455 (mostly calls made inside Rust (recursion), which have no JavaScript call to pair with) |
| `@ui-schema/json-schema` | 2796 | 0 | 15 |

The calls counted as different come from these causes:

- Fixed since that run: `for...in` over an Immutable.js value now visits what JavaScript visits, so `is_equal_object_contents(Map{k:1}, {})` answers false as the original does.
- `walk_branch` (40 calls): the original's recording wrote the argument down after the call changed it (the root branch's value is replaced during the walk), while the Rust side wrote it down when the call started. Not a different answer; not compared yet.
- `is_equal_object` (12 calls): the same kind of pairing gap in the recording, not yet traced call by call; not compared yet.

## Forms in egui (`ui-schema-rust-form`)

`ui-schema-rust-engine` (from `@ui-schema/react`), `ui-schema-rust-ds-material` and `ui-schema-rust-dictionary` are
UI Schema's widget packages translated the same way. Nothing here uses React: the engine's hooks are a small state
runtime the translated widgets call, and every Material UI part they use is drawn with [egui](https://github.com/emilk/egui)
and [egui-material3](https://crates.io/crates/egui-material3). `ui-schema-rust-form` binds them as UI Schema's demo does.

```sh
cargo run --release -p ui-schema-rust-form --example demo
```

```rust,ignore
let mut form = ui_schema_rust_form::Form::new(&schema)?;
// each frame, inside an egui panel:
form.show(ui)?;
let values = form.values();
```

`cargo test -p ui-schema-rust-form` draws all 29 of UI Schema's demo screens headlessly, three frames each, without an error.

## What's missing

- Colour widgets: `material-color` is in the ui-schema-rust-color repository; `material-colorful` is not published yet.
- Material UI look, still different in Rust: sliders (drawn as Material 3 sliders), the table's date cells and rows-per-page select, radio and checkbox rows 2px closer. Icons are drawn from Material UI's own icon shapes.
- The form crate draws Material UI's look only: choosing Bootstrap's look (`ds-bootstrap`) from `ui-schema-rust-form` comes in the next version.
- Date and time pickers (`material-pickers`) and drag and drop (`kit-dnd`, `material-dnd`) are drawn with plain egui parts: the pickers' calendar and clock popups, and drag previews, are simpler than Material UI's and react-dnd's HTML5 backend; dates use Luxon's en-US rules only.
- `ds-bootstrap` is drawn with Bootstrap 5.3.7's look (values read from Bootstrap's own CSS); the font differs. `pro` has no tests of its own in the original.
- Stepper and rich text: UI Schema's demo leaves them to custom widgets, so the demo screens show `missing-custom-Stepper` and `missing-custom-TextRich`, as the original's demo does without them.
- Layout: spacing, line heights and a few widget sizes still differ slightly from the original drawn by Material UI in a browser.
- Speed: the translated code keeps JavaScript's value model, so it is slower than the original; json-schema validation is about 20 times slower than UI Schema in Node today, which large forms feel. Making it fast is later work in the translator.
- Unicode normalization (`String.prototype.normalize`) of non-ASCII text isn't available in the native build.



## Licences

- UI Schema is MIT-licensed, Copyright (c) 2025 Michael Becker. This crate is a translation of it, so its notice is
  kept in `NOTICE.md` and applies to the translated code.
- Our own code here (the runtime, adapters and the generated output's arrangement) is offered under MIT (`LICENSE`).
- `imbl` (MPL-2.0) is used unmodified from crates.io. Every crate the build uses and its licence: `THIRD_PARTY.md`
  (read from `cargo metadata`).
