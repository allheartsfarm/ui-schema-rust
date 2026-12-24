# What is proven to match UI Schema

Pinned original: https://github.com/ui-schema/ui-schema at `7c943fef9b148cffa0dad7f3dd6ebbb35aa5f774`.

## In this folder (`cargo test`)

The original's unit tests that call one export and check its answer, translated to Rust tests (each names the
original test and its file and line).

| Test target | Passed | Failed |
| --- | --- | --- |
| lib | 3 | 0 |
| json_pointer | 54 | 0 |
| json_schema | 154 | 0 |
| ui_schema | 111 | 0 |
| doc | 2 | 0 |

## Not translated to Rust tests yet

- `@ui-schema/json-pointer`: 5 passes a function written in the test (JavaScript source)
- `@ui-schema/ui-schema`: 223 a test program (several steps, or values read from files)
- `@ui-schema/json-schema`: 506 a test program (several steps, or values read from files); 1 calls a library function inside the test's values

The translator proves these on the same Rust code compiled to WebAssembly, with the original's own jest suite and its
recorded calls; the counts of those runs are published with the translator, not here.

## The writer's own report

- Processes written: 255
- Places the writer could not translate (each would throw if reached): 0
- Exports with no Rust function: 0
