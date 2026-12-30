# ui-schema-rust

**an unofficial Rust translation of UI Schema.** 

> **Beta.** This is a beta. The public API (below, under "What is public") may still change before 1.0; each change is listed in CHANGELOG.md and UPGRADING.md, and a semver check against the last published version runs before every release.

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
TypeScript declaration: 362 of 362 exports get plain Rust types (`&str`, `f64`, `bool`, `Key`, slices,
`Option`, closures); the rest take and give `Value`, the translated code's own value (JSON values,
`undefined`, functions and Immutable.js-style collections, which UI Schema keeps schemas in). The docs of each export carry the
original's JSDoc, its TypeScript declaration and a link to its source. `API.md` lists every export and its Rust form.

`Value` is not `Send`: one library's values stay on one thread, as they would in one JavaScript realm.

## Recommended app settings

The crates can't set these for you: put them in your app's own `Cargo.toml` and `main.rs`.

```toml
[profile.release]
lto = "fat"
codegen-units = 1
panic = "abort"

[dependencies]
mimalloc = "0.1"
```

```rust,ignore
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;
```

Desktop and mobile apps may set `panic = "abort"` if they accept that any bug closes the app. Servers should keep `panic = "unwind"` and wrap each request in `std::panic::catch_unwind` (in 20,000 fuzzed schema and value pairs nothing panicked, and after a panic caught in a callback the same thread answers as before). Neither setting stops a stack overflow: a circular `$ref` or data nested about 1,000 deep aborts the process (JavaScript throws a RangeError there), so a server that takes schemas from others should reject `$ref` cycles and deep nesting first, or validate in a child process. Measured natively:
- First check of a new schema: 38 ms with the default release profile, 31 to 36 ms with these settings and mimalloc
- Validation 14% faster, drawing 10% faster, a keystroke 6% faster, the demo binary 34 MB to 23 MB (fat LTO, one codegen unit, panic abort)
- 1,000 schema checks: 855 to 955 ms with the default release profile, 682 to 727 ms with these settings (the original JavaScript 754 to 946)
- `panic = "abort"` alone shrinks a desktop form app from 22.1 to 18.6 MB stripped (16%; the unwinding tables are 2.8 MB). Nothing in a desktop app catches a panic, so it loses nothing; web builds already abort

Don't use `opt-level = "s"` or `"z"` natively: 13 to 20% slower. These settings were not measured for WebAssembly.
This repository's own examples build with the same profile and allocator.

### Profile-guided build (optional)

A JavaScript engine watches code run and optimises for what it saw. Rust compiles ahead of time, so you give the
compiler a training run: build your app instrumented, use it the way people will, then build it again with what was
recorded. It is a compiler setting, so answers don't change.

```sh
rustup component add llvm-tools
RUSTFLAGS="-Cprofile-generate=$PWD/target/pgo/raw" cargo build --release --target-dir target/pgo-train
./target/pgo-train/release/your-app          # the training run: your app's usual work, or a program that does it
"$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/llvm-profdata" \
  merge -o target/pgo/merged.profdata target/pgo/raw
RUSTFLAGS="-Cprofile-use=$PWD/target/pgo/merged.profdata" cargo build --release
```

Measured natively:
- A development build close to this release, trained by a program that checks forms: a complicated form 27 to 19.5 ms, ahead of the original JavaScript (22.6 ms) on every checking row measured
- 0.4.1 with the settings above, trained on checks and edits of a different schema: a whole form 18.4 to 11.6 ms, a new schema 22.7 to 15.5 ms, a new complex schema 42.2 to 28.1 ms, a chain of edits 5.0 to 3.7 ms (25 to 37% faster)
- A whole desktop app (drawing and typing, trained by its own screens and fields): a form app 15 to 17% faster, an app with a dock of panels 3 to 6% (its frames are mostly page layout, which the profile barely changes)
- Trained only by the form crate's 30 demo screens: 25 to 30% faster on the same rows
- Trained by this repository's own tests (built unwinding, as tests must be): checks 19 to 27% faster, re-checks after an edit unchanged, and one path the tests never take (a single field set on a large map) 16% slower

- The training build and the final build must compile these crates the same way: same features, same profile settings. A profile from another crate graph fits nothing and gains nothing (measured: 0 to 9%).
- `cargo test` can't be the training run when the profile says `panic = "abort"`: tests always unwind. Train with a program, or build both with `--config 'profile.release.panic="unwind"'`.
- Code the training run never takes is laid out as cold and can run slower (up to 16% here), so train on everything your app does often.

What it costs:
- Build time: the app is compiled twice with a training run between, about 2.5 times the plain build from empty (a form app 5 min 9 s to 13 min 3 s, a dock app 8 min 17 s to 20 min 29 s, 4 cores). Keep the merged profile and rebuild with it while the code and the compiler stay the same: that build takes as long as a plain one.
- App size: about 5% larger (a form app 27.6 MB to 28.9 MB).

Where it works:
- Native builds on Linux, macOS and Windows: the targets whose Rust standard library ships the profiler runtime (`rustup component add llvm-tools` adds llvm-profdata). The commands above are for a Unix shell; on Windows run them from Git Bash, or set `RUSTFLAGS` the PowerShell way.
- Not for WebAssembly: wasm32-unknown-unknown has no profiler runtime, so a browser build stays the plain release build.
- Cross-compiled apps (a phone build made on a desktop) need the training run on the device and its profile copied back; this guide does not cover that.

