//! The page's accessibility tree, as a browser builds it for a screen reader (HTML-AAM roles, ARIA states, the
//! accessible name computation): one node per element with a role, a name or focus, generic boxes left out with their
//! children kept, text runs as static text, hidden subtrees pruned. Shells hand it to the platform (page_egui writes it
//! into egui's AccessKit tree; a test reads it as rows)
#![allow(dead_code)]

use crate::adapters::page::{Kind, Page};
use crate::adapters::page_css::Tree;

/// one node of the tree: the element (None for a text run, which names its text node), its role (ARIA role words),
/// name, value, states, bounds on the page and children
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AxNode {
    pub node: usize,
    pub role: &'static str,
    pub name: String,
    pub value: Option<String>,
    pub level: Option<usize>,
    pub checked: Option<bool>,
    pub selected: Option<bool>,
    pub expanded: Option<bool>,
    pub disabled: bool,
    pub focusable: bool,
    pub focused: bool,
    pub bounds: [f64; 4],
    pub children: Vec<usize>,
}

const ROLES: &[&str] = &["alert", "alertdialog", "application", "article", "banner", "button", "cell", "checkbox", "columnheader", "combobox", "complementary",
    "contentinfo", "definition", "dialog", "directory", "document", "feed", "figure", "form", "grid", "gridcell", "group", "heading", "img", "link", "list",
    "listbox", "listitem", "log", "main", "marquee", "math", "menu", "menubar", "menuitem", "menuitemcheckbox", "menuitemradio", "meter", "navigation", "note",
    "option", "paragraph", "progressbar", "radio", "radiogroup", "region", "row", "rowgroup", "rowheader", "scrollbar", "search", "searchbox", "separator",
    "slider", "spinbutton", "status", "switch", "tab", "table", "tablist", "tabpanel", "term", "textbox", "timer", "toolbar", "tooltip", "tree", "treegrid",
    "treeitem", "generic"];
/// roles whose name comes from their content when nothing else names them (WAI-ARIA 1.2, 5.2.8.6)
const FROM_CONTENT: &[&str] = &["button", "cell", "checkbox", "columnheader", "gridcell", "heading", "link", "menuitem", "menuitemcheckbox", "menuitemradio",
    "option", "radio", "row", "rowheader", "switch", "tab", "tooltip", "treeitem"];

fn attr<'a>(pg: &'a Page, n: usize, k: &str) -> Option<&'a str> { pg.attr(n, k) }
fn tag(pg: &Page, n: usize) -> &str { pg.nodes[n].tag.as_str() }
fn input_type(pg: &Page, n: usize) -> String { attr(pg, n, "type").map(|t| t.trim().to_ascii_lowercase()).unwrap_or_else(|| "text".into()) }

/// the role an element has: its role attribute's first known word, else its tag's (HTML-AAM); None for presentation
pub fn role_of(pg: &Page, n: usize) -> Option<&'static str> {
    if let Some(r) = attr(pg, n, "role") {
        for w in r.split_ascii_whitespace() {
            let w = w.to_ascii_lowercase();
            if w == "presentation" || w == "none" { if focusable(pg, n) { break; } return None; }
            if let Some(k) = ROLES.iter().find(|k| **k == w) { return Some(k); }
        }
    }
    let t = tag(pg, n);
    Some(match t {
        "button" => "button",
        "a" | "area" if attr(pg, n, "href").is_some() => "link",
        "input" => match input_type(pg, n).as_str() {
            "button" | "submit" | "reset" | "image" => "button", "checkbox" => "checkbox", "radio" => "radio", "range" => "slider", "number" => "spinbutton",
            "search" => "searchbox", "hidden" => return None, _ => if attr(pg, n, "list").is_some() { "combobox" } else { "textbox" },
        },
        "textarea" => "textbox",
        "select" => if attr(pg, n, "multiple").is_some() || attr(pg, n, "size").and_then(|s| s.trim().parse::<u32>().ok()).is_some_and(|s| s > 1) { "listbox" } else { "combobox" },
        "option" => "option",
        "img" => if attr(pg, n, "alt") == Some("") { return None } else { "img" },
        "svg" => if attr(pg, n, "aria-label").is_some() || attr(pg, n, "aria-labelledby").is_some() { "img" } else { return None },
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => "heading",
        "ul" | "ol" | "menu" => "list", "li" => "listitem",
        "nav" => "navigation", "main" => "main", "aside" => "complementary", "article" => "article", "dialog" => "dialog",
        "header" if !inside(pg, n, &["article", "aside", "main", "nav", "section"]) => "banner",
        "footer" if !inside(pg, n, &["article", "aside", "main", "nav", "section"]) => "contentinfo",
        "section" if attr(pg, n, "aria-label").is_some() || attr(pg, n, "aria-labelledby").is_some() => "region",
        "form" if attr(pg, n, "aria-label").is_some() || attr(pg, n, "aria-labelledby").is_some() => "form",
        "table" => "table", "tr" => "row", "td" => "cell", "th" => "columnheader", "thead" | "tbody" | "tfoot" => "rowgroup",
        "fieldset" | "details" | "optgroup" => "group", "summary" => "button", "hr" => "separator", "progress" => "progressbar", "meter" => "meter",
        "p" => "paragraph", "figure" => "figure", "output" => "status",
        _ => return None,
    })
}
fn inside(pg: &Page, n: usize, tags: &[&str]) -> bool { let mut x = pg.nodes[n].parent; while let Some(a) = x { if pg.nodes[a].kind == Kind::Element && tags.contains(&tag(pg, a)) { return true; } x = pg.nodes[a].parent; } false }

