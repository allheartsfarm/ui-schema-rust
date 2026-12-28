# Changelog

## 0.2.0

A breaking version: the public functions now take and return Rust types read from the originals' TypeScript
declarations (structs for interfaces, enums for unions, generics), where 0.1.x took and returned `Value` everywhere.

- Typing is about as fast as the JavaScript original (about 12 ms a key on a 200-field form, 0.1.10 about 110 ms);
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

