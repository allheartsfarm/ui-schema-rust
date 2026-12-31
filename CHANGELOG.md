# Changelog

## 0.6.1: forms open faster; lists compared whole redraw (beta)

Still a plain translation of UI Schema. No API changes.

- **Forms open faster.** The first frame used to lay out every label twice, once in egui's default fonts and again in
  the form's own. It now installs the look first and lays out once, so a form settles in one frame. Opening a
  200-field form takes about 89 ms against 0.6.0's 104 (16 to 29% less work, depending on the form's size).
- **Fixed: a custom widget that compares two whole lists with `equals()` now redraws** when the list changes. A list
  handed to a built-in method counts as read whole. This was 0.6.0's known issue.
- **Fixed: removing a list row keeps every other row's parts.** A test now guards it, together with typing and row
  edits.

## 0.6.0: typing and redrawing much faster, closing the 1,000-field gap (beta)

Still a plain translation of UI Schema. `Form` and the translated packages' APIs are unchanged. The breaking changes
are in the runtime crate's internal parts (the cycle collector's calls and the `Class` struct); UPGRADING.md lists
each one.

- **Typing is faster, at every form size.** A form now draws its screen straight into egui, and a key press redraws
  only the fields whose values or checks changed (UI Schema's own rules decide what a field reads). On a 200-field
  form a typing frame takes 3.1 ms against 0.5.0's 5.0 (the original JavaScript 8.5); on a 1,000-field form 13.3 ms
  against 43.9 (JavaScript 27.2), which closes 0.5.0's known gap. Each key does about 19% less work on a plain form
  and 37% less on a form with rules, with every frame drawn the same.
- **Checks are faster.** A chain of edits takes 5.7 ms against 6.4 (0.5.0's extra 8% is gone), a new schema's first
  check 22.8 ms against 24.2, a whole form's check 16.4 ms against 18.0.
- **Memory is collected when the app is idle.** The reference-cycle collector now works in small young collections and
  a full one that waits for a moment with no input, so a key press or click never pays for it. A host with no idle
  moment still stays bounded.
- **Smaller app.** A stripped form app is 21.6 MB against 23.6. Peak memory on a 1,000-field form is about 10% higher
  (129 MB against 117); at 200 fields it is slightly lower.
- **Fixed: an accessor set on an object itself was skipped.** Since 0.5.0, reading a property that a class defines as a
  getter ignored a getter put on the instance itself with `Object.defineProperty` (as test spies do) and ran the class's
  getter instead. The instance's own accessor wins again, as in JavaScript.
- **Fixed: a list row added again after a delete wasn't drawn.** In 0.5.0, adding a row to an empty list, deleting it
  and adding another left the new row undrawn. It is drawn now.
- **Known issue: a custom widget that compares two whole lists with `equals()` may not redraw** when the list changes.
  UI Schema's own lists draw correctly. It is fixed in the next version.
- **Each release is now checked in a real browser.** Before publishing, a web form built from these crates is typed into,
  clicked, scrolled and has a popup opened in Chromium, and the release stops on any page error.

The timings above come from one machine in one session, on the build of the redraw change that this release includes.

## 0.5.0: faster whole-form checks; iPad typing fixes (beta)

Still a plain translation of UI Schema. `Form` and the translated packages' APIs are unchanged. The breaking changes
are all in the runtime crate's internal parts: `ObjMore` gains `integrity`, the hand-written `adapters::dates` module
is gone (dates are translated now), and a few internal structs gain fields. UPGRADING.md lists each one.

- **Faster.** Functions that are only ever called with plain lists and objects get a closed copy that skips the general
  path (on by default); index tables for key lists are built only for lists read often enough to pay for them; the cycle
  collector can be told which references don't hold values. The cost is a larger `ui-schema-rust-json-schema` crate and a
  longer build of it.
- **Web forms on touch screens (iPad).** After a tap, the browser places the cursor where you tapped. The keyboard's
  next-field button, up and down arrows and Tab go on past the last field drawn on screen. Pressing and holding in a field, then
  dragging, moves the cursor as in any web form. These fix 0.4.1's two known issues.
- **More of the libraries translated, less written by hand.** Dates in the date pickers come from Luxon and
  `@mui/x-date-pickers` translated with the package (the hand-written date code is gone), and the language's `Intl`,
  `WeakSet`, `parseInt` and class accessors follow the standard. Same answers on every demo screen.
- **Bigger app.** A desktop form app is about 10% larger (32.0 to 35.1 MB) and the web download about 9% larger
  (17.1 to 18.6 MB, 5.03 to 5.35 MB compressed), from the closed copies and the translated libraries.
- **Known: slower than JavaScript at 1,000 fields.** Typing in a 1,000-field form takes 52 to 58 ms a key against
  JavaScript's 34 to 44 (at 200 fields Rust is faster: 5.5 to 6.9 ms against 14.5 to 15.9). A chain of edits does
  about 8% more work than 0.4.1, within timing noise. Both are for the next release.
- **Profile-guided builds (optional, for your app).** The README's new section shows how to build your app with a
  training run: about 30% faster checks, ahead of the original JavaScript, for about 2.5 times the build time and a 5%
  larger app. Native builds only (Linux, macOS, Windows); a crate can't carry it, so your app's build turns it on.

## 0.4.1: faster first checks, smaller web downloads

No breaking changes. Still a plain translation of UI Schema.

- **Faster.** A new schema's first check and a whole form's check take fewer steps (the translator's round six:
  lists walked in place, plain locals, grouped pushes, records declared once across crates). Reference cycles are now
  collected when the app is idle, not during a key press, so a key press is as fast as before 0.4.0's collector.
- **Web typing on touch screens.** The keyboard lifts a focused field above it once, not on every frame, so you can
  scroll away from a focused field and taps land on the field you touch.
- Apps with no JavaScript host read the language's globals as values (`Date`, `Math`, `JSON`, `Number`, `Infinity`,
  `NaN`, `performance.now` ...), as the original does.
- New, opt-in: **`set_app_theme`** (`adapters::material`): an app that sets its own Material theme keeps it after the
  forms' first draw.
- **SVG drawn as shapes only, unless `svg-full` is on.** The Material UI icons are plain paths, so the SVG renderer
  is linked without its text shaper, system fonts and embedded-picture decoders (web form 1,376 KB smaller, brotli
  332 KB; drawn identically). An app that draws SVG text or pictures arriving at run time turns on
  `ui-schema-rust-form`'s `svg-full` feature.
- New, opt-in: **`icon-subset`** on `ui-schema-rust-egui-material3` (and the form crate): Material Symbols built with
  only the symbols an app names in `EGUI_MATERIAL3_ICONS`, plus those the crate's own widgets draw.
- New, opt-in: **egui 0.38.** Every crate that names egui builds on egui 0.37 (default) or 0.38 (feature `egui-0-38`).
- `ui-schema-rust-egui-material3` 0.37.4 carries the SVG, icon-subset and egui 0.38 patches.

Known issues (web forms on touch screens, iPad): a tap at the end of a field's text can put the cursor at the start,
and the keyboard's up and down arrows stop at the last field on screen.

## 0.4.0: typed, faster, safer, smaller apps (beta, breaking)

Still a plain translation of UI Schema: nothing a form user sees is added on top of the original. What changed:

- **Typed API.** Every export of the original has a Rust type (structs, enums for unions, `Option<impl Fn>` for optional
  callbacks). See UPGRADING.md for the changes to code that calls the translated functions directly. `Form` is unchanged.
- **Faster.** Measured natively against 0.3.1 and JavaScript (Chromium), milliseconds, 0.3.1 -> 0.4.0 (JavaScript):
  draw a 200-field form 203 -> 160 (294); recheck after edits x20 12.6 -> 6.5 (12.4); a new schema x20 69 -> 31-39
  (19.5); a key press 15.1 -> 10-11.6 (12.4); memory 56 -> 49.5 MB (171). A new schema's first check is still slower
  than JavaScript's.
- **Limits as JavaScript has them.** A looping or very deep schema or value throws `RangeError` instead of ending the
  process, and native builds go on in more stack as deep as JavaScript does (`more-stack`, on by default). Reference
  cycles are collected, so memory stays flat in long use. A kept answer cache has a size cap.
- **Two forms in one window keep their own state** (0.3 shared it).
- **Web.** The form builds for `wasm32-unknown-unknown` importing nothing but wasm-bindgen's own. In a browser, a layer
  (`web-page` feature, on by default) puts real text fields and roles over egui's canvas, so the page's keyboard, copy
  and paste, autocorrect, dictation, screen readers and pinch zoom work as on a web form. Enter keeps the field, as in
  the original.
- A form's first field label is no longer cut off at the top of a clipped panel.
- `Form::with_validators` passes extra validators (such as UI Schema's optional email check) to UI Schema's own
  `Validator([...])`, as a JavaScript app does; format checks stay off unless you pass one, as in the original.

Known issues:

- Web forms on touch screens: after scrolling, a tap can focus a different field. Typing on a real iPad (focus, paste,
  dictation) is not confirmed yet. Both are being fixed for 0.4.1.
- Android has only been compiled, never run, and the Windows test suite has not finished (see the README's platforms).

Smaller apps: an app now carries only the parts it chooses, as an npm app does by importing them.

1. **Design systems and widget groups are features of `ui-schema-rust-form`.** Material is always in. Turn on
   `bootstrap` (ds-bootstrap's look), `drag` (kit-dnd, material-dnd), `pickers` (material-pickers), or `all` for 0.3's
   behaviour: `ui-schema-rust-form = { version = "0.4", features = ["all"] }`. A screen that reaches a part whose feature
   is off draws the error "… is not in this build: turn on ui-schema-rust-form's "<feature>" feature (or "all")";
   a form that never reaches it draws as before (the binding still names every widget, so a part's widget value is
   made either way and only says so when drawn).
2. **Calling a process by its model id is the runtime's `by-name` feature, off by default.** The typed API calls
   functions directly and needs none of it. Turn it on when a host calls in by name (the WebAssembly `ao_call` export,
   `run_lines`, `__translated::call_process`/`export_value`): `ui-schema-rust-runtime = { version = "0.4", features =
   ["by-name"] }`. Without it, every process the app never reaches can be dropped by the linker.
3. Translated code names its adapter groups' libraries through their own entries (`adapters::styling_port` for Emotion,
   stylis, dom-helpers and Popper; `dnd_port` for react-dnd; `dates_port` for Luxon; `color_port` for the colour
   pickers), so each group is only in an app whose code names it (the colour add-on crates do), or that has `by-name`.
4. **JPEG and WebP decoding in `ui-schema-rust-egui-material3` is its `images` feature, off by default** (PNG stays in).
   An app that shows JPEG or WebP pictures in an image list turns it on:
   `ui-schema-rust-egui-material3 = { version = "0.37", features = ["images"] }`.
5. **Text fields: a click or tap anywhere in the field's box focuses it** (before, only the text's own row did, so
   moving from one field to another often failed on touch screens). In `ui-schema-rust-egui-material3` 0.37.3, with
   the filter select's same fix. No API change.

6. New, opt-in: **`fonts-as-files` on `ui-schema-rust-form`** leaves the Material fonts (Roboto and Material Symbols
   Outlined, 2 MB) out of the binary. The app loads the files `ui_schema_rust_form::FONT_FILES` names (a web app
   fetches and caches them beside the wasm; they are in `ui-schema-rust-egui-material3`'s `resources/fonts/`) and hands
   them to `ui_schema_rust_form::provide_fonts`, before or after the first frame. Web form: 16,655 KB -> 14,597 KB
   (brotli 3,621 -> 3,078 KB), the fonts arriving as five cached files (880 KB brotli).
Sizes (UI Schema validation, wasm32): 3,633 KB -> 2,244 KB, 1,991 KB after `wasm-opt -Oz` (a web build step, see
docs/platform/notes/rust-wasm-size.md in the source repository).

## 0.3.1

A fix for answer reuse, which came in 0.3.0. No public signature changes.

In 0.3.0, a recheck could give back an old answer in these cases:

1. An app's own handler whose state had changed since the last check.
2. An app handler's config changed in place.
3. App handlers were skipped, so whatever they do as they run (such as adding errors to an output) didn't happen.
4. Two callers got the same answer object, so a change one caller made to it showed up for the other.
5. A translated handler that read a module-level variable, or added to a module-level list, after that changed.

The runtime now reuses an answer only when that is safe: never past a function that was not translated (an app's own
handler), never after reading the clock or random numbers, held values and module state compared by their contents,
nothing kept after a call that changed module state, and a fresh answer object on every call. Upgrading from 0.3.0 needs
no code changes. A chain of edits now takes about 1.5 times as long to recheck as in 0.3.0, which is about as fast as
UI Schema in Node; the first check of a new schema takes the same time.

## 0.3.0

A breaking version: the model now keeps the TypeScript checker's own types, so 18 more public functions take or return
typed values instead of `Value` (listed below).

- Validation: schema facts kept once per schema, two rounds of runtime speed work, and an edit rechecks only what it
  changed; answers are the same with that reuse on and off.
- The runtime adds `push_items`, `push_items_or`, `memo_test`, `reuse_call`, `reuse_answers` and `reused_kept`.

### Updating a call

- Typed answers still read like a `Value`: `get(key)` on every answer struct, as in 0.2.0.
- A function that took `args: &[Value]` (a component's props as one list) now takes its props struct, built with
  `Props::from_js(&value.0)?` from the value you passed before.

### Changed signatures

### ui-schema-rust

- `ui_schema::create_map`: `create_map(data: Option<Value>) -> Result<Value>` is now `create_map(data: Option<&Value>) -> Result<Value>`
- `ui_schema::create_ordered_map`: `create_ordered_map(data: Option<Value>) -> Result<Value>` is now `create_ordered_map(data: Option<&Value>) -> Result<Value>`
- `ui_schema::get_fields`: `get_fields(schema: &support::Map<Value>, options: Option<GetFieldsOptions>) -> Result<Value>` is now `get_fields(schema: &support::Map<Value>, options: Option<GetFieldsOptions>) -> Result<GetFieldsResult>`
- `ui_schema::make_canonical`: `make_canonical(options: &Value) -> Result<Value>` is now `make_canonical(options: &Value) -> Result<MakeCanonicalResult>`
- `ui_schema::schema_plugin_stack`: `schema_plugin_stack<TProps: FromJs + IntoJs + Clone + 'static>(props: TProps, schema_plugins: &[SchemaPlugin]) -> Result<Value>` is now `schema_plugin_stack<TProps: FromJs + IntoJs + Clone + 'static>(props: TProps, schema_plugins: &[SchemaPlugin]) -> Result<SchemaPluginProps>`
- `ui_schema::translator_relative`: `translator_relative(args: &[Value]) -> Result<Value>` is now `translator_relative(text: &str, context: Option<TranslatorContext>, schema: Option<&Value>) -> Result<Value>`

### ui-schema-rust-ds-bootstrap

- `ds_bootstrap::group_renderer`: `group_renderer(args: &[Value]) -> Result<Value>` is now `group_renderer(props: &GroupRendererProps) -> Result<Value>`

### ui-schema-rust-ds-material

- `ds_material::table_pagination_actions`: `table_pagination_actions(args: &[Value]) -> Result<Value>` is now `table_pagination_actions(props: &TablePaginationActionsProps) -> Result<Value>`

### ui-schema-rust-engine

- `engine::make_next`: `make_next(widget_renderer: &Value, widget_plugins: Option<Option<ListOfValue>>) -> Result<Value>` is now `make_next(widget_renderer: &Value, widget_plugins: Option<Option<ListOfValue>>) -> Result<NextWidgetPlugin>`
- `engine::use_next`: `use_next(widget_renderer: &Value, widget_plugins: Option<Option<ListOfValue>>) -> Result<Value>` is now `use_next(widget_renderer: &Value, widget_plugins: Option<Option<ListOfValue>>) -> Result<NextWidgetPlugin>`
- `engine::use_schema_combine`: `use_schema_combine(validate: Option<&Value>, schema: &support::Map<Value>, value: &Value) -> Result<Value>` is now `use_schema_combine(validate: Option<&Value>, schema: &support::Map<Value>, value: &Value) -> Result<SomeSchema>`

### ui-schema-rust-json-schema

- `json_schema::inherit_keywords`: `inherit_keywords(keywords: &[TextOrListOfText], should: Option<&Value>) -> Result<Value>` is now `inherit_keywords(keywords: &[TextOrListOfText], should: Option<&Value>) -> Result<InheritKeywordsResult>`
- `json_schema::new_mock_state`: `new_mock_state() -> Result<Value>` is now `new_mock_state() -> Result<NewMockStateResult>`
- `json_schema::new_mock_state_nested`: `new_mock_state_nested() -> Result<Value>` is now `new_mock_state_nested() -> Result<NewMockStateNestedResult>`
- `json_schema::validate_one_of`: `validate_one_of(one_of_schemas: &[support::Map<Value>], value: &Value, params: &Value) -> Result<Value>` is now `validate_one_of(one_of_schemas: &[support::Map<Value>], value: &Value, params: &Value) -> Result<ValidateOneOfResult>`

### ui-schema-rust-material-dnd

- `material_dnd::drag_drop_block_selector`: `drag_drop_block_selector(args: &[Value]) -> Result<Value>` is now `drag_drop_block_selector(props: &DragDropBlockSelectorProps) -> Result<Value>`
- `material_dnd::match_block`: `match_block(blocks: &Value, val: &Value) -> Result<Option<MatchBlockResult>>` is now `match_block(blocks: &MatchBlockBlocks, val: &Value) -> Result<Option<MatchBlockResult>>`
- `material_dnd::use_blocks`: `use_blocks() -> Result<Value>` is now `use_blocks() -> Result<DragDropBlockContextType>`

## 0.2.0

A breaking version: the public functions now take and return Rust types read from the originals' TypeScript
declarations (structs for interfaces, enums for unions, generics), where 0.1.x took and returned `Value` everywhere.

- Typing is about as fast as the JavaScript original (about 12 ms for a change to one field on a 200-field form to settle, 0.1.10 about 110 ms);
  validation is about 60% faster and drawing a form about 25% faster.
- Events: one dispatcher with capture and bubble, wheel, clipboard, submit, focus and Tab order, and scroll areas.
- Dates in any of 385 languages; popups share one set of rules (placement, Escape, outside press, focus return).
- Material UI behaviour read from data: slider thumbs, selected options, button and listbox names.

### Updating a call

- A typed answer still reads like 0.1.x's value: every answer struct has `get(key)`, so
  `validator(&handlers)?.get("validate")` keeps working, and its fields (`.validate`) are there too.
- Where an argument became a typed one, build it with the type's own `from_js`, or pass the Rust value:
  `move_item(&list, 0.0, 1.0)` takes a slice (`&[Value]`), `get_fields(&schema_map, None)` a `support::Map<Value>`
  (`support::Map::from_js(&value.0)?`), and the generic `create_ordered(x)` takes anything that converts (`Value`
  included, by value).
- An answer that may be missing is an `Option` now (`find_branch`, `match_widget`): match on it instead of checking
  for `undefined`.

### Changed signatures

### ui-schema-rust

- `ui_schema::create_map`: `create_map(data: Option<&Value>) -> Result<Value>` is now `create_map(data: Option<Value>) -> Result<Value>`
- `ui_schema::create_map_strict`: `create_map_strict(data: &Value) -> Result<Value>` is now `create_map_strict<P: FromJs + IntoJs + Clone + 'static>(data: P) -> Result<support::Map<Value>>`
- `ui_schema::create_ordered`: `create_ordered(data: &Value) -> Result<Value>` is now `create_ordered<P: FromJs + IntoJs + Clone + 'static>(data: P) -> Result<Value>`
- `ui_schema::create_ordered_map`: `create_ordered_map(data: Option<&Value>) -> Result<Value>` is now `create_ordered_map(data: Option<Value>) -> Result<Value>`
- `ui_schema::create_ordered_map_strict`: `create_ordered_map_strict(data: &Value) -> Result<Value>` is now `create_ordered_map_strict<P: FromJs + IntoJs + Clone + 'static>(data: P) -> Result<support::Map<Value>>`
- `ui_schema::create_ordered_strict`: `create_ordered_strict(data: &Value) -> Result<Value>` is now `create_ordered_strict<P: FromJs + IntoJs + Clone + 'static>(data: P) -> Result<Value>`
- `ui_schema::find_branch`: `find_branch(schema_location_pointer: &str, branch: &Value) -> Result<Value>` is now `find_branch(schema_location_pointer: &str, branch: &BranchType) -> Result<Option<BranchType>>`
- `ui_schema::from_js_ordered`: `from_js_ordered(js: &Value) -> Result<Value>` is now `from_js_ordered<P: FromJs + IntoJs + Clone + 'static>(js: P) -> Result<Value>`
- `ui_schema::from_js_ordered_strict`: `from_js_ordered_strict(js: &Value) -> Result<Value>` is now `from_js_ordered_strict<P: FromJs + IntoJs + Clone + 'static>(js: P) -> Result<Value>`
- `ui_schema::get_fields`: `get_fields(schema: &Value, options: Option<&Value>) -> Result<Value>` is now `get_fields(schema: &support::Map<Value>, options: Option<GetFieldsOptions>) -> Result<Value>`
- `ui_schema::get_schema_translation_relative`: `get_schema_translation_relative(schema: Option<&Value>, context: Option<&Value>, locale: Option<&str>) -> Result<Value>` is now `get_schema_translation_relative(schema: Option<&Value>, context: Option<support::Map<Value>>, locale: Option<&str>) -> Result<Value>`
- `ui_schema::get_translatable_enum`: `get_translatable_enum(value: &Value) -> Result<Key>` is now `get_translatable_enum(value: Option<TextOrNumberOrBool>) -> Result<Key>`
- `ui_schema::keys_to_name`: `keys_to_name(keys: &Value, root_name: Option<&str>) -> Result<String>` is now `keys_to_name(keys: &[Value], root_name: Option<&str>) -> Result<String>`
- `ui_schema::make_translator`: `make_translator(dictionary: &Value, locale: Option<&str>) -> Result<Value>` is now `make_translator(dictionary: &support::Map<Value>, locale: Option<&str>) -> Result<Value>`
- `ui_schema::match_widget`: `match_widget(options: &Value) -> Result<Value>` is now `match_widget(options: &Value) -> Result<Option<WidgetMatch>>`
- `ui_schema::merge_schema`: `merge_schema(a_schema: &Value, b_schema: Option<&Value>) -> Result<Value>` is now `merge_schema<TSchema: FromJs + IntoJs + Clone + 'static>(a_schema: TSchema, b_schema: Option<&Value>) -> Result<TSchema>`
- `ui_schema::move_item`: `move_item(value: &Value, old_i: f64, new_i: f64) -> Result<Value>` is now `move_item(value: &[Value], old_i: f64, new_i: f64) -> Result<Vec<Value>>`
- `ui_schema::resolve_schema`: `resolve_schema(schema: &Value, options: Option<&Value>) -> Result<Value>` is now `resolve_schema(schema: &support::Map<Value>, options: Option<ResolveSchemaOptions>) -> Result<support::Map<Value>>`
- `ui_schema::resource_from_schema`: `resource_from_schema(schema: &Value, context: Option<&Value>) -> Result<Value>` is now `resource_from_schema(schema: &Value, context: Option<ResourceFromSchemaContext>) -> Result<SchemaResource>`
- `ui_schema::schema_plugin_stack`: `schema_plugin_stack(props: &Value, schema_plugins: &Value) -> Result<Value>` is now `schema_plugin_stack<TProps: FromJs + IntoJs + Clone + 'static>(props: TProps, schema_plugins: &[SchemaPlugin]) -> Result<Value>`
- `ui_schema::schema_rules_to_native`: `schema_rules_to_native(schema: &Value) -> Result<Value>` is now `schema_rules_to_native(schema: &support::Map<Value>) -> Result<InputProps>`
- `ui_schema::schema_type_is`: `schema_type_is(is_type: &Value, expected_type: &str) -> Result<bool>` is now `schema_type_is(is_type: Option<TextOrListOfText>, expected_type: &str) -> Result<bool>`
- `ui_schema::schema_type_is_any`: `schema_type_is_any(is_type: &Value, expected_types: &[&str]) -> Result<bool>` is now `schema_type_is_any(is_type: Option<TextOrListOfText>, expected_types: &[&str]) -> Result<bool>`
- `ui_schema::schema_type_is_distinct`: `schema_type_is_distinct(is_type: &Value, expected_type: &str, ignore_types: Option<&Value>) -> Result<bool>` is now `schema_type_is_distinct(is_type: Option<TextOrListOfText>, expected_type: &str, ignore_types: Option<support::Set<String>>) -> Result<bool>`
- `ui_schema::schema_type_is_numeric`: `schema_type_is_numeric(type_: &Value) -> Result<bool>` is now `schema_type_is_numeric(type_: Option<TextOrListOfText>) -> Result<bool>`
- `ui_schema::sort_scalar_list`: `sort_scalar_list(list: &Value) -> Result<Value>` is now `sort_scalar_list<L: FromJs + IntoJs + Clone + 'static>(list: L) -> Result<L>`
- `ui_schema::walk_branch`: `walk_branch(branch: &Value, context: &Value, options: &Value) -> Result<Value>` is now `walk_branch(branch: &Value, context: &WalkBranchContext, options: &Value) -> Result<BranchType>`

### ui-schema-rust-json-schema

- `json_schema::array_contains_validator`: `array_contains_validator() -> Result<Value>` is now `array_contains_validator() -> Result<ValidatorHandler>`
- `json_schema::array_items_validator`: `array_items_validator() -> Result<Value>` is now `array_items_validator() -> Result<ValidatorHandler>`
- `json_schema::array_unique_validator`: `array_unique_validator() -> Result<Value>` is now `array_unique_validator() -> Result<ValidatorHandler>`
- `json_schema::check_value_exists`: `check_value_exists(type_: &Value, value: &Value) -> Result<bool>` is now `check_value_exists(type_: &TextOrListOfText, value: &Value) -> Result<bool>`
- `json_schema::create_register`: `create_register(validators: &Value) -> Result<Value>` is now `create_register(validators: &[ValidatorHandler]) -> Result<Value>`
- `json_schema::get_value_type`: `get_value_type(value: &Value) -> Result<Value>` is now `get_value_type(value: &Value) -> Result<Option<String>>`
- `json_schema::inherit_keywords`: `inherit_keywords(keywords: &Value, should: Option<&Value>) -> Result<Value>` is now `inherit_keywords(keywords: &[TextOrListOfText], should: Option<&Value>) -> Result<Value>`
- `json_schema::make_params`: `make_params() -> Result<Value>` is now `make_params() -> Result<ValidateParams>`
- `json_schema::object_validator`: `object_validator() -> Result<Value>` is now `object_validator() -> Result<ValidatorHandler>`
- `json_schema::one_of_validator`: `one_of_validator() -> Result<Value>` is now `one_of_validator() -> Result<ValidatorHandler>`
- `json_schema::required_plugin`: `required_plugin() -> Result<Value>` is now `required_plugin() -> Result<SchemaPlugin>`
- `json_schema::required_validator`: `required_validator() -> Result<Value>` is now `required_validator() -> Result<SchemaPlugin>`
- `json_schema::required_validator_legacy`: `required_validator_legacy() -> Result<Value>` is now `required_validator_legacy() -> Result<ValidatorHandler>`
- `json_schema::sort_plugin`: `sort_plugin() -> Result<Value>` is now `sort_plugin() -> Result<SchemaPlugin>`
- `json_schema::standard_validators`: `standard_validators() -> Result<Value>` is now `standard_validators() -> Result<Vec<ValidatorHandler>>`
- `json_schema::validate_const`: `validate_const(const_: Option<&Value>, value: Option<&Value>) -> Result<bool>` is now `validate_const(const_: Option<Value>, value: Option<Value>) -> Result<bool>`
- `json_schema::validate_contains`: `validate_contains(schema: &Value, value: &Value, params: &Value) -> Result<()>` is now `validate_contains(schema: &support::Map<Value>, value: &[Value], params: &Value) -> Result<()>`
- `json_schema::validate_enum`: `validate_enum(enum_: Option<&Value>, value: Option<&Value>) -> Result<bool>` is now `validate_enum<T: FromJs + IntoJs + Clone + 'static>(enum_: Option<&[T]>, value: Option<Value>) -> Result<bool>`
- `json_schema::validate_items`: `validate_items(schema: &Value, value: &Value, params: &Value) -> Result<()>` is now `validate_items(schema: &support::Map<Value>, value: &[Value], params: &Value) -> Result<()>`
- `json_schema::validate_items_against_schema`: `validate_items_against_schema(items_to_validate: &Value, schema_to_validate: &Value, params: &Value) -> Result<Value>` is now `validate_items_against_schema(items_to_validate: &[Value], schema_to_validate: &support::Map<Value>, params: &Value) -> Result<ValidateItemsAgainstSchemaResult>`
- `json_schema::validate_min_max_array`: `validate_min_max_array(schema: &Value, value: &Value, output: &Value) -> Result<()>` is now `validate_min_max_array(schema: &support::Map<Value>, value: &Value, output: &Value) -> Result<()>`
- `json_schema::validate_min_max_number`: `validate_min_max_number(schema: &Value, value: &Value, output: &Value) -> Result<()>` is now `validate_min_max_number(schema: &support::Map<Value>, value: &Value, output: &Value) -> Result<()>`
- `json_schema::validate_min_max_object`: `validate_min_max_object(schema: &Value, value: &Value, output: &Value) -> Result<()>` is now `validate_min_max_object(schema: &support::Map<Value>, value: &Value, output: &Value) -> Result<()>`
- `json_schema::validate_min_max_string`: `validate_min_max_string(schema: &Value, value: &Value, output: &Value) -> Result<()>` is now `validate_min_max_string(schema: &support::Map<Value>, value: &Value, output: &Value) -> Result<()>`
- `json_schema::validate_object`: `validate_object(schema: &Value, value: &Value, params: &Value) -> Result<()>` is now `validate_object(schema: &support::Map<Value>, value: &Value, params: &Value) -> Result<()>`
- `json_schema::validate_one_of`: `validate_one_of(one_of_schemas: &Value, value: &Value, params: &Value) -> Result<Value>` is now `validate_one_of(one_of_schemas: &[support::Map<Value>], value: &Value, params: &Value) -> Result<Value>`
- `json_schema::validate_pattern`: `validate_pattern(value: Option<&Value>, pattern: Option<&str>) -> Result<bool>` is now `validate_pattern(value: Option<Value>, pattern: Option<&str>) -> Result<bool>`
- `json_schema::validate_type`: `validate_type(value: &Value, type_: &Value) -> Result<bool>` is now `validate_type(value: &Value, type_: Option<TextOrListOfText>) -> Result<bool>`
- `json_schema::validate_types`: `validate_types(value: &Value, type_: &Value) -> Result<bool>` is now `validate_types(value: &Value, type_: &TextOrListOfText) -> Result<bool>`
- `json_schema::validate_unique_items`: `validate_unique_items(schema: &Value, value: &Value, params: Option<&Value>) -> Result<bool>` is now `validate_unique_items(schema: &support::Map<Value>, value: &[Value], params: Option<&Value>) -> Result<bool>`
- `json_schema::validator`: `validator(validators: &Value) -> Result<Value>` is now `validator(validators: &[ValidatorHandler]) -> Result<ValidatorResult>`
- `json_schema::validator_plugin`: `validator_plugin() -> Result<Value>` is now `validator_plugin() -> Result<SchemaPlugin>`

### ui-schema-rust-runtime

- `rt::key_of`: `key_of(k: &V) -> Result<String, V>` is now `key_of(k: &V) -> Result<std::borrow::Cow<'_, str>, V>`

