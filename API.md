# Every export and its Rust form

## `@ui-schema/json-pointer`

| Export | Rust | Plain Rust types |
| --- | --- | --- |
| `escapePointer` | `json_pointer::escape_pointer` | yes |
| `pointerToKeySeq` | `json_pointer::pointer_to_key_seq` | yes |
| `resolvePointer` | `json_pointer::resolve_pointer` | yes |
| `toPointer` | `json_pointer::to_pointer` | yes |
| `unescapePointer` | `json_pointer::unescape_pointer` | yes |
| `walkPointer` | `json_pointer::walk_pointer` | yes |

## `@ui-schema/ui-schema`

| Export | Rust | Plain Rust types |
| --- | --- | --- |
| `beautifyKey` | `ui_schema::beautify_key` | Value (a union of value | num) |
| `combineSchema` | `ui_schema::combine_schema` | Value (a map with keys that are not text) |
| `createMap` | `ui_schema::create_map` | Value (a map with keys that are not text) |
| `createMapStrict` | `ui_schema::create_map_strict` | Value (a union of struct | list | map | value) |
| `createOrdered` | `ui_schema::create_ordered` | yes |
| `createOrderedMap` | `ui_schema::create_ordered_map` | Value (a map with keys that are not text) |
| `createOrderedMapStrict` | `ui_schema::create_ordered_map_strict` | Value (a union of struct | list | map | value) |
| `createOrderedStrict` | `ui_schema::create_ordered_strict` | yes |
| `ErrorNoWidgetMatches` | `ui_schema::new_error_no_widget_matches` | Value (a class: instances are Values (no Rust struct yet)) |
| `findBranch` | `ui_schema::find_branch` | yes |
| `fromJSOrdered` | `ui_schema::from_js_ordered` | yes |
| `fromJSOrderedStrict` | `ui_schema::from_js_ordered_strict` | yes |
| `getBaseUrl` | `ui_schema::get_base_url` | yes |
| `getFields` | `ui_schema::get_fields` | Value (the reader left no type for this position) |
| `getSchemaId` | `ui_schema::get_schema_id` | yes |
| `getSchemaTranslationRelative` | `ui_schema::get_schema_translation_relative` | Value (a map with keys that are not text) |
| `getTranslatableEnum` | `ui_schema::get_translatable_enum` | yes |
| `isEqual` | `ui_schema::is_equal` | yes |
| `isEqualObject` | `ui_schema::is_equal_object` | Value (Object not read as a type yet) |
| `isEqualObjectContents` | `ui_schema::is_equal_object_contents` | yes |
| `isImmutableDeep` | `ui_schema::is_immutable_deep` | yes |
| `isSomeSchema` | `ui_schema::is_some_schema` | yes |
| `keysToName` | `ui_schema::keys_to_name` | yes |
| `makeCanonical` | `ui_schema::make_canonical` | yes |
| `makeTranslator` | `ui_schema::make_translator` | Value (a union of map | value) |
| `matchWidget` | `ui_schema::match_widget` | yes |
| `mergeSchema` | `ui_schema::merge_schema` | Value (a map with keys that are not text) |
| `moveItem` | `ui_schema::move_item` | yes |
| `resolveCanonicalId` | `ui_schema::resolve_canonical_id` | yes |
| `resolveSchema` | `ui_schema::resolve_schema` | yes |
| `resourceFromSchema` | `ui_schema::resource_from_schema` | yes |
| `SchemaPluginStack` | `ui_schema::schema_plugin_stack` | Value (the reader left no type for this position) |
| `schemaRulesToNative` | `ui_schema::schema_rules_to_native` | yes |
| `schemaTypeIs` | `ui_schema::schema_type_is` | yes |
| `schemaTypeIsAny` | `ui_schema::schema_type_is_any` | yes |
| `schemaTypeIsDistinct` | `ui_schema::schema_type_is_distinct` | yes |
| `schemaTypeIsNumeric` | `ui_schema::schema_type_is_numeric` | yes |
| `schemaTypeToDistinct` | `ui_schema::schema_type_to_distinct` | yes |
| `sortScalarList` | `ui_schema::sort_scalar_list` | yes |
| `translatorRelative` | `ui_schema::translator_relative` | Value (declaration is not a plain function type) |
| `ValidatorOutput` | `ui_schema::new_validator_output` | Value (a class: instances are Values (no Rust struct yet)) |
| `walkBranch` | `ui_schema::walk_branch` | Value (the reader left no type for this position) |

## `@ui-schema/json-schema`

