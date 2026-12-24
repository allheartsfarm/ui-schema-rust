//! What @ui-schema/material-code hands CodeMirror, for MUI's default palettes: useHighlightStyle's tag styles and
//! useEditorTheme's theme spec (no custom styles). The same tables as adapters/library/code-editor/material.mjs;
//! the stories prove the two agree with the original.

use crate::highlight::{modify, t, HighlightStyle, TagSpec};
use crate::theme::Theme;

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    pub text_primary: &'static str,
    pub text_secondary: &'static str,
    pub background_paper: &'static str,
    pub background_default: &'static str,
    pub primary_main: &'static str,
    pub error_main: &'static str,
    pub info_light: &'static str,
    pub info_dark: &'static str,
    pub divider: &'static str,
}

/// MUI 7 `createTheme()` defaults
pub const LIGHT: Palette = Palette {
    dark: false, text_primary: "rgba(0, 0, 0, 0.87)", text_secondary: "rgba(0, 0, 0, 0.6)", background_paper: "#fff",
    background_default: "#fff", primary_main: "#1976d2", error_main: "#d32f2f", info_light: "#03a9f4", info_dark: "#01579b",
    divider: "rgba(0, 0, 0, 0.12)",
};
pub const DARK: Palette = Palette {
    dark: true, text_primary: "#fff", text_secondary: "rgba(255, 255, 255, 0.7)", background_paper: "#121212",
    background_default: "#121212", primary_main: "#90caf9", error_main: "#f44336", info_light: "#4fc3f7", info_dark: "#0288d1",
    divider: "rgba(255, 255, 255, 0.12)",
};

const BORDER_RADIUS: f32 = 4.0;
fn spacing(n: f32) -> String {
    format!("{}px", crate::css::num((8.0 * n) as f64))
}

/// useHighlightStyle.ts:14-113, the spec list in the same order
pub fn highlight_specs(p: &Palette, headline_underline: bool) -> Vec<TagSpec> {
    let d = p.dark;
    let pick = |dark: &'static str, light: &'static str| if d { dark } else { light };
    let heading: Vec<(&str, &str)> =
        if headline_underline { vec![("textDecoration", "underline"), ("fontWeight", "bold")] } else { vec![("fontWeight", "bold")] };
    vec![
        TagSpec::new(vec![t("link")], &[("textDecoration", "underline")]),
        TagSpec::new(vec![t("heading")], &heading),
        TagSpec::new(vec![t("meta")], &[("color", pick("#43978b", "#2a719b"))]),
        TagSpec::new(vec![t("emphasis")], &[("fontStyle", "italic")]),
        TagSpec::new(vec![t("strong")], &[("fontWeight", "bold")]),
        TagSpec::new(vec![t("strikethrough")], &[("textDecoration", "line-through")]),
        TagSpec::new(vec![t("keyword")], &[("color", pick("#f746ec", "#8e0b99"))]),
        TagSpec::new(vec![t("atom"), t("bool"), t("null"), t("url"), t("contentSeparator"), t("labelName")], &[("color", pick("#978ed3", "#121cb1"))]),
        TagSpec::new(vec![t("literal")], &[("color", pick("#2da273", "#116644"))]),
        TagSpec::new(vec![t("inserted")], &[("color", pick("#1a9544", "#068248"))]),
        TagSpec::new(vec![t("deleted")], &[("color", pick("#d22c2c", "#aa1111"))]),
        TagSpec::new(vec![t("brace")], &[("color", p.text_secondary)]),
        TagSpec::new(vec![t("bracket")], &[("color", pick("#4b88d7", "#0d64d5"))]),
        TagSpec::new(vec![t("string")], &[("color", pick("#83ca69", "#08822c"))]),
        TagSpec::new(vec![t("regexp"), t("escape"), modify("special", t("string"))], &[("color", "#ee4400")]),
        TagSpec::new(
            vec![modify("definition", t("variableName")), modify("special", t("variableName")), t("variableName"), t("attributeName")],
            &[("color", pick("#5279ec", "#255fb9"))],
        ),
        TagSpec::new(vec![modify("local", t("variableName"))], &[("color", pick("#8e6bdf", "#6b38e1"))]),
        TagSpec::new(vec![t("typeName"), t("namespace")], &[("color", pick("#ec4837", "#b7382b"))]),
        TagSpec::new(vec![t("className")], &[("color", pick("#3c8b9b", "#116677"))]),
        TagSpec::new(vec![t("macroName")], &[("color", "#225566")]),
        TagSpec::new(vec![modify("definition", t("propertyName"))], &[("color", pick("#2981df", "#0000cc"))]),
        TagSpec::new(vec![t("comment")], &[("color", pick("#738284", "#6b7677"))]),
        TagSpec::new(vec![t("invalid")], &[("color", p.error_main)]),
    ]
}

