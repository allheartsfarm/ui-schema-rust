//! CodeMirror's languages, parsed the way CodeMirror parses them: a port of @lezer/lr's runtime (`lr`) running the
//! lezer grammars' own tables (`tables`, generated), their hand-written tokenizers (`tokens`), syntax trees and
//! `highlightTree` (`tree`), and @codemirror/lang-html's nesting of JavaScript and CSS (`parseMixed` as
//! `configureNesting(defaultNesting, defaultAttrs)` sets it up).

pub mod lr;
pub mod tables;
pub mod tokens;
pub mod tree;

use lr::Parser;
use std::rc::Rc;
use tables::html::terms as h;
use tree::{Mount, Tree};

/// A language as CodeMirror's language packages configure it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    /// `json()` (@codemirror/lang-json)
    Json,
    /// `javascript({jsx, typescript})` (@codemirror/lang-javascript)
    JavaScript { jsx: bool, typescript: bool },
    /// `css()` (@codemirror/lang-css)
    Css,
    /// `html()` (@codemirror/lang-html), with JavaScript in scripts and event attributes and CSS in styles
    Html,
}

impl Lang {
    pub fn name(self) -> &'static str {
        match self {
            Lang::Json => "json",
            Lang::JavaScript { jsx: false, typescript: false } => "javascript",
            Lang::JavaScript { jsx: true, typescript: false } => "jsx",
            Lang::JavaScript { jsx: false, typescript: true } => "typescript",
            Lang::JavaScript { .. } => "tsx",
            Lang::Css => "css",
            Lang::Html => "html",
        }
    }
    pub fn parser(self) -> Parser {
        match self {
            Lang::Json => Parser::new(&tables::json::TABLES, None, None),
            Lang::JavaScript { jsx, typescript } => {
                let d = match (jsx, typescript) {
                    (false, false) => None,
                    (true, false) => Some("jsx"),
                    (false, true) => Some("ts"),
                    (true, true) => Some("jsx ts"),
                };
                Parser::new(&tables::javascript::TABLES, None, d)
            }
            Lang::Css => Parser::new(&tables::css::TABLES, None, None),
            Lang::Html => Parser::new(&tables::html::TABLES, None, None),
        }
    }
    /// Parse a whole document (UTF-16 units) into its tree, inner languages mounted.
    pub fn parse(self, text: &[u16]) -> Tree {
        let input: Rc<[u16]> = Rc::from(text);
        let mut tree = self.parser().parse(input.clone(), vec![(0, text.len())]);
        if self == Lang::Html {
            nest_html(&mut tree, &input);
        }
        tree
    }
    pub fn parse_str(self, text: &str) -> Tree {
        let units: Vec<u16> = text.encode_utf16().collect();
        self.parse(&units)
    }
}

const EVENT_ATTRIBUTES: &[&str] = &[
    "beforeunload", "copy", "cut", "dragstart", "dragover", "dragleave", "dragenter", "dragend", "drag", "paste", "focus",
    "blur", "change", "click", "load", "mousedown", "mouseenter", "mouseleave", "mouseup", "keydown", "keyup", "resize",
    "scroll", "unload",
];

fn read(input: &[u16], from: usize, to: usize) -> String {
    String::from_utf16_lossy(&input[from..to])
}

/// `getAttrs(openTag, input)`: later duplicates win.
fn get_attrs(tree: &Tree, open: usize, input: &[u16]) -> Vec<(String, String)> {
    let mut attrs: Vec<(String, String)> = vec![];
    for att in tree.children_named(open, "Attribute") {
        let name = tree.child_named(att, "AttributeName");
        let value = tree.child_named(att, "AttributeValue").or_else(|| tree.child_named(att, "UnquotedAttributeValue"));
        if let Some(n) = name {
            let key = read(input, tree.nodes[n].from, tree.nodes[n].to);
            let val = match value {
                None => String::new(),
                Some(v) if tree.nodes[v].ty == h::AttributeValue => {
                    let (f, t) = (tree.nodes[v].from + 1, tree.nodes[v].to.saturating_sub(1));
                    if t > f { read(input, f, t) } else { String::new() }
                }
                Some(v) => read(input, tree.nodes[v].from, tree.nodes[v].to),
            };
            attrs.retain(|(k, _)| *k != key);
            attrs.push((key, val));
        }
    }
    attrs
}

fn attr<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
    attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
}

fn is_js_type(t: &str) -> bool {
    // /^(?:text|application)\/(?:x-)?(?:java|ecma)script$|^module$|^$/i
    let l = t.to_ascii_lowercase();
    if l.is_empty() || l == "module" {
        return true;
    }
    let rest = l.strip_prefix("text/").or_else(|| l.strip_prefix("application/"));
    match rest {
        Some(r) => {
            let r = r.strip_prefix("x-").unwrap_or(r);
            r == "javascript" || r == "ecmascript"
        }
        None => false,
    }
}