/// whether the element takes focus: a control (not disabled), a link, a summary, or a tabindex
pub fn focusable(pg: &Page, n: usize) -> bool {
    if attr(pg, n, "tabindex").and_then(|t| t.trim().parse::<i64>().ok()).is_some() { return true; }
    if attr(pg, n, "contenteditable").is_some_and(|v| v != "false") { return true; }
    match tag(pg, n) {
        "button" | "select" | "textarea" => !Tree::state(pg, n, "disabled"),
        "input" => input_type(pg, n) != "hidden" && !Tree::state(pg, n, "disabled"),
        "a" | "area" => attr(pg, n, "href").is_some(),
        "summary" => true,
        _ => false,
    }
}
/// hidden from the tree: not rendered (display none, no style), visibility hidden, aria-hidden or the hidden attribute
fn hidden(pg: &Page, n: usize) -> bool {
    if pg.nodes[n].kind != Kind::Element { return false; }
    if attr(pg, n, "aria-hidden").is_some_and(|v| v.trim().eq_ignore_ascii_case("true")) { return true; }
    match pg.computed_now(n) { None => true, Some(c) => c.display == "none" || c.visibility != "visible" }
}

/// the text an element's content gives its name: its text runs and its descendants' names, hidden ones left out
fn content_text(pg: &Page, n: usize, depth: usize) -> String {
    let mut out = String::new();
    for ch in pg.flat_children(n) {
        match pg.nodes[ch].kind {
            Kind::Text => out.push_str(&pg.nodes[ch].text),
            Kind::Element if !hidden(pg, ch) => {
                let part = if depth < 32 { name_of(pg, ch, depth + 1, true) } else { String::new() };
                // a block's text stands apart from its neighbours'
                let block = pg.computed_now(ch).is_some_and(|c| !c.display.starts_with("inline"));
                if block && !out.is_empty() { out.push(' '); }
                out.push_str(&part);
                if block { out.push(' '); }
            }
            _ => {}
        }
    }
    out
}
fn squash(t: &str) -> String { t.split_whitespace().collect::<Vec<_>>().join(" ") }
fn by_id(pg: &Page, id: &str) -> Option<usize> { pg.query(0, &format!("#{}", css_escape(id)), true).ok().and_then(|l| l.first().copied()) }
fn css_escape(id: &str) -> String { id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_string() } else { format!("\\{:x} ", c as u32) }).collect() }

