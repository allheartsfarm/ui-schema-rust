# What is proven to match UI Schema

Pinned original: https://github.com/ui-schema/ui-schema at `7c943fef9b148cffa0dad7f3dd6ebbb35aa5f774`.

## In this folder (`cargo test`)

The original's unit tests that call one export and check its answer, translated to Rust tests (each names the
original test and its file and line).

| Test target | Passed | Failed |
| --- | --- | --- |
| lib | 48 | 0 |
| ui_schema | 334 | 0 |
| ui_schema_recorded | 201 | 0 |
| dictionary | 0 | 0 |
| dictionary_recorded | 16 | 0 |
| ds_bootstrap | 8 | 0 |
| ds_bootstrap_recorded | 337 | 0 |
| ds_material | 68 | 0 |
| ds_material_recorded | 323 | 0 |
| a11y | 3 | 0 |
| app_bars | 16 | 0 |
| badges | 9 | 0 |
| button_text_color | 2 | 1 |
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
| typography | 15 | 0 |
| engine | 254 | 0 |
| engine_recorded | 150 | 0 |
| screens | 2 | 0 |
| validators | 1 | 0 |
| json_pointer | 59 | 0 |
| json_schema | 661 | 0 |
| json_schema_recorded | 124 | 0 |
| kit_dnd | 13 | 0 |
| kit_dnd_recorded | 93 | 0 |
| material_dnd | 0 | 0 |
| material_dnd_recorded | 41 | 0 |
| material_pickers | 0 | 0 |
| material_pickers_recorded | 0 | 0 |
| pro | 0 | 0 |
| pro_recorded | 40 | 0 |
| doc | 0 | 0 |

Failing tests:

- `test_theme_dark_mode_detection`: thread 'test_theme_dark_mode_detection' (11413) panicked at crates/ui-schema-rust-egui-material3/tests/button_text_color.rs:68:9:

## Not translated to Rust tests yet

- `@ui-schema/json-pointer`: none
- `@ui-schema/ui-schema`: none
- `@ui-schema/json-schema`: none
- `@ui-schema/dictionary`: none
- `@ui-schema/react`: none
- `@ui-schema/ds-material`: none
- `@ui-schema/pro`: none
- `@ui-schema/kit-dnd`: none
- `@ui-schema/material-pickers`: none
- `@ui-schema/material-dnd`: none
- `@ui-schema/ds-bootstrap`: none

The translator proves these on the same Rust code compiled to WebAssembly, with the original's own jest suite and its
recorded calls; the counts of those runs are published with the translator, not here.

## Packages and crates

Every package is one crate, with the same dependencies inside the set as its package.json (checked by `package release`).

## The writer's own report

- Processes written: 255
- Places the writer could not translate (each would throw if reached): 0
- Exports with no Rust function: 32 (`dicEN`: type only (no runtime value), `emptyStore`: type only (no runtime value), `mockDefinitions`: type only (no runtime value), `mockProps`: type only (no runtime value), `mockProps`: type only (no runtime value), `MockSchema`: type only (no runtime value), `MockSchemaMetaProvider`: type only (no runtime value), `MockSchemaProvider`: type only (no runtime value), `MockWidgets`: type only (no runtime value), `NoWidget`: type only (no runtime value), `RootContainer`: type only (no runtime value), `tEN`: type only (no runtime value), `TestUIRenderer`: type only (no runtime value), `validate`: type only (no runtime value), `validatePlain`: type only (no runtime value), `virtualWidgets`: type only (no runtime value), `virtualWidgets`: type only (no runtime value), `widgetPlugins`: type only (no runtime value), `widgetPluginsLegacy`: type only (no runtime value), `widgets`: type only (no runtime value), `__dirname`: type only (no runtime value), `MockSchema`: type only (no runtime value), `MockSchemaMetaProvider`: type only (no runtime value), `MockSchemaProvider`: type only (no runtime value), `mocksFolder`: type only (no runtime value), `MockWidgets`: type only (no runtime value), `readSchema`: type only (no runtime value), `App`: type only (no runtime value), `browserT`: type only (no runtime value), `schemaDatePickers`: type only (no runtime value), `ThemerProvider`: type only (no runtime value), `useThemer`: type only (no runtime value))

## Parity per package

Ours of the original's, counted by the release command. Tests: the original's own test cases that run and pass as Rust tests. Exports: each export of the package's source found in the crates. Imports: the crate depends on what its package.json names. Functions: the original's functions with a Rust function. Files: the original's source files, and the Rust modules they are written into today. Model types: the parameters, results and locals of the package's own functions that the model types (annotations and the TypeScript checker).

