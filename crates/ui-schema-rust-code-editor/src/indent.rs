//! Indentation from the syntax tree: @codemirror/language 6.11.2's getIndentation (IndentContext with simulated
//! breaks and overridden lines, syntaxIndentation, indentStrategy, TreeIndentContext's baseIndent, bracketedAligned,
//! delimitedIndent, continuedIndent, flatIndent) and the indentNodeProp rules of @codemirror/lang-json 6.0.2,
//! lang-javascript 6.2.4, lang-css 6.3.1 and lang-html 6.4.9. The indent unit is CodeMirror's default (two spaces);
//! columns count tabs to the state's tab size.
//!
//! @node package-translation.bpmn pt_ports

use crate::lezer::Lang;
use crate::syntax::Syntax;
use crate::text::{byte_at16, len16};
use std::collections::HashMap;

pub const INDENT_UNIT: usize = 2;

/// `countColumn(text, tabSize, to)` over UTF-16 units
pub fn count_column(text: &str, tab_size: usize, to16: Option<usize>) -> usize {
    let mut n = 0;
    let mut at = 0;
    for c in text.chars() {
        if to16.map(|t| at >= t).unwrap_or(false) {
            break;
        }
        if c == '\t' {
            n += tab_size - n % tab_size;
        } else {
            n += 1;
        }
        at += c.len_utf16();
    }
    n
}

/// `indentString(state, cols)` for the default unit (spaces)
pub fn indent_string(cols: usize) -> String {
    " ".repeat(cols)
}

/// A line: (from, text) in UTF-16 positions
fn line_at(doc: &str, pos: usize) -> (usize, &str) {
    let b = byte_at16(doc, pos);
    let start = doc[..b].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let end = doc[b..].find('\n').map(|i| b + i).unwrap_or(doc.len());
    (len16(&doc[..start]), &doc[start..end])
}

fn slice16(s: &str, from: usize, to: usize) -> &str {
    let a = byte_at16(s, from.min(len16(s)));
    let b = byte_at16(s, to.min(len16(s)));
    &s[a..b.max(a)]
}

fn leading_space(s: &str) -> usize {
    len16(&s[..s.len() - s.trim_start().len()])
}

/// IndentContext's options
#[derive(Default)]
pub struct Options {
    pub simulate_break: Option<usize>,
    pub simulate_double_break: bool,
    pub override_indentation: Option<HashMap<usize, usize>>,
}

pub struct IndentContext<'a> {
    pub doc: &'a str,
    pub tab_size: usize,
    pub options: Options,
}

impl<'a> IndentContext<'a> {
    /// `lineAt(pos, bias)`, simulated breaks included
    pub fn line_at(&self, pos: usize, bias: i8) -> (usize, String) {
        let (from, text) = line_at(self.doc, pos);
        let to = from + len16(text);
        if let Some(sb) = self.options.simulate_break.filter(|&sb| sb >= from && sb <= to) {
            if self.options.simulate_double_break && sb == pos {
                return (pos, String::new());
            } else if if bias < 0 { sb < pos } else { sb <= pos } {
                return (sb, slice16(text, sb - from, usize::MAX).to_string());
            } else {
                return (from, slice16(text, 0, sb - from).to_string());
            }
        }
        (from, text.to_string())
    }
    pub fn text_after_pos(&self, pos: usize, bias: i8) -> String {
        if self.options.simulate_double_break && Some(pos) == self.options.simulate_break {
            return String::new();
        }
        let (from, text) = self.line_at(pos, bias);
        let n = len16(&text);
        slice16(&text, pos - from, n.min(pos + 100 - from)).to_string()
    }
    fn override_for(&self, from: usize) -> Option<usize> {
        self.options.override_indentation.as_ref().and_then(|m| m.get(&from).copied())
    }
    pub fn column(&self, pos: usize, bias: i8) -> usize {
        let (from, text) = self.line_at(pos, bias);
        let mut result = count_column(&text, self.tab_size, Some(pos - from));
        if let Some(o) = self.override_for(from) {
            let first = count_column(&text, self.tab_size, Some(leading_space(&text)));
            result = (result as isize + o as isize - first as isize).max(0) as usize;
        }
        result
    }
    pub fn line_indent(&self, pos: usize, bias: i8) -> usize {
        let (from, text) = self.line_at(pos, bias);
        if let Some(o) = self.override_for(from) {
            return o;
        }
        count_column(&text, self.tab_size, Some(leading_space(&text)))
    }
}

