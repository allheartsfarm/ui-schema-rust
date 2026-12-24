//! `@lezer/highlight`'s tags and `@codemirror/language`'s `HighlightStyle`, ported rule for rule:
//! - every standard tag with its parent (the table is @lezer/highlight 1.2's `tags`, in its order);
//! - modifiers (`definition`, `constant`, `function`, `standard`, `local`, `special`): applying modifiers gives one
//!   tag per base and modifier set, whose `set` lists, most specific first, every parent tag with every subset of
//!   the modifiers (`Modifier.get` and `powerSet` in @lezer/highlight);
//! - a highlight style maps tag ids to a style; a token's style is the first tag in its `set` that has one
//!   (`tagHighlighter`), and a later spec for the same tag replaces an earlier one.

use crate::css::{parse_color, Rgba};
use std::sync::{Mutex, OnceLock};

/// The standard tags and their parents, in @lezer/highlight's order.
pub const STANDARD_TAGS: &[(&str, Option<&str>)] = &[
    ("comment", None), ("lineComment", Some("comment")), ("blockComment", Some("comment")), ("docComment", Some("comment")),
    ("name", None), ("variableName", Some("name")), ("typeName", Some("name")), ("tagName", Some("typeName")),
    ("propertyName", Some("name")), ("attributeName", Some("propertyName")), ("className", Some("name")),
    ("labelName", Some("name")), ("namespace", Some("name")), ("macroName", Some("name")),
    ("literal", None), ("string", Some("literal")), ("docString", Some("string")), ("character", Some("string")),
    ("attributeValue", Some("string")), ("number", Some("literal")), ("integer", Some("number")), ("float", Some("number")),
    ("bool", Some("literal")), ("regexp", Some("literal")), ("escape", Some("literal")), ("color", Some("literal")),
    ("url", Some("literal")),
    ("keyword", None), ("self", Some("keyword")), ("null", Some("keyword")), ("atom", Some("keyword")), ("unit", Some("keyword")),
    ("modifier", Some("keyword")), ("operatorKeyword", Some("keyword")), ("controlKeyword", Some("keyword")),
    ("definitionKeyword", Some("keyword")), ("moduleKeyword", Some("keyword")),
    ("operator", None), ("derefOperator", Some("operator")), ("arithmeticOperator", Some("operator")),
    ("logicOperator", Some("operator")), ("bitwiseOperator", Some("operator")), ("compareOperator", Some("operator")),
    ("updateOperator", Some("operator")), ("definitionOperator", Some("operator")), ("typeOperator", Some("operator")),
    ("controlOperator", Some("operator")),
    ("punctuation", None), ("separator", Some("punctuation")), ("bracket", Some("punctuation")),
    ("angleBracket", Some("bracket")), ("squareBracket", Some("bracket")), ("paren", Some("bracket")), ("brace", Some("bracket")),
    ("content", None), ("heading", Some("content")), ("heading1", Some("heading")), ("heading2", Some("heading")),
    ("heading3", Some("heading")), ("heading4", Some("heading")), ("heading5", Some("heading")), ("heading6", Some("heading")),
    ("contentSeparator", Some("content")), ("list", Some("content")), ("quote", Some("content")), ("emphasis", Some("content")),
    ("strong", Some("content")), ("link", Some("content")), ("monospace", Some("content")), ("strikethrough", Some("content")),
    ("inserted", None), ("deleted", None), ("changed", None), ("invalid", None),
    ("meta", None), ("documentMeta", Some("meta")), ("annotation", Some("meta")), ("processingInstruction", Some("meta")),
];

/// The modifiers, in @lezer/highlight's order (their ids sort modifier sets).
pub const MODIFIERS: &[&str] = &["definition", "constant", "function", "standard", "local", "special"];

/// A highlighting tag (an id into the shared registry).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tag(pub u32);

struct TagData {
    name: String,
    set: Vec<u32>,
    base: Option<u32>,
    modified: Vec<usize>,
}

struct Registry {
    tags: Vec<TagData>,
    /// per modifier: the modified tags made with it (`Modifier.instances`)
    instances: Vec<Vec<u32>>,
}

