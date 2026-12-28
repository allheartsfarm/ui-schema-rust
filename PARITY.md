# What is proven to match UI Schema

Pinned original: https://github.com/ui-schema/ui-schema at `7c943fef9b148cffa0dad7f3dd6ebbb35aa5f774`.

## In this folder (`cargo test`)

The original's unit tests that call one export and check its answer, translated to Rust tests (each names the
original test and its file and line).

| Test target | Passed | Failed |
| --- | --- | --- |
| lib | 30 | 0 |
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

- `recorded_binding_components_group_renderer__10`: thread 'recorded_binding_components_group_renderer__10' (13088) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__11`: thread 'recorded_binding_components_group_renderer__11' (13089) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer`: thread 'recorded_binding_components_group_renderer' (13086) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__1`: thread 'recorded_binding_components_group_renderer__1' (13087) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__12`: thread 'recorded_binding_components_group_renderer__12' (13090) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__13`: thread 'recorded_binding_components_group_renderer__13' (13091) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__14`: thread 'recorded_binding_components_group_renderer__14' (13092) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__15`: thread 'recorded_binding_components_group_renderer__15' (13093) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__2`: thread 'recorded_binding_components_group_renderer__2' (13094) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__4`: thread 'recorded_binding_components_group_renderer__4' (13096) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__5`: thread 'recorded_binding_components_group_renderer__5' (13097) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__3`: thread 'recorded_binding_components_group_renderer__3' (13095) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__7`: thread 'recorded_binding_components_group_renderer__7' (13099) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__6`: thread 'recorded_binding_components_group_renderer__6' (13098) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__8`: thread 'recorded_binding_components_group_renderer__8' (13100) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `recorded_binding_components_group_renderer__9`: thread 'recorded_binding_components_group_renderer__9' (13101) panicked at crates/ui-schema-rust-ds-bootstrap/tests/support/mod.rs:379:5:
- `mock_schema_meta_provider__widgets_textfield_textfield_line_28`: thread 'mock_schema_meta_provider__widgets_textfield_textfield_line_28' (13446) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfield_textfield_line_27`: thread 'mock_schema_meta_provider__widgets_textfield_textfield_line_27' (13445) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfield_textfield_line_26`: thread 'mock_schema_meta_provider__widgets_textfield_textfield_line_26' (13444) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfield_textfield_line_45`: thread 'mock_schema_meta_provider__widgets_textfield_textfield_line_45' (13449) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfield_textfield_line_44`: thread 'mock_schema_meta_provider__widgets_textfield_textfield_line_44' (13448) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfield_textfield_line_46`: thread 'mock_schema_meta_provider__widgets_textfield_textfield_line_46' (13450) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfield_textfield_line_47`: thread 'mock_schema_meta_provider__widgets_textfield_textfield_line_47' (13451) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_28`: thread 'mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_28' (13454) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_47`: thread 'mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_47' (13459) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_46`: thread 'mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_46' (13458) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_28`: thread 'mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_28' (13462) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_26`: thread 'mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_26' (13460) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_27`: thread 'mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_27' (13461) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_47`: thread 'mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_47' (13467) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_44`: thread 'mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_44' (13464) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_46`: thread 'mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_46' (13466) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_45`: thread 'mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_45' (13465) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:271:5:
- `recorded_binding_components_error_fallback__1`: thread 'recorded_binding_components_error_fallback__1' (13471) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback`: thread 'recorded_binding_components_error_fallback' (13470) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__11`: thread 'recorded_binding_components_error_fallback__11' (13473) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__10`: thread 'recorded_binding_components_error_fallback__10' (13472) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__13`: thread 'recorded_binding_components_error_fallback__13' (13475) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__12`: thread 'recorded_binding_components_error_fallback__12' (13474) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__15`: thread 'recorded_binding_components_error_fallback__15' (13477) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__16`: thread 'recorded_binding_components_error_fallback__16' (13478) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__17`: thread 'recorded_binding_components_error_fallback__17' (13479) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__14`: thread 'recorded_binding_components_error_fallback__14' (13476) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__19`: thread 'recorded_binding_components_error_fallback__19' (13481) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__18`: thread 'recorded_binding_components_error_fallback__18' (13480) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__2`: thread 'recorded_binding_components_error_fallback__2' (13482) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__20`: thread 'recorded_binding_components_error_fallback__20' (13483) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__21`: thread 'recorded_binding_components_error_fallback__21' (13484) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__23`: thread 'recorded_binding_components_error_fallback__23' (13486) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__22`: thread 'recorded_binding_components_error_fallback__22' (13485) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__3`: thread 'recorded_binding_components_error_fallback__3' (13487) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__4`: thread 'recorded_binding_components_error_fallback__4' (13488) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__5`: thread 'recorded_binding_components_error_fallback__5' (13489) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__8`: thread 'recorded_binding_components_error_fallback__8' (13492) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__9`: thread 'recorded_binding_components_error_fallback__9' (13493) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__7`: thread 'recorded_binding_components_error_fallback__7' (13491) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_binding_components_error_fallback__6`: thread 'recorded_binding_components_error_fallback__6' (13490) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check`: thread 'recorded_widgets_extended_options_check' (13707) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__10`: thread 'recorded_widgets_extended_options_check__10' (13709) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__11`: thread 'recorded_widgets_extended_options_check__11' (13710) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__1`: thread 'recorded_widgets_extended_options_check__1' (13708) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__15`: thread 'recorded_widgets_extended_options_check__15' (13714) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__14`: thread 'recorded_widgets_extended_options_check__14' (13713) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__13`: thread 'recorded_widgets_extended_options_check__13' (13712) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__16`: thread 'recorded_widgets_extended_options_check__16' (13715) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__17`: thread 'recorded_widgets_extended_options_check__17' (13716) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__2`: thread 'recorded_widgets_extended_options_check__2' (13719) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__18`: thread 'recorded_widgets_extended_options_check__18' (13717) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__4`: thread 'recorded_widgets_extended_options_check__4' (13723) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__21`: thread 'recorded_widgets_extended_options_check__21' (13721) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__20`: thread 'recorded_widgets_extended_options_check__20' (13720) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__3`: thread 'recorded_widgets_extended_options_check__3' (13722) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__5`: thread 'recorded_widgets_extended_options_check__5' (13724) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__7`: thread 'recorded_widgets_extended_options_check__7' (13726) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__8`: thread 'recorded_widgets_extended_options_check__8' (13727) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__9`: thread 'recorded_widgets_extended_options_check__9' (13728) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio`: thread 'recorded_widgets_extended_options_radio' (13729) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__1`: thread 'recorded_widgets_extended_options_radio__1' (13730) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__10`: thread 'recorded_widgets_extended_options_radio__10' (13731) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__11`: thread 'recorded_widgets_extended_options_radio__11' (13732) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_check__6`: thread 'recorded_widgets_extended_options_check__6' (13725) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__12`: thread 'recorded_widgets_extended_options_radio__12' (13733) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__13`: thread 'recorded_widgets_extended_options_radio__13' (13734) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__16`: thread 'recorded_widgets_extended_options_radio__16' (13737) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__15`: thread 'recorded_widgets_extended_options_radio__15' (13736) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__14`: thread 'recorded_widgets_extended_options_radio__14' (13735) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__17`: thread 'recorded_widgets_extended_options_radio__17' (13738) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__18`: thread 'recorded_widgets_extended_options_radio__18' (13739) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__2`: thread 'recorded_widgets_extended_options_radio__2' (13741) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__20`: thread 'recorded_widgets_extended_options_radio__20' (13742) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__19`: thread 'recorded_widgets_extended_options_radio__19' (13740) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__4`: thread 'recorded_widgets_extended_options_radio__4' (13744) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__5`: thread 'recorded_widgets_extended_options_radio__5' (13745) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__3`: thread 'recorded_widgets_extended_options_radio__3' (13743) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__6`: thread 'recorded_widgets_extended_options_radio__6' (13746) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__7`: thread 'recorded_widgets_extended_options_radio__7' (13747) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__8`: thread 'recorded_widgets_extended_options_radio__8' (13748) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_widgets_extended_options_radio__9`: thread 'recorded_widgets_extended_options_radio__9' (13749) panicked at crates/ui-schema-rust-ds-material/tests/support/mod.rs:379:5:
- `recorded_memo`: thread 'recorded_memo' (14741) panicked at crates/ui-schema-rust-engine/tests/support/mod.rs:379:5:
- `recorded_memo__2`: thread 'recorded_memo__2' (14743) panicked at crates/ui-schema-rust-engine/tests/support/mod.rs:379:5:
- `recorded_gen_id__12`: thread 'recorded_gen_id__12' (15673) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id`: thread 'recorded_gen_id' (15669) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__14`: thread 'recorded_gen_id__14' (15675) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__11`: thread 'recorded_gen_id__11' (15672) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__16`: thread 'recorded_gen_id__16' (15677) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__18`: thread 'recorded_gen_id__18' (15679) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__17`: thread 'recorded_gen_id__17' (15678) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__20`: thread 'recorded_gen_id__20' (15682) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__21`: thread 'recorded_gen_id__21' (15683) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__19`: thread 'recorded_gen_id__19' (15680) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__23`: thread 'recorded_gen_id__23' (15685) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__5`: thread 'recorded_gen_id__5' (15688) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__4`: thread 'recorded_gen_id__4' (15687) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__6`: thread 'recorded_gen_id__6' (15689) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_gen_id__8`: thread 'recorded_gen_id__8' (15691) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__11`: thread 'recorded_move_dragged_value__11' (15696) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__10`: thread 'recorded_move_dragged_value__10' (15695) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__12`: thread 'recorded_move_dragged_value__12' (15697) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__15`: thread 'recorded_move_dragged_value__15' (15700) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__13`: thread 'recorded_move_dragged_value__13' (15698) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__14`: thread 'recorded_move_dragged_value__14' (15699) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__16`: thread 'recorded_move_dragged_value__16' (15701) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__17`: thread 'recorded_move_dragged_value__17' (15702) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__21`: thread 'recorded_move_dragged_value__21' (15707) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__22`: thread 'recorded_move_dragged_value__22' (15708) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__23`: thread 'recorded_move_dragged_value__23' (15709) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__4`: thread 'recorded_move_dragged_value__4' (15711) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__6`: thread 'recorded_move_dragged_value__6' (15713) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_move_dragged_value__8`: thread 'recorded_move_dragged_value__8' (15715) panicked at crates/ui-schema-rust-kit-dnd/tests/support/mod.rs:379:5:
- `recorded_match_block__5`: thread 'recorded_match_block__5' (15756) panicked at crates/ui-schema-rust-material-dnd/tests/support/mod.rs:379:5:
- `recorded_match_block__22`: thread 'recorded_match_block__22' (15752) panicked at crates/ui-schema-rust-material-dnd/tests/support/mod.rs:379:5:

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
- Exports with no Rust function: 9 (`MockSchema`: type only (no runtime value), `MockSchemaMetaProvider`: type only (no runtime value), `MockSchemaProvider`: type only (no runtime value), `MockWidgets`: type only (no runtime value), `App`: type only (no runtime value), `browserT`: type only (no runtime value), `schemaDatePickers`: type only (no runtime value), `ThemerProvider`: type only (no runtime value), `useThemer`: type only (no runtime value))