/// `getIndentation(context, pos)`: the column a line starting at pos should have, or None
pub fn get_indentation(cx: &IndentContext, syntax: &Syntax, pos: usize) -> Option<usize> {
    if syntax.nodes[0].to < pos {
        return None;
    }
    // syntaxIndentation: the stack at pos, with unfinished nodes before pos put on top
    let mut stack: Vec<usize> = vec![];
    let mut cur = Some(syntax.resolve_inner(pos, 0));
    while let Some(c) = cur {
        stack.push(c);
        cur = syntax.nodes[c].parent;
    }
    let inner0 = syntax.resolve_inner(pos, -1);
    let inner = syntax.enter_unfinished_nodes_before(syntax.resolve_from(inner0, pos, 0), pos);
    let top = stack[0];
    if inner != top {
        let mut add = vec![];
        let mut cur = Some(inner);
        while let Some(c) = cur {
            let (n, t) = (&syntax.nodes[c], &syntax.nodes[top]);
            if n.from < t.from || n.to > t.to || (n.from == t.from && std::ptr::eq(n.ty, t.ty)) {
                break;
            }
            add.push(c);
            cur = n.parent;
        }
        add.extend(stack);
        stack = add;
    }
    indent_for(cx, syntax, &stack, 0, pos)
}

fn indent_for(cx: &IndentContext, s: &Syntax, stack: &[usize], at: usize, pos: usize) -> Option<usize> {
    for i in at..stack.len() {
        let t = TreeCx { cx, s, stack, at: i, pos };
        if let Some(r) = strategy(&t) {
            return r;
        }
    }
    Some(0)
}

struct TreeCx<'a> {
    cx: &'a IndentContext<'a>,
    s: &'a Syntax,
    stack: &'a [usize],
    at: usize,
    pos: usize,
}

impl TreeCx<'_> {
    fn node(&self) -> usize {
        self.stack[self.at]
    }
    fn text_after(&self) -> String {
        self.cx.text_after_pos(self.pos, 1)
    }
    fn base_indent_for(&self, node: usize) -> usize {
        let (mut line_from, _) = line_at(self.cx.doc, self.s.nodes[node].from);
        loop {
            let mut at_break = self.s.resolve_from(node, line_from, 0);
            while let Some(p) = self.s.nodes[at_break].parent.filter(|&p| self.s.nodes[p].from == self.s.nodes[at_break].from) {
                at_break = p;
            }
            if self.s.is_parent(at_break, node) {
                break;
            }
            line_from = line_at(self.cx.doc, self.s.nodes[at_break].from).0;
        }
        self.cx.line_indent(line_from, 1)
    }
    fn base_indent(&self) -> usize {
        self.base_indent_for(self.node())
    }
    fn continue_(&self) -> Option<usize> {
        indent_for(self.cx, self.s, self.stack, self.at + 1, self.pos)
    }
}

/// `bracketedAligned`: (from, to) of the opening token when content follows it on its line
fn bracketed_aligned(t: &TreeCx) -> Option<(usize, usize)> {
    let s = t.s;
    let tree = t.node();
    let open = s.child_after(tree, s.nodes[tree].from)?;
    let last = s.last_child(tree);
    let (line_from, line_text) = line_at(t.cx.doc, s.nodes[open].from);
    let line_to = line_from + len16(line_text);
    let line_end = match t.cx.options.simulate_break {
        Some(sim) if sim > line_from => line_to.min(sim),
        _ => line_to,
    };
    let mut pos = s.nodes[open].to;
    loop {
        let next = s.child_after(tree, pos)?;
        if Some(next) == last {
            return None;
        }
        if !s.nodes[next].ty.skipped {
            if s.nodes[next].from >= line_end {
                return None;
            }
            let rest = slice16(line_text, s.nodes[open].to - line_from, usize::MAX);
            let space = rest.len() - rest.trim_start_matches(' ').len();
            return Some((s.nodes[open].from, s.nodes[open].to + space));
        }
        pos = s.nodes[next].to;
    }
}

fn delimited(t: &TreeCx, align: bool, units: usize, closing: Option<&str>, closed_at: Option<usize>) -> Option<usize> {
    let after = t.text_after();
    let space = leading_space(&after);
    let closed = closing.map(|c| slice16(&after, space, space + len16(c)) == c).unwrap_or(false) || closed_at == Some(t.pos + space);
    if align {
        if let Some((from, to)) = bracketed_aligned(t) {
            return Some(if closed { t.cx.column(from, 1) } else { t.cx.column(to, 1) });
        }
    }
    Some(t.base_indent() + if closed { 0 } else { INDENT_UNIT * units })
}

fn continued(t: &TreeCx, except: Option<&dyn Fn(&str) -> bool>) -> Option<usize> {
    let m = except.map(|f| f(&t.text_after())).unwrap_or(false);
    Some(t.base_indent() + if m { 0 } else { INDENT_UNIT })
}

/// `^\s*` followed by one of the words, then a word boundary
fn starts_word(after: &str, words: &[&str]) -> bool {
    let a = after.trim_start();
    words.iter().any(|w| a.starts_with(w) && !a[w.len()..].chars().next().map(|c| c.is_alphanumeric() || c == '_').unwrap_or(false))
}

