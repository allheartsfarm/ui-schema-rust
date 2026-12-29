// Written by convert/src/steps/writers/rust-js/mui-facts.mjs from the Material UI -> egui-material3 mapping: do not edit by hand.
//! Material UI's behaviour facts the egui drawing follows: (component, rule).
const FACTS: &[(&str, &str)] = &[
    ("TextField", "no-character-counter"), // inputProps: @mui/material 7.3.11 esm/TextField/TextField.js (no counter; InputBase passes inputProps to <input>)
    ("Slider", "thumbs-share-label"), // aria-label: @mui/material 7.3.11 esm/Slider/Slider.js:793
    ("Slider", "thumbs-whole-range"), // aria-label: @mui/material 7.3.11 esm/Slider/useSlider.js:666-667
    ("Button", "name-in-capitals"), // children: @mui/material 7.3.11 esm/Button/Button.js:90, esm/styles/createTypography.js:67
    ("MenuItem", "selected-by-value"), // selected: @mui/material 7.3.11 esm/Select/SelectInput.js:383
    ("MenuItem", "highlight-not-selected"), // selected: @mui/material 7.3.11 esm/MenuList/MenuList.js (autoFocusItem moves focus only) + esm/Select/SelectInput.js:383
    ("SelectInput", "listbox-named-by-label"), // labelId: @mui/material 7.3.11 esm/Select/SelectInput.js:528
    ("SelectInput", "named-by-label-and-shown-text"), // labelId: @mui/material 7.3.11 esm/Select/Select.js:129-131, esm/Select/SelectInput.js:442, 471
];
/// whether Material UI's component does what the rule names (adapters/material.rs asks)
pub fn holds(component: &str, rule: &str) -> bool { FACTS.iter().any(|(c, r)| *c == component && *r == rule) }
