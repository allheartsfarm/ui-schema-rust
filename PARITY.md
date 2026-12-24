# What is proven to match UI Schema

Pinned original: https://github.com/ui-schema/ui-schema at `7c943fef9b148cffa0dad7f3dd6ebbb35aa5f774`.

## In this folder (`cargo test`)

The original's unit tests that call one export and check its answer, translated to Rust tests (each names the
original test and its file and line).

| Test target | Passed | Failed |
| --- | --- | --- |
| lib | 4 | 0 |
| ui_schema | 111 | 0 |
| screens | 1 | 0 |
| json_pointer | 54 | 0 |
| json_schema | 154 | 0 |
| doc | 0 | 0 |

## Not translated to Rust tests yet

- `@ui-schema/json-pointer`: 5 passes a function written in the test (JavaScript source)
- `@ui-schema/ui-schema`: 223 a test program (several steps, or values read from files)
- `@ui-schema/json-schema`: 506 a test program (several steps, or values read from files); 1 calls a library function inside the test's values

The translator proves these on the same Rust code compiled to WebAssembly, with the original's own jest suite and its
recorded calls; the counts of those runs are published with the translator, not here.

## Packages and crates

Every package is one crate, with the same dependencies inside the set as its package.json (checked by `package release`).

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

## The writer's own report

- Processes written: 255
- Places the writer could not translate (each would throw if reached): 0
- Exports with no Rust function: 0