/// The language's indentNodeProp rule for the node, if it has one: Some(result) (result None = "no indentation").
fn node_rule(t: &TreeCx) -> Option<Option<usize>> {
    let s = t.s;
    let n = t.node();
    let lang = s.nodes[n].lang;
    let is = |name: &str| s.is(n, name);
    let ta = || t.text_after();
    match lang {
        Lang::Json => {
            if is("Object") {
                return Some(continued(t, Some(&|a: &str| a.trim_start().starts_with('}'))));
            }
            if is("Array") {
                return Some(continued(t, Some(&|a: &str| a.trim_start().starts_with(']'))));
            }
        }
        Lang::Css => {
            if is("Declaration") {
                return Some(continued(t, None));
            }
        }
        Lang::JavaScript { .. } => {
            if is("IfStatement") {
                return Some(continued(t, Some(&|a: &str| a.trim_start().starts_with('{') || starts_word(a, &["else"]))));
            }
            if is("TryStatement") {
                return Some(continued(t, Some(&|a: &str| a.trim_start().starts_with('{') || starts_word(a, &["catch", "finally"]))));
            }
            if is("LabeledStatement") {
                return Some(Some(t.base_indent()));
            }
            if is("SwitchBody") {
                let after = ta();
                let closed = after.trim_start().starts_with('}');
                let is_case = starts_word(&after, &["case", "default"]);
                return Some(Some(t.base_indent() + if closed { 0 } else if is_case { 1 } else { 2 } * INDENT_UNIT));
            }
            if is("Block") {
                return Some(delimited(t, true, 1, Some("}"), None));
            }
            if is("ArrowFunction") {
                return Some(Some(t.base_indent() + INDENT_UNIT));
            }
            if is("TemplateString") || is("BlockComment") {
                return Some(None);
            }
            if is("Statement") || is("Property") {
                return Some(continued(t, Some(&|a: &str| a.trim_start().starts_with('{'))));
            }
            if is("JSXElement") {
                let closed = ta().trim_start().starts_with("</");
                return Some(Some(t.cx.line_indent(s.nodes[n].from, 1) + if closed { 0 } else { INDENT_UNIT }));
            }
            if is("JSXEscape") {
                // the rule's regexp (/\s*\}/) has no ^: any } after the position counts
                let closed = ta().contains('}');
                return Some(Some(t.cx.line_indent(s.nodes[n].from, 1) + if closed { 0 } else { INDENT_UNIT }));
            }
            if is("JSXOpenTag") || is("JSXSelfClosingTag") {
                return Some(Some(t.cx.column(s.nodes[n].from, 1) + INDENT_UNIT));
            }
        }
        Lang::Html => {
            if is("Element") {
                let after = ta();
                let sp = leading_space(&after);
                let close = slice16(&after, sp, sp + 2) == "</";
                let len = sp + if close { 2 } else { 0 };
                if s.nodes[n].to <= t.pos + len {
                    return Some(t.continue_());
                }
                return Some(Some(t.cx.line_indent(s.nodes[n].from, 1) + if close { 0 } else { INDENT_UNIT }));
            }
            if is("OpenTag") || is("CloseTag") || is("SelfClosingTag") {
                return Some(Some(t.cx.column(s.nodes[n].from, 1) + INDENT_UNIT));
            }
            if is("Document") {
                if t.pos + leading_space(&ta()) < s.nodes[n].to {
                    return Some(t.continue_());
                }
                let mut end_elt = None;
                let mut cur = n;
                while let Some(last) = s.last_child(cur).filter(|&l| s.name(l) == "Element" && s.nodes[l].to == s.nodes[cur].to) {
                    end_elt = Some(last);
                    cur = last;
                }
                if let Some(e) = end_elt {
                    let close = s.last_child(e);
                    if !close.map(|c| s.name(c) == "CloseTag" || s.name(c) == "SelfClosingTag").unwrap_or(false) {
                        return Some(Some(t.cx.line_indent(s.nodes[e].from, 1) + INDENT_UNIT));
                    }
                }
                return Some(None);
            }
        }
    }
    None
}

/// `indentStrategy(node)` applied: Some(result) when the node has a strategy
fn strategy(t: &TreeCx) -> Option<Option<usize>> {
    if let Some(r) = node_rule(t) {
        return Some(r);
    }
    let s = t.s;
    let n = t.node();
    if let Some(first) = s.first_child(n) {
        let close = s.nodes[first].ty.closed_by;
        if !close.is_empty() {
            let last = s.last_child(n);
            let closed = last.map(|l| close.contains(&s.name(l))).unwrap_or(false);
            let ignore_closed = Some(t.pos) == t.cx.options.simulate_break && t.cx.options.simulate_double_break;
            let closed_at = if closed && !ignore_closed { last.map(|l| s.nodes[l].from) } else { None };
            return Some(delimited(t, true, 1, None, closed_at));
        }
    }
    if s.nodes[n].parent.is_none() {
        return Some(Some(0));
    }
    None
}