impl Registry {
    fn new() -> Self {
        let mut r = Registry { tags: vec![], instances: vec![vec![]; MODIFIERS.len()] };
        for (name, parent) in STANDARD_TAGS {
            let id = r.tags.len() as u32;
            let mut set = vec![id];
            if let Some(p) = parent {
                let pid = r.find(p).expect("parent defined first");
                set.extend(r.tags[pid as usize].set.clone());
            }
            r.tags.push(TagData { name: (*name).to_string(), set, base: None, modified: vec![] });
        }
        r
    }
    fn find(&self, name: &str) -> Option<u32> {
        self.tags.iter().position(|t| t.base.is_none() && t.name == name).map(|i| i as u32)
    }
    /// `Modifier.get(base, mods)`
    fn get(&mut self, base: u32, mods: &[usize]) -> u32 {
        if mods.is_empty() {
            return base;
        }
        if let Some(t) = self.instances[mods[0]].iter().copied().find(|t| {
            let d = &self.tags[*t as usize];
            d.base == Some(base) && d.modified == mods
        }) {
            return t;
        }
        let id = self.tags.len() as u32;
        let name = self.tags[base as usize].name.clone();
        self.tags.push(TagData { name, set: vec![], base: Some(base), modified: mods.to_vec() });
        for m in mods {
            self.instances[*m].push(id);
        }
        let configs = power_set(mods);
        let parents: Vec<u32> = self.tags[base as usize].set.clone();
        let mut set = vec![];
        for parent in parents {
            if !self.tags[parent as usize].modified.is_empty() {
                continue;
            }
            for config in &configs {
                set.push(self.get(parent, config));
            }
        }
        self.tags[id as usize].set = set;
        id
    }
}

/// `powerSet`: every subset, larger subsets first, otherwise in build order (a stable sort, as in JavaScript).
fn power_set(items: &[usize]) -> Vec<Vec<usize>> {
    let mut sets: Vec<Vec<usize>> = vec![vec![]];
    for item in items {
        let e = sets.len();
        for j in 0..e {
            let mut s = sets[j].clone();
            s.push(*item);
            sets.push(s);
        }
    }
    sets.sort_by_key(|s| std::cmp::Reverse(s.len()));
    sets
}

fn registry() -> &'static Mutex<Registry> {
    static R: OnceLock<Mutex<Registry>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(Registry::new()))
}

/// A standard tag by name (`tags.string`), or None.
pub fn tag(name: &str) -> Option<Tag> {
    registry().lock().unwrap().find(name).map(Tag)
}

/// A standard tag by name; panics on a name @lezer/highlight does not have (for tables written in code).
pub fn t(name: &str) -> Tag {
    tag(name).unwrap_or_else(|| panic!("no tag {name}"))
}

/// A modified tag (`tags.definition(tags.variableName)`). Applying a modifier twice gives the same tag, and the
/// order modifiers are applied in does not matter.
pub fn modify(modifier: &str, tag: Tag) -> Tag {
    let m = MODIFIERS.iter().position(|x| *x == modifier).unwrap_or_else(|| panic!("no modifier {modifier}"));
    let mut r = registry().lock().unwrap();
    let d = &r.tags[tag.0 as usize];
    if d.modified.contains(&m) {
        return tag;
    }
    let base = d.base.unwrap_or(tag.0);
    let mut mods = d.modified.clone();
    mods.push(m);
    mods.sort();
    Tag(r.get(base, &mods))
}

impl Tag {
    /// `tag.toString()`: `definition(variableName)`
    pub fn name(self) -> String {
        let r = registry().lock().unwrap();
        let d = &r.tags[self.0 as usize];
        let mut name = d.name.clone();
        for m in &d.modified {
            name = format!("{}({name})", MODIFIERS[*m]);
        }
        name
    }
    /// `tag.set`: this tag and its parents, most specific first
    pub fn set(self) -> Vec<Tag> {
        registry().lock().unwrap().tags[self.0 as usize].set.iter().map(|i| Tag(*i)).collect()
    }
}

/// The style a highlight spec gives (the CSS properties material-code's specs use).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextStyle {
    pub color: Option<Rgba>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
}

