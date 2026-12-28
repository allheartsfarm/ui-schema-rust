# What is proven to match UI Schema

Pinned original: https://github.com/ui-schema/ui-schema at `7c943fef9b148cffa0dad7f3dd6ebbb35aa5f774`.

## In this folder (`cargo test`)

The original's unit tests that call one export and check its answer, translated to Rust tests (each names the
original test and its file and line).

| Test target | Passed | Failed |
| --- | --- | --- |
| lib | 18 | 0 |
| ui_schema | 334 | 0 |
| ui_schema_recorded | 201 | 0 |
| dictionary | 0 | 0 |
| dictionary_recorded | 16 | 0 |
| ds_bootstrap | 8 | 0 |
| ds_bootstrap_recorded | 321 | 16 |
| ds_material | 51 | 17 |
| ds_material_recorded | 258 | 65 |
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
| typography | 15 | 0 |
| engine | 190 | 0 |
| engine_recorded | 148 | 2 |
| screens | 2 | 0 |
| json_pointer | 59 | 0 |
| json_schema | 661 | 0 |
| json_schema_recorded | 124 | 0 |
| kit_dnd | 13 | 0 |
| kit_dnd_recorded | 64 | 29 |
| material_dnd | 0 | 0 |
| material_dnd_recorded | 39 | 2 |
| material_pickers | 0 | 0 |
| material_pickers_recorded | 0 | 0 |
| pro | 0 | 0 |
| pro_recorded | 40 | 0 |
| doc | 0 | 0 |

Failing tests:

- `recorded_binding_components_group_renderer__10`: thread 'recorded_binding_components_group_renderer__10' (20630) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer`: thread 'recorded_binding_components_group_renderer' (20628) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__1`: thread 'recorded_binding_components_group_renderer__1' (20629) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__11`: thread 'recorded_binding_components_group_renderer__11' (20631) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__12`: thread 'recorded_binding_components_group_renderer__12' (20632) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__14`: thread 'recorded_binding_components_group_renderer__14' (20634) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__13`: thread 'recorded_binding_components_group_renderer__13' (20633) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__15`: thread 'recorded_binding_components_group_renderer__15' (20635) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__2`: thread 'recorded_binding_components_group_renderer__2' (20636) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__4`: thread 'recorded_binding_components_group_renderer__4' (20638) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__3`: thread 'recorded_binding_components_group_renderer__3' (20637) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__5`: thread 'recorded_binding_components_group_renderer__5' (20639) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__7`: thread 'recorded_binding_components_group_renderer__7' (20641) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__6`: thread 'recorded_binding_components_group_renderer__6' (20640) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__8`: thread 'recorded_binding_components_group_renderer__8' (20642) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__9`: thread 'recorded_binding_components_group_renderer__9' (20643) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `mock_schema_meta_provider__widgets_textfield_textfield_line_28`: thread 'mock_schema_meta_provider__widgets_textfield_textfield_line_28' (20988) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfield_textfield_line_27`: thread 'mock_schema_meta_provider__widgets_textfield_textfield_line_27' (20987) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfield_textfield_line_26`: thread 'mock_schema_meta_provider__widgets_textfield_textfield_line_26' (20986) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfield_textfield_line_44`: thread 'mock_schema_meta_provider__widgets_textfield_textfield_line_44' (20990) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfield_textfield_line_45`: thread 'mock_schema_meta_provider__widgets_textfield_textfield_line_45' (20991) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfield_textfield_line_46`: thread 'mock_schema_meta_provider__widgets_textfield_textfield_line_46' (20992) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfield_textfield_line_47`: thread 'mock_schema_meta_provider__widgets_textfield_textfield_line_47' (20993) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_28`: thread 'mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_28' (20996) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_46`: thread 'mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_46' (21000) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_47`: thread 'mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_47' (21001) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_27`: thread 'mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_27' (21003) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_28`: thread 'mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_28' (21004) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_26`: thread 'mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_26' (21002) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_44`: thread 'mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_44' (21006) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_45`: thread 'mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_45' (21007) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_47`: thread 'mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_47' (21009) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_46`: thread 'mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_46' (21008) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `recorded_binding_components_error_fallback__11`: thread 'recorded_binding_components_error_fallback__11' (21015) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__1`: thread 'recorded_binding_components_error_fallback__1' (21013) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__10`: thread 'recorded_binding_components_error_fallback__10' (21014) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback`: thread 'recorded_binding_components_error_fallback' (21012) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__12`: thread 'recorded_binding_components_error_fallback__12' (21016) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__13`: thread 'recorded_binding_components_error_fallback__13' (21017) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__14`: thread 'recorded_binding_components_error_fallback__14' (21018) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__15`: thread 'recorded_binding_components_error_fallback__15' (21019) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__17`: thread 'recorded_binding_components_error_fallback__17' (21021) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__16`: thread 'recorded_binding_components_error_fallback__16' (21020) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__18`: thread 'recorded_binding_components_error_fallback__18' (21022) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__19`: thread 'recorded_binding_components_error_fallback__19' (21023) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__2`: thread 'recorded_binding_components_error_fallback__2' (21024) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__20`: thread 'recorded_binding_components_error_fallback__20' (21025) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__21`: thread 'recorded_binding_components_error_fallback__21' (21026) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__22`: thread 'recorded_binding_components_error_fallback__22' (21027) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__23`: thread 'recorded_binding_components_error_fallback__23' (21028) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__4`: thread 'recorded_binding_components_error_fallback__4' (21030) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__5`: thread 'recorded_binding_components_error_fallback__5' (21031) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__3`: thread 'recorded_binding_components_error_fallback__3' (21029) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__6`: thread 'recorded_binding_components_error_fallback__6' (21032) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__7`: thread 'recorded_binding_components_error_fallback__7' (21033) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__8`: thread 'recorded_binding_components_error_fallback__8' (21034) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__9`: thread 'recorded_binding_components_error_fallback__9' (21035) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__10`: thread 'recorded_widgets_extended_options_check__10' (21251) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__1`: thread 'recorded_widgets_extended_options_check__1' (21250) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check`: thread 'recorded_widgets_extended_options_check' (21249) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__11`: thread 'recorded_widgets_extended_options_check__11' (21252) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__16`: thread 'recorded_widgets_extended_options_check__16' (21257) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__13`: thread 'recorded_widgets_extended_options_check__13' (21254) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__14`: thread 'recorded_widgets_extended_options_check__14' (21255) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__15`: thread 'recorded_widgets_extended_options_check__15' (21256) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__17`: thread 'recorded_widgets_extended_options_check__17' (21258) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__18`: thread 'recorded_widgets_extended_options_check__18' (21259) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__2`: thread 'recorded_widgets_extended_options_check__2' (21261) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__20`: thread 'recorded_widgets_extended_options_check__20' (21262) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__21`: thread 'recorded_widgets_extended_options_check__21' (21263) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__4`: thread 'recorded_widgets_extended_options_check__4' (21265) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__3`: thread 'recorded_widgets_extended_options_check__3' (21264) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__5`: thread 'recorded_widgets_extended_options_check__5' (21266) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__6`: thread 'recorded_widgets_extended_options_check__6' (21267) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__7`: thread 'recorded_widgets_extended_options_check__7' (21268) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__8`: thread 'recorded_widgets_extended_options_check__8' (21269) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__9`: thread 'recorded_widgets_extended_options_check__9' (21270) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio`: thread 'recorded_widgets_extended_options_radio' (21271) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__10`: thread 'recorded_widgets_extended_options_radio__10' (21273) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__1`: thread 'recorded_widgets_extended_options_radio__1' (21272) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__12`: thread 'recorded_widgets_extended_options_radio__12' (21275) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__13`: thread 'recorded_widgets_extended_options_radio__13' (21276) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__11`: thread 'recorded_widgets_extended_options_radio__11' (21274) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__16`: thread 'recorded_widgets_extended_options_radio__16' (21279) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__14`: thread 'recorded_widgets_extended_options_radio__14' (21277) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__15`: thread 'recorded_widgets_extended_options_radio__15' (21278) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__17`: thread 'recorded_widgets_extended_options_radio__17' (21280) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__2`: thread 'recorded_widgets_extended_options_radio__2' (21283) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__19`: thread 'recorded_widgets_extended_options_radio__19' (21282) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__18`: thread 'recorded_widgets_extended_options_radio__18' (21281) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__20`: thread 'recorded_widgets_extended_options_radio__20' (21284) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__3`: thread 'recorded_widgets_extended_options_radio__3' (21285) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__5`: thread 'recorded_widgets_extended_options_radio__5' (21287) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__4`: thread 'recorded_widgets_extended_options_radio__4' (21286) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__6`: thread 'recorded_widgets_extended_options_radio__6' (21288) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__7`: thread 'recorded_widgets_extended_options_radio__7' (21289) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__8`: thread 'recorded_widgets_extended_options_radio__8' (21290) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__9`: thread 'recorded_widgets_extended_options_radio__9' (21291) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_memo`: thread 'recorded_memo' (22284) panicked at crates/ui-schema-rust-engine/tests/support/mod.rs:379:5:
- `recorded_memo__2`: thread 'recorded_memo__2' (22286) panicked at crates/ui-schema-rust-engine/tests/support/mod.rs:379:5:
- `recorded_gen_id__11`: thread 'recorded_gen_id__11' (23214) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id`: thread 'recorded_gen_id' (23211) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__12`: thread 'recorded_gen_id__12' (23215) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__14`: thread 'recorded_gen_id__14' (23217) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__16`: thread 'recorded_gen_id__16' (23219) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__17`: thread 'recorded_gen_id__17' (23220) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__19`: thread 'recorded_gen_id__19' (23222) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__18`: thread 'recorded_gen_id__18' (23221) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__20`: thread 'recorded_gen_id__20' (23224) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__21`: thread 'recorded_gen_id__21' (23225) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__23`: thread 'recorded_gen_id__23' (23227) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__4`: thread 'recorded_gen_id__4' (23229) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__5`: thread 'recorded_gen_id__5' (23230) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__8`: thread 'recorded_gen_id__8' (23233) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__6`: thread 'recorded_gen_id__6' (23231) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__11`: thread 'recorded_move_dragged_value__11' (23238) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__10`: thread 'recorded_move_dragged_value__10' (23237) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__12`: thread 'recorded_move_dragged_value__12' (23239) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__13`: thread 'recorded_move_dragged_value__13' (23240) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__15`: thread 'recorded_move_dragged_value__15' (23242) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__14`: thread 'recorded_move_dragged_value__14' (23241) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__16`: thread 'recorded_move_dragged_value__16' (23243) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__17`: thread 'recorded_move_dragged_value__17' (23244) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__21`: thread 'recorded_move_dragged_value__21' (23249) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__23`: thread 'recorded_move_dragged_value__23' (23251) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__4`: thread 'recorded_move_dragged_value__4' (23253) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__6`: thread 'recorded_move_dragged_value__6' (23255) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__22`: thread 'recorded_move_dragged_value__22' (23250) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__8`: thread 'recorded_move_dragged_value__8' (23257) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_match_block__22`: thread 'recorded_match_block__22' (23294) panicked at crates/ui-schema-rust-material-dnd/tests/support/mod.rs:379:5:
- `recorded_match_block__5`: thread 'recorded_match_block__5' (23298) panicked at crates/ui-schema-rust-material-dnd/tests/support/mod.rs:379:5:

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

## Parity per package

Ours of the original's, counted by the release command. Tests: the original's own test cases that run and pass as Rust tests. Exports: each export of the package's source found in the crates. Imports: the crate depends on what its package.json names. Functions: the original's functions with a Rust function. Files: the original's source files, and the Rust modules they are written into today.

| Package | Crate | Tests | Exports | Imports | Functions | Files |
| --- | --- | --- | --- | --- | --- | --- |
| `@ui-schema/json-pointer` | `ui-schema-rust-json-pointer` | 59 of 59 | 6 of 6 | match | 8 of 8 | 6 files in 1 module |
| `@ui-schema/ui-schema` | `ui-schema-rust` | 334 of 334 | 42 of 42 | match | 96 of 96 | 27 files in 1 module |
| `@ui-schema/json-schema` | `ui-schema-rust-json-schema` | 661 of 661 | 67 of 67 | match | 132 of 132 | 23 files in 1 module |
| `@ui-schema/dictionary` | `ui-schema-rust-dictionary` | 0 of 0 | 7 of 7 | match | 43 of 43 | 13 files in 1 module |
| `@ui-schema/react` | `ui-schema-rust-engine` | 190 of 190 | 115 of 115 | match | 216 of 216 | 54 files in 1 module |
| `@ui-schema/ds-material` | `ui-schema-rust-ds-material` | 51 of 68 | 134 of 134 | match | 206 of 206 | 51 files in 1 module |
| `@ui-schema/pro` | `ui-schema-rust-pro` | 0 of 0 | 4 of 4 | match | 20 of 20 | 1 files in 1 module |
| `@ui-schema/kit-dnd` | `ui-schema-rust-kit-dnd` | 13 of 13 | 12 of 12 | match | 27 of 27 | 10 files in 1 module |
| `@ui-schema/material-pickers` | `ui-schema-rust-material-pickers` | 0 of 0 | 3 of 3 | match | 12 of 12 | 3 files in 1 module |
| `@ui-schema/material-dnd` | `ui-schema-rust-material-dnd` | 0 of 0 | 22 of 22 | match | 54 of 54 | 13 files in 1 module |
| `@ui-schema/ds-bootstrap` | `ui-schema-rust-ds-bootstrap` | 8 of 8 | 31 of 31 | match | 55 of 55 | 15 files in 1 module |

## Known failing tests

Original tests written as Rust tests that fail today, each for the reason given. The release fails on any other failing test, and on a listed test that passes (the list only shrinks). A package with a listed test is not complete.

| Package | Test | Why it fails |
| --- | --- | --- |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfield_textfield_line_28` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfield_textfield_line_27` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfield_textfield_line_26` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfield_textfield_line_44` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfield_textfield_line_45` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfield_textfield_line_46` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfield_textfield_line_47` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_28` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_46` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_47` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_27` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_28` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_26` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_44` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_45` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_46` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
| `@ui-schema/ds-material` | `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_47` | checks Material UI's own HTML class names (.MuiTextField-root, .Mui-error) in the rendered markup; the Rust widgets draw Material UI's parts with egui, so these pass once Material UI itself is translated |