fn is_json_type(t: &str) -> bool {
    // /^(importmap|speculationrules|application\/(.+\+)?json)$/i
    let l = t.to_ascii_lowercase();
    if l == "importmap" || l == "speculationrules" || l == "application/json" {
        return true;
    }
    match l.strip_prefix("application/").and_then(|r| r.strip_suffix("+json")) {
        Some(mid) => !mid.is_empty(),
        None => false,
    }
}

fn is_css_type(t: &str) -> bool {
    // /^(text\/)?(x-)?(stylesheet|css)$/i
    let l = t.to_ascii_lowercase();
    let r = l.strip_prefix("text/").unwrap_or(&l);
    let r = r.strip_prefix("x-").unwrap_or(r);
    r == "stylesheet" || r == "css"
}

/// `defaultNesting` for a script: the first entry whose attribute test passes.
fn script_parser(attrs: &[(String, String)]) -> Option<Parser> {
    let ty = attr(attrs, "type");
    let lang = attr(attrs, "lang");
    if ty == Some("text/typescript") || lang == Some("ts") {
        return Some(Lang::JavaScript { jsx: false, typescript: true }.parser());
    }
    if ty == Some("text/babel") || ty == Some("text/jsx") {
        return Some(Lang::JavaScript { jsx: true, typescript: false }.parser());
    }
    if ty == Some("text/typescript-jsx") {
        return Some(Lang::JavaScript { jsx: true, typescript: true }.parser());
    }
    // attrs.type undefined: the regexp test of "undefined" fails
    if ty.map(is_json_type).unwrap_or(false) {
        return Some(Parser::new(&tables::javascript::TABLES, Some("SingleExpression"), None));
    }
    if ty.map(is_js_type).unwrap_or(true) {
        return Some(Lang::JavaScript { jsx: false, typescript: false }.parser());
    }
    None
}

fn style_parser(attrs: &[(String, String)]) -> Option<Parser> {
    let lang = attr(attrs, "lang");
    let ty = attr(attrs, "type");
    let lang_ok = lang.map(|l| l.is_empty() || l == "css").unwrap_or(true);
    let type_ok = ty.map(|t| t.is_empty() || is_css_type(t)).unwrap_or(true);
    if lang_ok && type_ok {
        Some(Lang::Css.parser())
    } else {
        None
    }
}

/// `configureNesting(defaultNesting, defaultAttrs)` run over a parsed HTML tree.
fn nest_html(tree: &mut Tree, input: &Rc<[u16]>) {
    let mut mounts: Vec<(usize, Mount)> = vec![];
    let mut stack = vec![0usize];
    while let Some(i) = stack.pop() {
        let ty = tree.nodes[i].ty;
        let mut nested: Option<(Parser, Option<(usize, usize)>)> = None;
        if ty == h::ScriptText || ty == h::StyleText || ty == h::TextareaText {
            let open = tree.nodes[i].parent.and_then(|p| tree.nodes[p].children.first().copied());
            let attrs = open.map(|o| get_attrs(tree, o, input)).unwrap_or_default();
            let p = if ty == h::ScriptText {
                script_parser(&attrs)
            } else if ty == h::StyleText {
                style_parser(&attrs)
            } else {
                None
            };
            nested = p.map(|p| (p, None));
        } else if ty == h::Attribute {
            if let Some(&name_node) = tree.nodes[i].children.first() {
                let name = read(input, tree.nodes[name_node].from, tree.nodes[name_node].to);
                let parser = if name == "style" {
                    Some(Parser::new(&tables::css::TABLES, Some("Styles"), None))
                } else if name.strip_prefix("on").map(|n| EVENT_ATTRIBUTES.contains(&n)).unwrap_or(false) {
                    Some(Lang::JavaScript { jsx: false, typescript: false }.parser())
                } else {
                    None
                };
                if let Some(p) = parser {
                    let value = *tree.nodes[i].children.last().unwrap();
                    if tree.nodes[value].ty == h::AttributeValue {
                        let from = tree.nodes[value].from + 1;
                        // @lezer/html reads `last.isError`, which syntax nodes do not have (it is `last.type.isError`),
                        // so the closing quote is always taken off, also when it is missing
                        let to = tree.nodes[value].to - 1;
                        if to > from {
                            nested = Some((p, Some((from, to))));
                        }
                    } else if tree.nodes[value].ty == h::UnquotedAttributeValue {
                        nested = Some((p, Some((tree.nodes[value].from, tree.nodes[value].to))));
                    }
                }
            }
        }
        match nested {
            Some((p, overlay)) => {
                let range = overlay.unwrap_or((tree.nodes[i].from, tree.nodes[i].to));
                let inner = p.parse(input.clone(), vec![range]);
                mounts.push((i, Mount { tree: inner, overlay: overlay.map(|r| vec![r]) }));
            }
            None => {
                for &c in tree.nodes[i].children.iter().rev() {
                    stack.push(c);
                }
            }
        }
    }
    for (i, m) in mounts {
        tree.nodes[i].mount = Some(Box::new(m));
    }
}