impl TextStyle {
    /// Later properties win, as the later of two classes on one token does.
    pub fn merge(&mut self, o: &TextStyle) {
        if o.color.is_some() {
            self.color = o.color;
        }
        self.bold |= o.bold;
        self.italic |= o.italic;
        if o.underline || o.strikethrough {
            self.underline = o.underline;
            self.strikethrough = o.strikethrough;
        }
    }
    /// The stories' spelling: `color=rgba(..) fontWeight=bold fontStyle=italic textDecoration=underline` or `plain`.
    pub fn describe(&self) -> String {
        let mut p = vec![];
        if let Some(c) = self.color {
            p.push(format!("color={c}"));
        }
        if self.bold {
            p.push("fontWeight=bold".into());
        }
        if self.italic {
            p.push("fontStyle=italic".into());
        }
        match (self.underline, self.strikethrough) {
            (true, true) => p.push("textDecoration=underline line-through".into()),
            (true, false) => p.push("textDecoration=underline".into()),
            (false, true) => p.push("textDecoration=line-through".into()),
            _ => {}
        }
        if p.is_empty() { "plain".into() } else { p.join(" ") }
    }
}

/// One entry of `HighlightStyle.define([...])`: a tag or tags and CSS properties.
#[derive(Clone, Debug)]
pub struct TagSpec {
    pub tags: Vec<Tag>,
    pub props: Vec<(String, String)>,
}

impl TagSpec {
    pub fn new(tags: Vec<Tag>, props: &[(&str, &str)]) -> Self {
        TagSpec { tags, props: props.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() }
    }
    fn style(&self) -> TextStyle {
        let mut s = TextStyle::default();
        for (k, v) in &self.props {
            match k.as_str() {
                "color" => s.color = parse_color(v),
                "fontWeight" => s.bold = v == "bold" || v.parse::<u32>().map(|w| w >= 600).unwrap_or(false),
                "fontStyle" => s.italic = v == "italic",
                "textDecoration" => {
                    s.underline = v.contains("underline");
                    s.strikethrough = v.contains("line-through");
                }
                _ => {}
            }
        }
        s
    }
}

/// `HighlightStyle.define(specs)`: one class per spec; a tag's class is the last spec naming it.
#[derive(Clone, Debug, Default)]
pub struct HighlightStyle {
    classes: Vec<TextStyle>,
    map: std::collections::HashMap<u32, usize>,
}

impl HighlightStyle {
    /// The number of classes (specs).
    pub fn len(&self) -> usize {
        self.classes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.classes.is_empty()
    }
    pub fn define(specs: &[TagSpec]) -> Self {
        let mut h = HighlightStyle::default();
        for spec in specs {
            let class = h.classes.len();
            h.classes.push(spec.style());
            for t in &spec.tags {
                h.map.insert(t.0, class);
            }
        }
        h
    }
    /// `style(tags)`: per tag, the first tag in its set with a class; None when no tag has one.
    pub fn classes_for(&self, tags: &[Tag]) -> Vec<usize> {
        let mut out = vec![];
        for t in tags {
            for sub in t.set() {
                if let Some(c) = self.map.get(&sub.0) {
                    out.push(*c);
                    break;
                }
            }
        }
        out
    }
    /// The merged style of a token with these tags, or None when unstyled (highlightTree emits no span then).
    pub fn style(&self, tags: &[Tag]) -> Option<TextStyle> {
        self.style_of_classes(&self.classes_for(tags))
    }
    /// The merged style of a highlighted range's classes (spec indices), in the order given.
    pub fn style_of_classes(&self, classes: &[usize]) -> Option<TextStyle> {
        if classes.is_empty() {
            return None;
        }
        let mut s = TextStyle::default();
        for c in classes {
            s.merge(&self.classes[*c]);
        }
        Some(s)
    }
}

/// Several highlighters (`highlightTags`): each one's classes, in order.
pub fn style_with(highlighters: &[HighlightStyle], tags: &[Tag]) -> Option<TextStyle> {
    let mut out: Option<TextStyle> = None;
    for h in highlighters {
        if let Some(s) = h.style(tags) {
            out.get_or_insert_with(TextStyle::default).merge(&s);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modifier_sets() {
        let dv = modify("definition", t("variableName"));
        assert_eq!(dv.name(), "definition(variableName)");
        assert_eq!(modify("definition", dv), dv);
        let a = modify("local", dv);
        let b = modify("definition", modify("local", t("variableName")));
        assert_eq!(a, b);
        let names: Vec<String> = a.set().iter().map(|t| t.name()).collect();
        assert_eq!(names[0], "local(definition(variableName))");
        assert_eq!(names.last().unwrap(), "name");
    }
}