## What is public

The public API, which the semver check holds to the last published version:

- each crate's typed functions, structs and enums (their names follow the original's exports in snake_case)
- `Value`, `Error`, `Key` and `Result` re-exported at each crate's root
- `ui_schema_rust_form::Form` and `FieldError`
- `register()` in each crate

Modules hidden from the docs (`rt`, `adapters`, `bridge`, `model`, `support`, `__translated`, and the `lit!`/`slot!` macros) and the whole `ui-schema-rust-runtime` crate are what the generated code calls; they change in any release, without a deprecation. Moving from an earlier version: UPGRADING.md.

Run and tested: Linux (native, every test) and the web (wasm32-unknown-unknown, in headless Chromium). Compiled only, never run: Windows and macOS (`cargo check` passes; Windows' test suite has not finished a run yet), and iOS. Android: `cargo check` of the crates passes, but an app also needs eframe's `android-game-activity` (or `android-native-activity`) feature, because a plain `eframe = "0.37"` does not compile for Android (AccessKit needs it); no Android build has been run.

Known gaps inherited from the original:

- Three icon buttons on the demo's main screen have no accessible name: UI Schema's own demo gives them none, and the translation adds nothing the original lacks.

## How it is made

Nothing in this folder is written or edited by hand after generation. One command in the translator's repository
rebuilds all of it from UI Schema's source at the pinned commit:

```sh
node convert/cli.mjs package release ui-schema-rust
```

1. Each package's TypeScript is read into BPMN step models (one process per function; decisions, loops, calls and
   library calls as steps), and its unit tests into cases.
2. A writer turns the step models into Rust (`src/model.rs`, 20202 lines). It keeps JavaScript's semantics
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

`cargo test` here runs **1397** of the original's unit-test assertions translated to Rust, in every package that has tests: **1397 pass, 0 fail**.
0 of the original's 1397 test cases are not translated to Rust tests yet, by reason:

| Package | Test cases | As Rust tests | Not yet, and why |
| --- | --- | --- | --- |
| `@ui-schema/json-pointer` | 59 | 59 | none |
| `@ui-schema/ui-schema` | 334 | 334 | none |
| `@ui-schema/json-schema` | 661 | 661 | none |
| `@ui-schema/dictionary` | 0 | 0 | none |
| `@ui-schema/react` | 254 | 254 | none |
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

## Recorded uses

Calls recorded while the original's own tests ran, replayed here as Rust tests and matched with the original's answers:
**1325 pass, 0 differ**.

| Recorded from | Pass | Differ |
| --- | --- | --- |
| `ui_schema` | 201 | 0 |
| `dictionary` | 16 | 0 |
| `ds_bootstrap` | 337 | 0 |
| `ds_material` | 323 | 0 |
| `engine` | 150 | 0 |
| `json_schema` | 124 | 0 |
| `kit_dnd` | 93 | 0 |
| `material_dnd` | 41 | 0 |
| `material_pickers` | 0 | 0 |
| `pro` | 40 | 0 |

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

`cargo test -p ui-schema-rust-form` draws all 30 of UI Schema's demo screens headlessly, three frames each, without an error.

## What's missing

- Colour widgets (`material-color`, `material-colorful`) and the code editor widgets (`kit-codemirror`, `material-code`) are in their own repositories, ui-schema-rust-color and ui-schema-rust-codemirror, at the same version.
- Material UI look, still different in Rust: a table's columns of inputs (its date cells) are narrower than a browser's, whose inputs ask for their own width. Sliders, tables (headers on two lines, rows, date cells, rows-per-page select, the delete button), radio and checkbox groups and the buttons beside list items match Material UI; icons are drawn from Material UI's own icon shapes. What a screen reader hears matches Material UI 7 in Chromium on all 29 example screens (reports of the drag, date and colour thread).
- Bootstrap's look: give the screen `"look": "bootstrap"` (`Form::from_screen`) and `ds-bootstrap` draws with Bootstrap 5.3.7's own values; the font differs. `pro` has no tests of its own in the original.
- Date and time pickers (`material-pickers`) format and read dates in any of 387 languages (Luxon's and CLDR's data); their popups, the select menus and dialogs share one set of rules (placement, Escape, a press outside, focus going back). Drag and drop (`kit-dnd`, `material-dnd`) previews are drawn by egui, not by a browser's HTML5 drag image.
- Stepper and rich text: UI Schema's demo leaves them to custom widgets, so the demo screens show `missing-custom-Stepper` and `missing-custom-TextRich`, as the original's demo does without them.
- Speed: the translated code keeps JavaScript's value model; json-schema validation is still slower than UI Schema in Node. Each version's measured timings are in `CHANGELOG.md`.
- Unicode normalization (`String.prototype.normalize`) of non-ASCII text isn't available in the native build.



## Licences

- UI Schema is MIT-licensed, Copyright (c) 2025 Michael Becker. This crate is a translation of it, so its notice is
  kept in `NOTICE.md` and applies to the translated code.
- Our own code here (the runtime, adapters and the generated output's arrangement) is offered under MIT (`LICENSE`).
- `imbl` (MPL-2.0) is used unmodified from crates.io. Every crate the build uses and its licence: `THIRD_PARTY.md`
  (read from `cargo metadata`).