## Parity per package

Ours of the original's, counted by the release command. Tests: the original's own test cases that run and pass as Rust tests. Exports: each export of the package's source found in the crates. Imports: the crate depends on what its package.json names. Functions: the original's functions with a Rust function. Files: the original's source files, and the Rust modules they are written into today. Model types: the parameters, results and locals of the package's own functions that the model types (annotations and the TypeScript checker).

| Package | Crate | Tests | Exports | Imports | Functions | Plain Rust types | Typed answers checked | Model types | Files |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `@ui-schema/json-pointer` | `ui-schema-rust-json-pointer` | 59 of 59 | 6 of 6 | match, 6 of 6 files | 8 of 8 | 6 of 6 | 55 of 55 | 19 of 25 | 6 files in 1 module |
| `@ui-schema/ui-schema` | `ui-schema-rust` | 334 of 334 | 42 of 42 | match, 27 of 27 files | 96 of 96 | 28 of 42 | 71 of 71 | 300 of 400 | 27 files in 1 module |
| `@ui-schema/json-schema` | `ui-schema-rust-json-schema` | 661 of 661 | 67 of 67 | match, 23 of 23 files | 132 of 132 | 42 of 55 | 155 of 155 | 367 of 504 | 23 files in 1 module |
| `@ui-schema/dictionary` | `ui-schema-rust-dictionary` | 0 of 0 | 7 of 7 | match, 13 of 13 files | 43 of 43 | 1 of 13 | 0 of 0 | 26 of 76 | 13 files in 1 module |
| `@ui-schema/react` | `ui-schema-rust-engine` | 190 of 190 | 115 of 115 | match, 54 of 54 files | 216 of 216 | 59 of 94 | 0 of 0 | 646 of 851 | 54 files in 1 module |
| `@ui-schema/ds-material` | `ui-schema-rust-ds-material` | 51 of 68 | 134 of 134 | match, 51 of 51 files | 206 of 206 | 67 of 88 | 14 of 14 | 1042 of 1302 | 51 files in 1 module |
| `@ui-schema/pro` | `ui-schema-rust-pro` | 0 of 0 | 4 of 4 | match, 1 of 1 files | 20 of 20 | 1 of 4 | 0 of 0 | 61 of 91 | 1 files in 1 module |
| `@ui-schema/kit-dnd` | `ui-schema-rust-kit-dnd` | 13 of 13 | 12 of 12 | match, 10 of 10 files | 27 of 27 | 9 of 12 | 10 of 10 | 138 of 165 | 10 files in 1 module |
| `@ui-schema/material-pickers` | `ui-schema-rust-material-pickers` | 0 of 0 | 3 of 3 | match, 3 of 3 files | 12 of 12 | 3 of 3 | 0 of 0 | 48 of 84 | 3 files in 1 module |
| `@ui-schema/material-dnd` | `ui-schema-rust-material-dnd` | 0 of 0 | 22 of 22 | match, 13 of 13 files | 54 of 54 | 15 of 22 | 0 of 0 | 224 of 316 | 13 files in 1 module |
| `@ui-schema/ds-bootstrap` | `ui-schema-rust-ds-bootstrap` | 8 of 8 | 31 of 31 | match, 15 of 15 files | 55 of 55 | 17 of 23 | 0 of 0 | 204 of 288 | 15 files in 1 module |