/// the accessible name (Accessible Name and Description Computation 1.2, the steps a page's widgets reach):
/// aria-labelledby, aria-label, a control's label, alt, then content for roles named by it (or inside such a name),
/// then title
pub fn name_of(pg: &Page, n: usize, depth: usize, in_content: bool) -> String {
    if depth == 0 { if let Some(ids) = attr(pg, n, "aria-labelledby") {
        let t: Vec<String> = ids.split_ascii_whitespace().filter_map(|id| by_id(pg, id)).map(|r| { let x = name_of(pg, r, 1, true); if x.is_empty() { squash(&pg.text_content(r)) } else { x } }).collect();
        let t = squash(&t.join(" ")); if !t.is_empty() { return t; }
    } }
    if let Some(l) = attr(pg, n, "aria-label") { let l = squash(l); if !l.is_empty() { return l; } }
    let t = tag(pg, n);
    if matches!(t, "input" | "select" | "textarea" | "meter" | "progress" | "output") {
        if in_content && depth > 0 { // a control inside a name gives its value
            return match t { "input" | "textarea" => pg.field_value(n), _ => String::new() };
        }
        let ty = if t == "input" { input_type(pg, n) } else { String::new() };
        if matches!(ty.as_str(), "button" | "submit" | "reset") {
            return attr(pg, n, "value").map(str::to_string).unwrap_or_else(|| match ty.as_str() { "submit" => "Submit".into(), "reset" => "Reset".into(), _ => String::new() });
        }
        if ty == "image" { if let Some(a) = attr(pg, n, "alt") { return squash(a); } }
        // label[for=id], then an enclosing label (its text without the control's own)
        let mut parts = vec![];
        if let Some(id) = attr(pg, n, "id") { if let Ok(ls) = pg.query(0, &format!("label[for=\"{}\"]", id.replace('"', "\\\"")), false) { for l in ls { parts.push(name_of(pg, l, 1, true)); } } }
        let mut x = pg.nodes[n].parent; while let Some(a) = x { if pg.nodes[a].kind == Kind::Element && tag(pg, a) == "label" && attr(pg, a, "for").is_none() { parts.push(squash(&content_text(pg, a, depth + 1))); break; } x = pg.nodes[a].parent; }
        let l = squash(&parts.join(" ")); if !l.is_empty() { return l; }
        if let Some(p) = attr(pg, n, "placeholder") { if attr(pg, n, "title").is_none() { return squash(p); } }
    }
    if matches!(t, "img" | "area") { if let Some(a) = attr(pg, n, "alt") { return squash(a); } }
    if t == "fieldset" { if let Some(lg) = pg.flat_children(n).into_iter().find(|c| pg.nodes[*c].kind == Kind::Element && tag(pg, *c) == "legend") { return squash(&content_text(pg, lg, depth + 1)); } }
    if t == "table" { if let Some(cp) = pg.flat_children(n).into_iter().find(|c| pg.nodes[*c].kind == Kind::Element && tag(pg, *c) == "caption") { return squash(&content_text(pg, cp, depth + 1)); } }
    let role = role_of(pg, n);
    if in_content || role.is_some_and(|r| FROM_CONTENT.contains(&r)) || matches!(t, "label" | "legend" | "caption") {
        let c = squash(&content_text(pg, n, depth));
        if !c.is_empty() { return c; }
    }
    attr(pg, n, "title").map(squash).unwrap_or_default()
}

/// the page's accessibility tree: index 0 is the document, the rest in tree order
pub fn tree(pg: &Page) -> Vec<AxNode> {
    let mut out = vec![AxNode { node: pg.document(), role: "document", name: String::new(), ..Default::default() }];
    let Some(root) = pg.document_element() else { return out };
    let focus = pg.holder("focus");
    walk(pg, root, 0, &mut out, focus, false);
    if let Some(t) = pg.query(0, "title", true).ok().and_then(|l| l.first().copied()) { out[0].name = squash(&pg.text_content(t)); }
    out
}
fn walk(pg: &Page, n: usize, parent: usize, out: &mut Vec<AxNode>, focus: Option<usize>, named_by_content: bool) {
    match pg.nodes[n].kind {
        Kind::Text => {
            // text runs show as static text, unless they are already their node's name
            if named_by_content { return; }
            let t = squash(&pg.nodes[n].text);
            if t.is_empty() { return; }
            let bounds = pg.nodes[n].parent.and_then(|p| pg.boxes_now(p)).map(|b| b.border).unwrap_or_default();
            let i = out.len(); out.push(AxNode { node: n, role: "StaticText", name: t, bounds, ..Default::default() }); out[parent].children.push(i);
        }
        Kind::Element => {
            if hidden(pg, n) || matches!(tag(pg, n), "script" | "style" | "template" | "head" | "title" | "meta" | "link") { return; }
            let role = role_of(pg, n);
            let foc = focusable(pg, n);
            let label = attr(pg, n, "aria-label").is_some() || attr(pg, n, "aria-labelledby").is_some();
            let mut at = parent;
            let mut content_named = named_by_content;
            if role.is_some() || foc || label {
                let role = role.unwrap_or("generic");
                let name = name_of(pg, n, 0, false);
                let i = out.len();
                let num = |k: &str| attr(pg, n, k).and_then(|v| v.trim().parse::<usize>().ok());
                let tri = |k: &str| attr(pg, n, k).and_then(|v| match v.trim() { "true" => Some(true), "false" => Some(false), _ => None });
                let t = tag(pg, n);
                let level = if role == "heading" { num("aria-level").or_else(|| t.strip_prefix('h').and_then(|d| d.parse().ok())) } else { num("aria-level") };
                let checked = if matches!(t, "input") && matches!(input_type(pg, n).as_str(), "checkbox" | "radio") { Some(pg.field_checked(n)) } else { tri("aria-checked") };
                let selected = if t == "option" { Some(Tree::state(pg, n, "checked") || attr(pg, n, "selected").is_some()) } else { tri("aria-selected") };
                let expanded = if t == "details" { Some(attr(pg, n, "open").is_some()) } else if t == "summary" { pg.nodes[n].parent.map(|d| attr(pg, d, "open").is_some()) } else { tri("aria-expanded") };
                let value = match role { "textbox" | "searchbox" | "combobox" | "spinbutton" if matches!(t, "input" | "textarea") => Some(pg.field_value(n)), "slider" | "spinbutton" | "progressbar" | "meter" | "scrollbar" => attr(pg, n, "aria-valuetext").or(attr(pg, n, "aria-valuenow")).or(attr(pg, n, "value")).map(str::to_string), _ => None };
                let disabled = Tree::state(pg, n, "disabled") || tri("aria-disabled") == Some(true);
                let bounds = pg.boxes_now(n).map(|b| b.border).unwrap_or_default();
                // the content that named the node is not repeated under it as text (a browser keeps it; screen readers
                // read the name), except in a document's prose roles
                content_named = FROM_CONTENT.contains(&role) && !label;
                out.push(AxNode { node: n, role, name, value, level, checked, selected, expanded, disabled, focusable: foc, focused: focus == Some(n), bounds, children: vec![] });
                out[parent].children.push(i);
                at = i;
            }
            // a text control's text is its value, not children
            if matches!(tag(pg, n), "input" | "textarea" | "select") && tag(pg, n) != "select" { return; }
            for ch in pg.flat_children(n) { walk(pg, ch, at, out, focus, content_named); }
        }
        _ => {}
    }
}