| Package | Crate | Tests | Exports | Imports | Functions | Plain Rust types | Typed answers checked | Model types | Files |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `@ui-schema/json-pointer` | `ui-schema-rust-json-pointer` | 59 of 59 | 6 of 6 | match, 6 of 6 files | 8 of 8 | 6 of 6 | 55 of 55 | 19 of 25 | 6 files in 1 module |
| `@ui-schema/ui-schema` | `ui-schema-rust` | 334 of 334 | 42 of 42 | match, 27 of 27 files | 96 of 96 | 42 of 42 | 108 of 108 | 285 of 400 | 27 files in 1 module |
| `@ui-schema/json-schema` | `ui-schema-rust-json-schema` | 661 of 661 | 67 of 67 | match, 23 of 23 files | 132 of 132 | 55 of 55 | 155 of 155 | 366 of 507 | 23 files in 1 module |
| `@ui-schema/dictionary` | `ui-schema-rust-dictionary` | 0 of 0 | 7 of 7 | match, 13 of 13 files | 43 of 43 | 13 of 13 | 0 of 0 | 38 of 76 | 13 files in 1 module |
| `@ui-schema/react` | `ui-schema-rust-engine` | 254 of 254 | 167 of 167 | match, 54 of 54 files | 216 of 216 | 94 of 94 | 0 of 0 | 660 of 851 | 54 files in 1 module |
| `@ui-schema/ds-material` | `ui-schema-rust-ds-material` | 68 of 68 | 134 of 134 | match, 51 of 51 files | 206 of 206 | 88 of 88 | 14 of 14 | 1035 of 1302 | 51 files in 1 module |
| `@ui-schema/pro` | `ui-schema-rust-pro` | 0 of 0 | 4 of 4 | match, 1 of 1 files | 20 of 20 | 4 of 4 | 0 of 0 | 58 of 91 | 1 files in 1 module |
| `@ui-schema/kit-dnd` | `ui-schema-rust-kit-dnd` | 13 of 13 | 12 of 12 | match, 10 of 10 files | 27 of 27 | 12 of 12 | 10 of 10 | 137 of 165 | 10 files in 1 module |
| `@ui-schema/material-pickers` | `ui-schema-rust-material-pickers` | 0 of 0 | 3 of 3 | match, 3 of 3 files | 12 of 12 | 3 of 3 | 0 of 0 | 48 of 84 | 3 files in 1 module |
| `@ui-schema/material-dnd` | `ui-schema-rust-material-dnd` | 0 of 0 | 22 of 22 | match, 13 of 13 files | 54 of 54 | 22 of 22 | 0 of 0 | 226 of 316 | 13 files in 1 module |
| `@ui-schema/ds-bootstrap` | `ui-schema-rust-ds-bootstrap` | 8 of 8 | 31 of 31 | match, 15 of 15 files | 55 of 55 | 23 of 23 | 0 of 0 | 205 of 288 | 15 files in 1 module |

### Typed exports with `any` in the original

Counted as typed: the original accepts any value there, and `Value` is exactly that. The recorded calls show what the original's own tests pass; a narrower Rust type would refuse values the original accepts, so it is listed, not used.

- `@ui-schema/json-pointer`: 2 of its typed exports take or answer `any`/`unknown` in the original, which is `Value` in Rust. What the recorded calls pass there: `resolvePointer` arg 2: object or string (21 calls); `walkPointer` arg 2: object (5 calls)
- `@ui-schema/ui-schema`: 12 of its typed exports take or answer `any`/`unknown` in the original, which is `Value` in Rust. What the recorded calls pass there: `isEqual` arg 1: string or number or boolean or null or undefined or map or list, arg 2: string or number or boolean or null or undefined or map or list (16 calls); `schemaTypeToDistinct` arg 1: null or undefined or number or string or list (14 calls)
- `@ui-schema/json-schema`: 17 of its typed exports take or answer `any`/`unknown` in the original, which is `Value` in Rust. What the recorded calls pass there: `checkValueExists` arg 2: string or undefined or number or boolean or list or object (22 calls); `getValueType` arg 1: string or number or boolean or object or list or map (9 calls); `validateConst` arg 1: string or number or boolean or null or object or list, arg 2: string or number or boolean or null or object or list (15 calls); `validateEmail` arg 1: string (15 calls); `validateEnum` arg 2: string or null or number or boolean or list or object or map (42 calls); `validatePattern` arg 1: string or number or list (9 calls); `validateType` arg 1: string or undefined or number or null or boolean or list or object or map (30 calls); `validateTypes` arg 1: string or number or undefined or boolean or null (13 calls)
- `@ui-schema/react`: 8 of its typed exports take or answer `any`/`unknown` in the original, which is `Value` in Rust
- `@ui-schema/ds-material`: 2 of its typed exports take or answer `any`/`unknown` in the original, which is `Value` in Rust. What the recorded calls pass there: `convertStringToNumber` arg 1: string or number (15 calls)
- `@ui-schema/ds-bootstrap`: 5 of its typed exports take or answer `any`/`unknown` in the original, which is `Value` in Rust