### Exports without plain Rust types, and why

- `@ui-schema/ui-schema`: 4 a map with keys that are not text; 2  not read as a type yet; 2 a union of struct | list | map | value; 2 a class: instances are Values (no Rust struct yet); 1 a union of value | num; 1 Object not read as a type yet; 1 a union of map | value; 1 the reader left no type for this position
- `@ui-schema/json-schema`: 10 a union of struct | list | map | value; 1 the reader left no type for this position; 1 a module-level value of any (no Rust type yet); 1 Partial not read as a type yet
- `@ui-schema/dictionary`: 6 a module-level value of any (no Rust type yet); 6 a module-level value (no Rust type yet)
- `@ui-schema/react`: 8 intersection has no Rust form yet; 4 a map with keys that are not text; 3 a module-level value (no Rust type yet); 2 a module-level value of P, WidgetPluginProps, ReactNode (no Rust type yet); 2 an inline object type; 2 a union of value | struct; 2 a class: instances are Values (no Rust struct yet); 1 RecordOf not read as a type yet; 1 MapOf not read as a type yet; 1 a module-level value of ObjectRendererProps, ReactNode (no Rust type yet); 1 a module-level value of PPlugin, Omit, WidgetProps, Partial, Pick, unknown (no Rust type yet); 1 a module-level value of SchemaResourceProviderProps (no Rust type yet); 1 a module-level value of C, any, SchemaRootContext (no Rust type yet); 1 a module-level value of UIStoreActions, UIStoreType, UIStoreUpdaterData (no Rust type yet); 1 a module-level value of UIApiContextType (no Rust type yet); 1 a module-level value of UIStoreTypeFactory (no Rust type yet); 1 the reader left no type for this position; 1 a tuple; 1 SchemaRootContext['definitions'] not read as a type yet
- `@ui-schema/ds-material`: 2 a module-level value of Omit, WidgetProps, A (no Rust type yet); 1 a module-level value of WidgetProps, BindingTypeGeneric, MuiBindingComponents (no Rust type yet); 1 a module-level value of WidgetProps, Omit, any, MuiBindingComponents, AccordionStackBaseProps, Validity (no Rust type yet); 1 a module-level value of A, B, WP, WidgetOverride, Next, Omit (no Rust type yet); 1 KeyboardEvent not read as a type yet; 1 a module-level value of P, WidgetProps (no Rust type yet); 1 a module-level value of ComponentItemMore, ComponentItemPos, ComponentItem, ComponentFooter, Omit, any (no Rust type yet); 1 a module-level value of ComponentPos, ComponentMore, GenericListItemProps (no Rust type yet); 1 a module-level value of WidgetProps (no Rust type yet); 1 a module-level value of Omit, WidgetProps, any, MuiBindingComponents, ListButtonOverwrites, A (no Rust type yet); 1 a module-level value of Omit, WidgetProps, any, MuiBindingComponents, ListButtonOverwrites (no Rust type yet); 1 a module-level value of Pick, WidgetProps, BindingTypeGeneric, IconButtonProps, WithOnChange (no Rust type yet); 1 a module-level value of TableContextType (no Rust type yet); 1 a module-level value of Omit, WidgetProps, any, MuiBindingComponents, TableRendererExtractorProps, A (no Rust type yet); 1 a module-level value of Omit, WidgetProps, any, MuiBindingComponents, WithOnChange, TableRendererBaseProps (no Rust type yet); 1 a module-level value of WidgetProps, Omit, any, MuiBindingComponents, TableRendererExtractorProps (no Rust type yet); 1 a module-level value of Omit, WidgetProps, any, MuiBindingComponents, UIMetaReadContextType, A (no Rust type yet); 1 a module-level value of InputProps, Omit, any, unknown (no Rust type yet); 1 a module-level value of Omit, any, unknown, P (no Rust type yet); 1 intersection has no Rust form yet
- `@ui-schema/pro`: 2 RecordOf not read as a type yet; 1 a class: instances are Values (no Rust struct yet)
- `@ui-schema/kit-dnd`: 1 a module-level value of K, DndIntentTypeY, DndIntentTypeX (no Rust type yet); 1 a module-level value of KitDndProviderContextType, HTMLElement, ItemSpec (no Rust type yet); 1 the reader left no type for this position
- `@ui-schema/material-dnd`: 1 a module-level value of C, HTMLElement, S, DragDropSpec, Omit, DraggableRendererProps (no Rust type yet); 1 a module-level value of Omit, WidgetProps, any, DragDropBlockComponentsBinding, WithDndBlock (no Rust type yet); 1 a module-level value of DragDropBlockContextType (no Rust type yet); 1 a module-level value of WidgetProps, BindingTypeGeneric, DragDropBlockComponentsBinding (no Rust type yet); 1 Omit not read as a type yet; 1 a module-level value of WidgetProps, WithOnChange, SortableListProps (no Rust type yet); 1 a module-level value of C, HTMLElement, S, DragDropSpec, DndListItemComponentProps, DraggableRendererProps (no Rust type yet)
- `@ui-schema/ds-bootstrap`: 2 a module-level value of Omit, WidgetProps, A (no Rust type yet); 1 a module-level value of ErrorFallbackProps, A, B, WP, WidgetOverride, Next (no Rust type yet); 1 the reader left no type for this position; 1 a module-level value (no Rust type yet); 1 a module-level value of Omit, A (no Rust type yet)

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