/// the tree of page p as rows a host reads (page:ax)
pub fn rows(p: usize) -> crate::rt::V {
    use crate::rt::{arr, n, obj, s, V};
    crate::adapters::page_dom::layout(p);
    let t = crate::adapters::page_dom::with_page(p, |pg| tree(pg));
    let mut out = vec![];
    fn go(t: &[AxNode], i: usize, d: usize, out: &mut Vec<V>) {
        let x = &t[i];
        let mut f: Vec<(&str, V)> = vec![("role", s(x.role)), ("name", s(&x.name)), ("depth", n(d as f64))];
        if let Some(v) = &x.value { f.push(("value", s(v))); }
        if let Some(l) = x.level { f.push(("level", n(l as f64))); }
        if let Some(c) = x.checked { f.push(("checked", V::Bool(c))); }
        if let Some(c) = x.selected { f.push(("selected", V::Bool(c))); }
        if let Some(c) = x.expanded { f.push(("expanded", V::Bool(c))); }
        if x.disabled { f.push(("disabled", V::Bool(true))); }
        if x.focused { f.push(("focused", V::Bool(true))); }
        out.push(obj(f));
        for &k in &x.children { go(t, k, d + 1, out); }
    }
    go(&t, 0, 0, &mut out);
    arr(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::page::{Page, PlainFonts};
    fn page(html: &str) -> Page {
        let mut p = Page::new(400.0, 300.0);
        let body = p.body().unwrap();
        for x in p.parse_fragment(html, false) { p.append(body, x); }
        p.layout(&PlainFonts);
        p
    }
    fn rows(p: &Page) -> Vec<String> {
        let t = tree(p);
        let mut out = vec![];
        fn go(t: &[AxNode], i: usize, d: usize, out: &mut Vec<String>) {
            let x = &t[i];
            let mut s = format!("{}{} \"{}\"", "  ".repeat(d), x.role, x.name);
            if let Some(v) = &x.value { s += &format!(" value={v}"); }
            if let Some(c) = x.checked { s += &format!(" checked={c}"); }
            if let Some(c) = x.selected { s += &format!(" selected={c}"); }
            if let Some(l) = x.level { s += &format!(" level={l}"); }
            if x.disabled { s += " disabled"; }
            out.push(s);
            for &k in &x.children { go(t, k, d + 1, out); }
        }
        go(&t, 0, 0, &mut out);
        out
    }

    /// roles, names and states as a browser gives them: tabs named by their text, a control by its label, hidden
    /// parts and generic boxes left out, text runs as static text
    #[test]
    fn the_tree_has_roles_names_and_states_as_a_browser_gives_them() {
        let p = page(r#"<div role="tablist" aria-label="Panels"><div class="tab"><div role="tab" aria-selected="true" tabindex="0"><span>One</span><span class="x" aria-hidden="true">×</span></div></div><div role="tab" aria-selected="false">Two</div></div>
<h2>Title</h2><label for="f">Name</label><input id="f" value="Ann"><label><input type="checkbox" checked> Keep</label><div style="display:none"><button>Gone</button></div><button disabled>Save</button><p>Some <b>bold</b> text</p>"#);
        assert_eq!(rows(&p), vec![
            "document \"\"",
            "  tablist \"Panels\"",
            "    tab \"One\" selected=true",
            "    tab \"Two\" selected=false",
            "  heading \"Title\" level=2",
            "  StaticText \"Name\"",
            "  textbox \"Name\" value=Ann",
            "  checkbox \"Keep\" checked=true",
            "  StaticText \"Keep\"",
            "  button \"Save\" disabled",
            "  paragraph \"\"",
            "    StaticText \"Some\"",
            "    StaticText \"bold\"",
            "    StaticText \"text\"",
        ]);
    }
}
