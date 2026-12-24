# ui-schema-rust

**an unofficial Rust translation of UI Schema.** 

[UI Schema](https://github.com/ui-schema/ui-schema) is Michael Becker's ([bemit](https://bemit.codes)) set of
TypeScript packages for building forms from JSON Schema. This folder holds `@ui-schema/json-pointer`, `@ui-schema/ui-schema`, `@ui-schema/json-schema`
translated to Rust, from commit [`7c943fef9`](https://github.com/ui-schema/ui-schema/tree/7c943fef9b148cffa0dad7f3dd6ebbb35aa5f774). It is
**not** an official UI Schema release and is not endorsed by its author. It covers 3 of UI Schema's
15 published packages so far.

Speed: the translated code keeps JavaScript's value model, so it is not yet faster than the original; validation
in particular is currently slower than UI Schema running in Node. Making it fast is later work in the translator.

## Use

```rust
use ui_schema_rust::json_pointer::{escape_pointer, pointer_to_key_seq, resolve_pointer};
use ui_schema_rust::{Key, Value};

let data = Value::from_json(r#"{"a": {"b/c": [10, 20]}}"#)?;
assert_eq!(escape_pointer("b/c")?, "b~1c");
assert_eq!(resolve_pointer("/a/b~1c/1", &data)?.as_f64(), Some(20.0));
assert_eq!(pointer_to_key_seq("/a/0")?, vec![Key::from("a"), Key::from("0")]);
# Ok::<(), ui_schema_rust::Error>(())
```

One module per original package: `ui_schema_rust::json_pointer` (`@ui-schema/json-pointer`), `ui_schema_rust::ui_schema` (`@ui-schema/ui-schema`), `ui_schema_rust::json_schema` (`@ui-schema/json-schema`). Each
exported function keeps its original name in snake_case. Its parameter and return types come from the original's
TypeScript declaration: 44 of 103 exports get plain Rust types (`&str`, `f64`, `bool`, `Key`, slices,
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
2. A writer turns the step models into Rust (`src/model.rs`, 9868 lines). It keeps JavaScript's semantics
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
| `src/adapters/` | the libraries the original imports, written in Rust: Immutable.js collections (over `imbl`), JavaScript built-ins, and, for the UI build, React and Material UI drawn with egui |
| `src/support.rs` | `Value`, `Key`, `Error` and the conversions the typed API uses |
| `tests/support/mod.rs` | the matchers (jest's toBe, toStrictEqual) the generated tests call |

## What matches the original, and what doesn't yet

`cargo test` here runs **319** of the original's unit-test assertions translated to Rust: **319 pass, 0 fail**.
735 of the original's 1054 test cases are not translated to Rust tests yet, by reason:

| Package | Test cases | As Rust tests | Not yet, and why |
| --- | --- | --- | --- |
| `@ui-schema/json-pointer` | 59 | 54 | 5 passes a function written in the test (JavaScript source) |
| `@ui-schema/ui-schema` | 334 | 111 | 223 a test program (several steps, or values read from files) |
| `@ui-schema/json-schema` | 661 | 154 | 506 a test program (several steps, or values read from files); 1 calls a library function inside the test's values |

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

The answers that differ come from 3 causes, each being fixed in the translator:

- `for...in` over an Immutable.js value visits nothing in Rust, so `is_equal_object_contents(Map{k:1}, {})` answers true where the original answers false
- `is_equal_object(prev, next)` answers false where the original answers true when the props object or a function in it is made anew on each render (6 argument sets, 12 calls)
- the root branch's value function is anonymous in the original and named `value` in Rust (`walk_branch`, 40 calls)

Not in this release yet: the React and Material UI widget packages drawn with egui (in progress in the translator), 
the remaining UI Schema packages, and a `Send` value type.

## Licences

- UI Schema is MIT-licensed, Copyright (c) 2025 Michael Becker. This crate is a translation of it, so its notice is
  kept in `NOTICE.md` and applies to the translated code.
- Our own code here (the runtime, adapters and the generated output's arrangement) is offered under MIT (`LICENSE`).
- `imbl` (MPL-2.0) is used unmodified from crates.io. Every crate the build uses and its licence: `THIRD_PARTY.md`
  (read from `cargo metadata`).