| Export | Rust | Plain Rust types |
| --- | --- | --- |
| `arrayContainsValidator` | `json_schema::array_contains_validator()` | yes |
| `arrayItemsValidator` | `json_schema::array_items_validator()` | yes |
| `arrayUniqueValidator` | `json_schema::array_unique_validator()` | yes |
| `checkValueExists` | `json_schema::check_value_exists` | yes |
| `createRegister` | `json_schema::create_register` | Value (the reader left no type for this position) |
| `emailValidator` | `json_schema::email_validator()` | Value (a module-level value of any (no Rust type yet)) |
| `ERROR_ADDITIONAL_ITEMS` | `json_schema::ERROR_ADDITIONAL_ITEMS` | yes |
| `ERROR_ADDITIONAL_PROPERTIES` | `json_schema::ERROR_ADDITIONAL_PROPERTIES` | yes |
| `ERROR_CONST_MISMATCH` | `json_schema::ERROR_CONST_MISMATCH` | yes |
| `ERROR_DUPLICATE_ITEMS` | `json_schema::ERROR_DUPLICATE_ITEMS` | yes |
| `ERROR_EMAIL_INVALID` | `json_schema::ERROR_EMAIL_INVALID` | yes |
| `ERROR_ENUM_MISMATCH` | `json_schema::ERROR_ENUM_MISMATCH` | yes |
| `ERROR_MAX_CONTAINS` | `json_schema::ERROR_MAX_CONTAINS` | yes |
| `ERROR_MAX_LENGTH` | `json_schema::ERROR_MAX_LENGTH` | yes |
| `ERROR_MIN_CONTAINS` | `json_schema::ERROR_MIN_CONTAINS` | yes |
| `ERROR_MIN_LENGTH` | `json_schema::ERROR_MIN_LENGTH` | yes |
| `ERROR_MULTIPLE_OF` | `json_schema::ERROR_MULTIPLE_OF` | yes |
| `ERROR_NOT_FOUND_CONTAINS` | `json_schema::ERROR_NOT_FOUND_CONTAINS` | yes |
| `ERROR_NOT_SET` | `json_schema::ERROR_NOT_SET` | yes |
| `ERROR_ONE_OF_INVALID` | `json_schema::ERROR_ONE_OF_INVALID` | yes |
| `ERROR_PATTERN` | `json_schema::ERROR_PATTERN` | yes |
| `ERROR_WRONG_TYPE` | `json_schema::ERROR_WRONG_TYPE` | yes |
| `findLeastCommonMultiple` | `json_schema::find_least_common_multiple` | yes |
| `getValueType` | `json_schema::get_value_type` | yes |
| `InheritKeywords` | `json_schema::inherit_keywords` | Value (Partial not read as a type yet) |
| `makeParams` | `json_schema::make_params` | yes |
| `mergeSchemas` | `json_schema::merge_schemas` | yes |
| `newMockState` | `json_schema::new_mock_state` | Value (the reader left no type for this position) |
| `newMockStateNested` | `json_schema::new_mock_state_nested` | Value (the reader left no type for this position) |
| `objectValidator` | `json_schema::object_validator()` | yes |
| `oneOfValidator` | `json_schema::one_of_validator()` | yes |
| `requiredPlugin` | `json_schema::required_plugin()` | yes |
| `requiredValidator` | `json_schema::required_validator()` | yes |
| `requiredValidatorLegacy` | `json_schema::required_validator_legacy()` | yes |
| `SortPlugin` | `json_schema::sort_plugin()` | yes |
| `standardValidators` | `json_schema::standard_validators()` | yes |
| `validateConst` | `json_schema::validate_const` | yes |
| `validateContains` | `json_schema::validate_contains` | Value (a union of struct | list | map | value) |
| `validateEmail` | `json_schema::validate_email` | yes |
| `validateEnum` | `json_schema::validate_enum` | yes |
| `validateItems` | `json_schema::validate_items` | Value (a union of struct | list | map | value) |
| `validateItemsAgainstSchema` | `json_schema::validate_items_against_schema` | Value (a union of struct | list | map | value) |
| `validateMinMaxArray` | `json_schema::validate_min_max_array` | Value (a union of struct | list | map | value) |
| `validateMinMaxNumber` | `json_schema::validate_min_max_number` | Value (a union of struct | list | map | value) |
| `validateMinMaxObject` | `json_schema::validate_min_max_object` | Value (a union of struct | list | map | value) |
| `validateMinMaxString` | `json_schema::validate_min_max_string` | Value (a union of struct | list | map | value) |
| `validateMultipleOf` | `json_schema::validate_multiple_of` | yes |
| `validateObject` | `json_schema::validate_object` | Value (a union of struct | list | map | value) |
| `validateOneOf` | `json_schema::validate_one_of` | Value (a union of struct | list | map | value) |
| `validatePattern` | `json_schema::validate_pattern` | yes |
| `validateType` | `json_schema::validate_type` | yes |
| `validateTypes` | `json_schema::validate_types` | yes |
| `validateUniqueItems` | `json_schema::validate_unique_items` | Value (a union of struct | list | map | value) |
| `Validator` | `json_schema::validator` | yes |
| `validatorPlugin` | `json_schema::validator_plugin()` | yes |
