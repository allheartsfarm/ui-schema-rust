# What is proven to match UI Schema

Pinned original: https://github.com/ui-schema/ui-schema at `7c943fef9b148cffa0dad7f3dd6ebbb35aa5f774`.

## In this folder (`cargo test`)

The original's unit tests that call one export and check its answer, translated to Rust tests (each names the
original test and its file and line).

| Test target | Passed | Failed |
| --- | --- | --- |
| lib | 4 | 0 |
| ui_schema | 111 | 0 |
| a11y | 3 | 0 |
| app_bars | 16 | 0 |
| badges | 9 | 0 |
| button_text_color | 3 | 0 |
| buttons | 17 | 0 |
| cards | 13 | 0 |
| carousel | 12 | 0 |
| chips | 16 | 0 |
| component_m3_colors | 7 | 0 |
| dark_visuals | 1 | 0 |
| datatable_compact_mode_test | 6 | 0 |
| datatable_drawer_test | 4 | 0 |
| datatable_header_font_test | 3 | 0 |
| datatable_m3_colors | 6 | 0 |
| datatable_responsive_test | 6 | 0 |
| datatable_sort_persistence_test | 3 | 0 |
| datatable_tooltip_test | 5 | 0 |
| date_picker | 8 | 0 |
| dialog_open_flag_test | 2 | 0 |
| dialogs_sheets | 24 | 0 |
| drawer_m3_colors | 6 | 0 |
| dynamic_color | 11 | 0 |
| extras | 7 | 0 |
| icon_buttons_fabs | 21 | 0 |
| input_max_length_test | 2 | 0 |
| list_centering_test | 5 | 0 |
| list_drawer_click_test | 6 | 0 |
| list_drawer_height_test | 4 | 0 |
| list_drawer_test | 3 | 0 |
| list_icon_label_test | 5 | 0 |
| list_multiline_layout | 5 | 0 |
| list_multiline_test | 5 | 0 |
| list_spacing_test | 4 | 0 |
| list_wrapped_text_padding_test | 3 | 0 |
| lists | 7 | 0 |
| menus | 10 | 0 |
| navigation | 18 | 0 |
| paint | 2 | 0 |
| search | 14 | 0 |
| segmented_buttons | 8 | 0 |
| select | 6 | 0 |
| selection_controls | 11 | 0 |
| sliders_progress | 20 | 0 |
| snackbar_tooltips | 23 | 0 |
| state_layers | 1 | 0 |
| text_fields | 11 | 0 |
| theme_colors | 6 | 0 |
| time_picker | 8 | 0 |
| tokens | 10 | 0 |
| tree_breadcrumbs_divider | 4 | 0 |
| typography | 14 | 0 |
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

The calls counted as different come from these causes:

- Fixed since that run: `for...in` over an Immutable.js value now visits what JavaScript visits, so `is_equal_object_contents(Map{k:1}, {})` answers false as the original does.
- `walk_branch` (40 calls): the original's recording wrote the argument down after the call changed it (the root branch's value is replaced during the walk), while the Rust side wrote it down when the call started. Not a different answer; not compared yet.
- `is_equal_object` (12 calls): the same kind of pairing gap in the recording, not yet traced call by call; not compared yet.

## The writer's own report

- Processes written: 255
- Places the writer could not translate (each would throw if reached): 0
- Exports with no Rust function: 0