pub fn highlight_style(p: &Palette, headline_underline: bool) -> HighlightStyle {
    HighlightStyle::define(&highlight_specs(p, headline_underline))
}

/// TextField variants material-code handles, plus its own `embed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Standard,
    Outlined,
    Filled,
    Embed,
}

/// useEditorTheme.ts:29-196 with no custom styles: the spec EditorView.theme gets.
pub fn editor_theme_spec(p: &Palette, variant: Variant, read_only: bool, dense: bool) -> Vec<(String, Vec<(String, String)>)> {
    let radius = if variant == Variant::Standard { format!("{}px", crate::css::num(BORDER_RADIUS as f64)) } else { "0".into() };
    let line_height = if dense { "1.3em" } else { "1.43125em" };
    let line_padding = if dense { "0 2px 0 4px" } else { "0px 3px 0px 4px" };
    let content_padding = if dense { "0".to_string() } else { format!("{} 0", spacing(0.5)) };
    let border_default = if p.dark { "rgba(255, 255, 255, 0.23)" } else { "rgba(0, 0, 0, 0.23)" };
    let active_selection = if p.dark { p.info_dark } else { p.info_light };
    let mut spec: Vec<(&str, Vec<(&str, String)>)> = vec![
        ("&", vec![("color", p.text_primary.into()), ("caretColor", p.text_primary.into()), ("backgroundColor", p.background_paper.into()), ("width", "100%".into())]),
        ("&.cm-editor", vec![("outline", format!("1px solid {}", if variant == Variant::Standard { border_default } else { "transparent" })), ("borderRadius", radius.clone())]),
    ];
    if variant == Variant::Standard && !read_only {
        spec.push(("&.cm-editor:hover", vec![("outline", format!("1px solid {}", p.text_primary))]));
    }
    match variant {
        Variant::Standard => {
            spec.push(("&.cm-editor.invalid", vec![("outline", format!("1px solid {}", p.error_main))]));
            spec.push(("&.cm-editor.cm-focused", vec![("outline", format!("2px solid {}", p.primary_main))]));
            spec.push(("&.cm-editor.cm-focused.invalid", vec![("outline", format!("2px solid {}", p.error_main))]));
        }
        Variant::Embed => {
            spec.push(("&.cm-editor.invalid", vec![("outline", format!("1px solid {}", p.error_main))]));
            spec.push(("&.cm-editor.cm-focused", vec![("outline", "0".into())]));
            spec.push(("&.cm-editor.cm-focused.invalid", vec![("outline", format!("2px solid {}", p.error_main))]));
        }
        _ => {}
    }
    spec.extend([
        ("& .cm-content", vec![("caretColor", p.text_primary.into()), ("lineHeight", line_height.into()), ("padding", content_padding)]),
        ("& .cm-cursor, & .cm-dropCursor", vec![("borderLeftColor", p.text_primary.into())]),
        ("& .cm-scroller", vec![("lineHeight", line_height.into())]),
        ("&.cm-focused .cm-cursor", vec![("borderLeftColor", p.text_primary.into())]),
        ("&.cm-editor .cm-line", vec![("padding", line_padding.into())]),
        ("&.cm-editor.cm-focused .cm-activeLine", vec![("backgroundColor", p.divider.into())]),
        ("&.cm-editor .cm-activeLine", vec![("backgroundColor", "transparent".into())]),
        ("&.cm-editor .cm-selectionMatch", vec![("backgroundColor", "#ae38a782".into())]),
        ("&.cm-editor.cm-focused .cm-gutterElement.cm-activeLineGutter", vec![("backgroundColor", p.divider.into())]),
        ("& .cm-gutterElement.cm-activeLineGutter", vec![("backgroundColor", "transparent".into())]),
        ("&.cm-focused .cm-selectionBackground, & ::selection", vec![("backgroundColor", active_selection.into())]),
        ("& .cm-gutters", vec![("backgroundColor", p.background_default.into()), ("color", p.text_secondary.into()), ("border", "none".into()), ("borderTopLeftRadius", radius.clone()), ("borderBottomLeftRadius", radius)]),
        ("& .cm-gutters .cm-lineNumbers .cm-gutterElement", vec![("paddingLeft", spacing(1.0))]),
        ("&.cm-editor .cm-foldPlaceholder", vec![("padding", format!("0 {}", spacing(0.5))), ("backgroundColor", (if p.dark { p.background_paper } else { p.background_default }).into()), ("borderColor", p.divider.into()), ("color", p.primary_main.into())]),
    ]);
    spec.into_iter().map(|(k, v)| (k.to_string(), v.into_iter().map(|(a, b)| (a.to_string(), b)).collect())).collect()
}

pub fn editor_theme(p: &Palette, variant: Variant, read_only: bool, dense: bool) -> Theme {
    Theme::new(&editor_theme_spec(p, variant, read_only, dense), p.dark).expect("material theme parses")
}
