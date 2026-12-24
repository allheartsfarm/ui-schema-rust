# Every export and its Rust form

## `@ui-schema/json-pointer`

| Export | Rust | Plain Rust types |
| --- | --- | --- |
| `escapePointer` | `json_pointer::escape_pointer` | yes |
| `pointerToKeySeq` | `json_pointer::pointer_to_key_seq` | yes |
| `resolvePointer` | `json_pointer::resolve_pointer` | yes |
| `toPointer` | `json_pointer::to_pointer` | yes |
| `unescapePointer` | `json_pointer::unescape_pointer` | yes |
| `walkPointer` | `json_pointer::walk_pointer` | Value |

## `@ui-schema/ui-schema`

| Export | Rust | Plain Rust types |
| --- | --- | --- |
| `beautifyKey` | `ui_schema::beautify_key` | Value |
| `combineSchema` | `ui_schema::combine_schema` | Value |
| `createMap` | `ui_schema::create_map` | Value |
| `createMapStrict` | `ui_schema::create_map_strict` | yes |
| `createOrdered` | `ui_schema::create_ordered` | yes |
| `createOrderedMap` | `ui_schema::create_ordered_map` | Value |
| `createOrderedMapStrict` | `ui_schema::create_ordered_map_strict` | yes |
| `createOrderedStrict` | `ui_schema::create_ordered_strict` | yes |
| `ErrorNoWidgetMatches` | `ui_schema::new_error_no_widget_matches` | Value |
| `findBranch` | `ui_schema::find_branch` | yes |
| `fromJSOrdered` | `ui_schema::from_js_ordered` | yes |
| `fromJSOrderedStrict` | `ui_schema::from_js_ordered_strict` | yes |
| `getBaseUrl` | `ui_schema::get_base_url` | yes |
| `getFields` | `ui_schema::get_fields` | Value |
| `getSchemaId` | `ui_schema::get_schema_id` | yes |
| `getSchemaTranslationRelative` | `ui_schema::get_schema_translation_relative` | Value |
| `getTranslatableEnum` | `ui_schema::get_translatable_enum` | yes |
| `isEqual` | `ui_schema::is_equal` | Value |
| `isEqualObject` | `ui_schema::is_equal_object` | Value |
| `isEqualObjectContents` | `ui_schema::is_equal_object_contents` | Value |
| `isImmutableDeep` | `ui_schema::is_immutable_deep` | Value |
| `isSomeSchema` | `ui_schema::is_some_schema` | yes |
| `keysToName` | `ui_schema::keys_to_name` | Value |
| `makeCanonical` | `ui_schema::make_canonical` | yes |
| `makeTranslator` | `ui_schema::make_translator` | Value (generic in the original) |
| `matchWidget` | `ui_schema::match_widget` | yes |
| `mergeSchema` | `ui_schema::merge_schema` | Value (generic in the original) |
| `moveItem` | `ui_schema::move_item` | Value |
| `resolveCanonicalId` | `ui_schema::resolve_canonical_id` | yes |
| `resolveSchema` | `ui_schema::resolve_schema` | Value |
| `resourceFromSchema` | `ui_schema::resource_from_schema` | Value |
| `SchemaPluginStack` | `ui_schema::schema_plugin_stack` | Value (generic in the original) |
| `schemaRulesToNative` | `ui_schema::schema_rules_to_native` | yes |
| `schemaTypeIs` | `ui_schema::schema_type_is` | Value |
| `schemaTypeIsAny` | `ui_schema::schema_type_is_any` | Value |
| `schemaTypeIsDistinct` | `ui_schema::schema_type_is_distinct` | Value |
| `schemaTypeIsNumeric` | `ui_schema::schema_type_is_numeric` | yes |
| `schemaTypeToDistinct` | `ui_schema::schema_type_to_distinct` | Value |
| `sortScalarList` | `ui_schema::sort_scalar_list` | yes |
| `translatorRelative` | `ui_schema::translator_relative` | Value (declaration is not a plain function type) |
| `ValidatorOutput` | `ui_schema::new_validator_output` | Value |
| `walkBranch` | `ui_schema::walk_branch` | Value |

## `@ui-schema/json-schema`

| Export | Rust | Plain Rust types |
| --- | --- | --- |
| `arrayContainsValidator` | `json_schema::array_contains_validator()` | Value |
| `arrayItemsValidator` | `json_schema::array_items_validator()` | Value |
| `arrayUniqueValidator` | `json_schema::array_unique_validator()` | Value |
| `checkValueExists` | `json_schema::check_value_exists` | Value |
| `createRegister` | `json_schema::create_register` | yes |
| `emailValidator` | `json_schema::email_validator()` | Value |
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
| `InheritKeywords` | `json_schema::inherit_keywords` | Value (generic in the original) |
| `makeParams` | `json_schema::make_params` | Value |
| `mergeSchemas` | `json_schema::merge_schemas` | Value |
| `newMockState` | `json_schema::new_mock_state` | Value |
| `newMockStateNested` | `json_schema::new_mock_state_nested` | Value |
| `objectValidator` | `json_schema::object_validator()` | Value |
| `oneOfValidator` | `json_schema::one_of_validator()` | Value |
| `requiredPlugin` | `json_schema::required_plugin()` | Value |
| `requiredValidator` | `json_schema::required_validator()` | Value |
| `requiredValidatorLegacy` | `json_schema::required_validator_legacy()` | Value |
| `SortPlugin` | `json_schema::sort_plugin()` | Value |
| `standardValidators` | `json_schema::standard_validators()` | Value |
| `validateConst` | `json_schema::validate_const` | Value |
| `validateContains` | `json_schema::validate_contains` | Value |
| `validateEmail` | `json_schema::validate_email` | yes |
| `validateEnum` | `json_schema::validate_enum` | Value (generic in the original) |
| `validateItems` | `json_schema::validate_items` | Value |
| `validateItemsAgainstSchema` | `json_schema::validate_items_against_schema` | Value |
| `validateMinMaxArray` | `json_schema::validate_min_max_array` | Value |
| `validateMinMaxNumber` | `json_schema::validate_min_max_number` | Value |
| `validateMinMaxObject` | `json_schema::validate_min_max_object` | Value |
| `validateMinMaxString` | `json_schema::validate_min_max_string` | Value |
| `validateMultipleOf` | `json_schema::validate_multiple_of` | yes |
| `validateObject` | `json_schema::validate_object` | Value |
| `validateOneOf` | `json_schema::validate_one_of` | Value |
| `validatePattern` | `json_schema::validate_pattern` | Value |
| `validateType` | `json_schema::validate_type` | Value |
| `validateTypes` | `json_schema::validate_types` | Value |
| `validateUniqueItems` | `json_schema::validate_unique_items` | Value |
| `Validator` | `json_schema::validator` | yes |
| `validatorPlugin` | `json_schema::validator_plugin()` | Value |
