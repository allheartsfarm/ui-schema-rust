# Event handlers

Every event handler and subscription in the original packages' source, and how the Rust crates answer it: **raised** (the egui shell raises the event as the browser would: capture, target and bubble phases, stopPropagation and preventDefault), **adapter** (an adapter answers it, e.g. drag and drop), **translated** (a prop of the package's own component, called by its translated code). 81 raised, 7 adapter, 28 translated, 0 missing.

| Package | Where | Handler | On | How |
| --- | --- | --- | --- | --- |
| @ui-schema/react | UIStore/UIStoreProvider.tsx:40 | onChange | UIStoreActionsProvider | translated |
| @ui-schema/react | UIStore/extractValidity.tsx:21 | onChange | Component | translated |
| @ui-schema/react | UIStore/extractValue.tsx:19 | onChange | Component | translated |
| @ui-schema/react | Utils/useDebounceValue/useDebounceValue.ts:29 | clearTimeout |  | raised |
| @ui-schema/react | Utils/useDebounceValue/useDebounceValue.ts:34 | setTimeout |  | raised |
| @ui-schema/react | Utils/useDebounceValue/useDebounceValue.ts:37 | clearTimeout |  | raised |
| @ui-schema/react | Utils/useDebounceValue/useDebounceValue.ts:45 | clearTimeout |  | raised |
| @ui-schema/react | WidgetEngine/WidgetEngine.tsx:150 | onChange | NextPluginMemo | translated |
| @ui-schema/ds-material | BaseComponents/GenericList/GenericListContent.tsx:77 | onChange | ComponentItem | translated |
| @ui-schema/ds-material | BaseComponents/GenericList/GenericListContent.tsx:94 | onChange | ComponentFooter | translated |
| @ui-schema/ds-material | BaseComponents/GenericList/GenericListFooter.tsx:43 | onClick | ListButton | translated |
| @ui-schema/ds-material | BaseComponents/GenericList/GenericListItemMore.tsx:19 | onClick | IconButton | raised |
| @ui-schema/ds-material | BaseComponents/GenericList/GenericListItemPos.tsx:24 | onClick | IconButton | raised |
| @ui-schema/ds-material | BaseComponents/GenericList/GenericListItemPos.tsx:51 | onClick | IconButton | raised |
| @ui-schema/ds-material | BaseComponents/Table/TableFooter.tsx:78 | onClick | ListButton | translated |
| @ui-schema/ds-material | BaseComponents/Table/TableFooter.tsx:127 | onPageChange | TablePagination | adapter |
| @ui-schema/ds-material | BaseComponents/Table/TableFooter.tsx:128 | onRowsPerPageChange | TablePagination | adapter |
| @ui-schema/ds-material | BaseComponents/Table/TablePaginationActions.tsx:50 | onClick | IconButton | raised |
| @ui-schema/ds-material | BaseComponents/Table/TablePaginationActions.tsx:59 | onClick | IconButton | raised |
| @ui-schema/ds-material | BaseComponents/Table/TablePaginationActions.tsx:68 | onClick | IconButton | raised |
| @ui-schema/ds-material | BaseComponents/Table/TablePaginationActions.tsx:82 | onClick | IconButton | raised |
| @ui-schema/ds-material | BaseComponents/Table/TableRenderer.tsx:129 | onChange | TableFooter | translated |
| @ui-schema/ds-material | BaseComponents/Table/TableRowActionDelete.tsx:30 | onClick | IconButton | raised |
| @ui-schema/ds-material | BaseComponents/Table/TableRowRenderer.tsx:122 | onChange | TableRowActionDelete | translated |
| @ui-schema/ds-material | Component/InfoRenderer/InfoRenderer.tsx:46 | onClick | IconButton | raised |
| @ui-schema/ds-material | Component/InfoRenderer/InfoRenderer.tsx:53 | onClick | Button | raised |
| @ui-schema/ds-material | Component/InfoRenderer/InfoRenderer.tsx:59 | onClose | Dialog | adapter |
| @ui-schema/ds-material | Component/InfoRenderer/InfoRenderer.tsx:65 | onClick | Button | raised |
| @ui-schema/ds-material | Component/ListButton/ListButton.tsx:35 | onClick | IconButton | raised |
| @ui-schema/ds-material | Component/ListButton/ListButton.tsx:47 | onClick | Button | raised |
| @ui-schema/ds-material | Grid/Grid.tsx:48 | onContextMenu | Grid | raised |
| @ui-schema/ds-material | GridItemPlugin/GridItemPlugin.tsx:45 | onContextMenu | Grid | raised |
| @ui-schema/ds-material | Widgets/Accordions/Accordions.tsx:47 | onChange | Accordion | raised |
| @ui-schema/ds-material | Widgets/NumberSlider/NumberSlider.tsx:26 | onFocus | SliderThumb | raised |
| @ui-schema/ds-material | Widgets/NumberSlider/NumberSlider.tsx:27 | onBlur | SliderThumb | raised |
| @ui-schema/ds-material | Widgets/NumberSlider/NumberSlider.tsx:28 | onMouseEnter | SliderThumb | raised |
| @ui-schema/ds-material | Widgets/NumberSlider/NumberSlider.tsx:29 | onMouseLeave | SliderThumb | raised |
| @ui-schema/ds-material | Widgets/NumberSlider/NumberSlider.tsx:37 | onClick | IconButton | raised |
| @ui-schema/ds-material | Widgets/NumberSlider/NumberSlider.tsx:154 | onChange | Slider | raised |
| @ui-schema/ds-material | Widgets/NumberSlider/NumberSlider.tsx:176 | onClick | IconButton | raised |
| @ui-schema/ds-material | Widgets/OptionsBoolean/OptionsBoolean.tsx:53 | onChange | Switch | raised |
| @ui-schema/ds-material | Widgets/OptionsCheck/OptionsCheck.tsx:36 | onChange | Checkbox | raised |
| @ui-schema/ds-material | Widgets/OptionsCheck/OptionsCheck.tsx:70 | onChange | OptionCheck | translated |
| @ui-schema/ds-material | Widgets/OptionsRadio/OptionsRadio.tsx:54 | onChange | Radio | raised |
| @ui-schema/ds-material | Widgets/Select/Select.tsx:55 | onChange | MuiSelect | raised |
| @ui-schema/ds-material | Widgets/Select/SelectMulti.tsx:65 | onChange | MuiSelect | raised |
| @ui-schema/ds-material | Widgets/SelectChips/SelectChips.tsx:49 | onClick | Chip | raised |
| @ui-schema/ds-material | Widgets/SimpleList/SimpleList.tsx:47 | onClick | IconButton | raised |
| @ui-schema/ds-material | Widgets/SimpleList/SimpleList.tsx:126 | onChange | SimpleListItem | translated |
| @ui-schema/ds-material | Widgets/SimpleList/SimpleList.tsx:134 | onClick | ListButton | translated |
| @ui-schema/ds-material | Widgets/TextField/TextField.tsx:99 | onClick | TextField | raised |
| @ui-schema/ds-material | Widgets/TextField/TextField.tsx:100 | onFocus | TextField | raised |
| @ui-schema/ds-material | Widgets/TextField/TextField.tsx:101 | onBlur | TextField | raised |
| @ui-schema/ds-material | Widgets/TextField/TextField.tsx:102 | onKeyUp | TextField | raised |
| @ui-schema/ds-material | Widgets/TextField/TextField.tsx:103 | onKeyDown | TextField | raised |
| @ui-schema/ds-material | Widgets/TextField/TextField.tsx:108 | onKeyPress | TextField | raised |
| @ui-schema/ds-material | Widgets/TextField/TextField.tsx:111 | onChange | TextField | raised |
| @ui-schema/ds-material | Widgets/TextFieldCell/TextFieldCell.tsx:113 | onClick | InputBase | raised |
| @ui-schema/ds-material | Widgets/TextFieldCell/TextFieldCell.tsx:114 | onFocus | InputBase | raised |
| @ui-schema/ds-material | Widgets/TextFieldCell/TextFieldCell.tsx:115 | onBlur | InputBase | raised |
| @ui-schema/ds-material | Widgets/TextFieldCell/TextFieldCell.tsx:116 | onKeyUp | InputBase | raised |
| @ui-schema/ds-material | Widgets/TextFieldCell/TextFieldCell.tsx:117 | onKeyDown | InputBase | raised |
| @ui-schema/ds-material | Widgets/TextFieldCell/TextFieldCell.tsx:122 | onKeyPress | InputBase | raised |
| @ui-schema/ds-material | Widgets/TextFieldCell/TextFieldCell.tsx:124 | onChange | InputBase | raised |
| @ui-schema/ds-material | Widgets/TextFieldDebounced/TextFieldDebounced.tsx:91 | onClick | TextField | raised |
| @ui-schema/ds-material | Widgets/TextFieldDebounced/TextFieldDebounced.tsx:92 | onFocus | TextField | raised |
| @ui-schema/ds-material | Widgets/TextFieldDebounced/TextFieldDebounced.tsx:93 | onBlur | TextField | raised |
| @ui-schema/ds-material | Widgets/TextFieldDebounced/TextFieldDebounced.tsx:96 | onKeyUp | TextField | raised |
| @ui-schema/ds-material | Widgets/TextFieldDebounced/TextFieldDebounced.tsx:97 | onKeyDown | TextField | raised |
| @ui-schema/ds-material | Widgets/TextFieldDebounced/TextFieldDebounced.tsx:102 | onKeyPress | TextField | raised |
| @ui-schema/ds-material | Widgets/TextFieldDebounced/TextFieldDebounced.tsx:105 | onChange | TextField | raised |
| @ui-schema/ds-material | WidgetsRead/WidgetOptionsRead/WidgetOptionsRead.tsx:96 | onClick | Box | raised |
| @ui-schema/ds-material | WidgetsRead/WidgetTextFieldRead/WidgetTextFieldRead.tsx:35 | onClick | Box | raised |
| @ui-schema/pro | UIStorePro/UIStorePro.ts:139 | clearTimeout |  | raised |
| @ui-schema/pro | UIStorePro/UIStorePro.ts:140 | setTimeout |  | raised |
| @ui-schema/pro | UIStorePro/UIStorePro.ts:166 | clearTimeout |  | raised |
| @ui-schema/pro | UIStorePro/UIStorePro.ts:184 | clearTimeout |  | raised |
| @ui-schema/kit-dnd | useDraggable/useDraggable.ts:51 | useDrop |  | adapter |
| @ui-schema/kit-dnd | useDraggable/useDraggable.ts:83 | useDrag |  | adapter |
| @ui-schema/material-pickers | WidgetDatePicker/WidgetDatePicker.tsx:53 | onChange | Picker | translated |
| @ui-schema/material-pickers | WidgetDateTimePicker/WidgetDateTimePicker.tsx:53 | onChange | Picker | translated |
| @ui-schema/material-pickers | WidgetTimePicker/WidgetTimePicker.tsx:54 | onChange | Picker | translated |
| @ui-schema/material-dnd | DndBlocksRenderer/DndBlocksRenderer.tsx:72 | onChange | Item | translated |
| @ui-schema/material-dnd | DndListRenderer/DndListRenderer.tsx:83 | onChange | Item | translated |
| @ui-schema/material-dnd | DragDropBlockSelector/DragDropBlockSelector.tsx:16 | onClick | ListItemButton | raised |
| @ui-schema/material-dnd | Widgets/DragDropArea/DragDropArea.tsx:59 | onClose | Dialog | adapter |
| @ui-schema/material-dnd | Widgets/DragDropArea/DragDropArea.tsx:62 | onSelect | Selector | translated |
| @ui-schema/material-dnd | Widgets/DragDropArea/DragDropArea.tsx:76 | onClick | IconButton | raised |
| @ui-schema/material-dnd | Widgets/DropArea/DropArea.tsx:54 | onClose | Dialog | adapter |
| @ui-schema/material-dnd | Widgets/DropArea/DropArea.tsx:57 | onSelect | Selector | translated |
| @ui-schema/material-dnd | Widgets/DropArea/DropArea.tsx:71 | onClick | IconButton | raised |
| @ui-schema/material-dnd | Widgets/SortableList/SortableList.tsx:61 | onClick | IconButton | raised |
| @ui-schema/material-dnd | WidgetsBase/AreaRenderer/AreaRenderer.tsx:97 | onMouseMoveCapture | Box | raised |
| @ui-schema/material-dnd | WidgetsBase/AreaRenderer/AreaRenderer.tsx:104 | onMouseLeave | Box | raised |
| @ui-schema/material-dnd | WidgetsBase/AreaRenderer/AreaRenderer.tsx:116 | onClick | IconButton | raised |
| @ui-schema/material-dnd | WidgetsBase/SortableListItem/SortableListItem.tsx:93 | onMouseMoveCapture | Box | raised |
| @ui-schema/material-dnd | WidgetsBase/SortableListItem/SortableListItem.tsx:100 | onMouseLeave | Box | raised |
| @ui-schema/material-dnd | WidgetsBase/SortableListItem/SortableListItem.tsx:121 | onClick | IconButton | raised |
| @ui-schema/material-dnd | useOnDirectedMove/useOnDirectedMove.ts:35 | clearTimeout |  | raised |
| @ui-schema/material-dnd | useOnDirectedMove/useOnDirectedMove.ts:261 | clearTimeout |  | raised |
| @ui-schema/material-dnd | useOnDirectedMove/useOnDirectedMove.ts:269 | clearTimeout |  | raised |
| @ui-schema/material-dnd | useOnDirectedMove/useOnDirectedMove.ts:274 | setTimeout |  | raised |
| @ui-schema/ds-bootstrap | Component/Icons/Icons.tsx:39 | onClick | button | raised |
| @ui-schema/ds-bootstrap | Component/Icons/Icons.tsx:46 | onClick | BaseIcon | translated |
| @ui-schema/ds-bootstrap | Component/Icons/Icons.tsx:50 | onClick | BaseIcon | translated |
| @ui-schema/ds-bootstrap | Widgets/OptionsBoolean/OptionsBoolean.tsx:34 | onChange | input | raised |
| @ui-schema/ds-bootstrap | Widgets/OptionsCheck/OptionsCheck.tsx:21 | onChange | input | raised |
| @ui-schema/ds-bootstrap | Widgets/OptionsCheck/OptionsCheck.tsx:50 | onChange | CheckInput | translated |
| @ui-schema/ds-bootstrap | Widgets/OptionsCheck/OptionsCheck.tsx:104 | onChange | OptionsCheckValue | translated |
| @ui-schema/ds-bootstrap | Widgets/OptionsRadio/OptionsRadio.tsx:23 | onChange | input | raised |
| @ui-schema/ds-bootstrap | Widgets/OptionsRadio/OptionsRadio.tsx:71 | onChange | RadioInput | translated |
| @ui-schema/ds-bootstrap | Widgets/Select/Select.tsx:38 | onChange | select | raised |
| @ui-schema/ds-bootstrap | Widgets/Select/SelectMulti.tsx:43 | onChange | select | raised |
| @ui-schema/ds-bootstrap | Widgets/SimpleList/SimpleList.tsx:46 | onClick | IconMinus | translated |
| @ui-schema/ds-bootstrap | Widgets/SimpleList/SimpleList.tsx:62 | onClick | IconPlus | translated |
| @ui-schema/ds-bootstrap | Widgets/TextField/TextField.tsx:64 | onChange | Renderer | translated |
