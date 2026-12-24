//! Syntax trees (named nodes only, as @lezer/common's cursors show them), mounted inner trees (`parseMixed`), and
//! @lezer/highlight's `highlightTree` over them: per node the first highlight rule whose parent path matches, class
//! inheritance for `/...` rules, `!` rules stopping descent, inner trees highlighted on their own (mounted whole, or
//! over overlay ranges).

use super::lr::{NodeTypeData, Rule};
use crate::highlight::{modify, t, Tag};

pub struct Node {
    pub ty: u32,
    pub from: usize,
    pub to: usize,
    pub children: Vec<usize>,
    pub parent: Option<usize>,
    pub mount: Option<Box<Mount>>,
}

/// An inner tree mounted on a node: replacing its children, or (overlay) covering only the given ranges.
pub struct Mount {
    pub tree: Tree,
    pub overlay: Option<Vec<(usize, usize)>>,
}

pub struct Tree {
    pub nodes: Vec<Node>,
    pub types: &'static [NodeTypeData],
}

impl Tree {
    pub fn link_parents(&mut self) {
        for i in 0..self.nodes.len() {
            for k in self.nodes[i].children.clone() {
                self.nodes[k].parent = Some(i);
            }
        }
    }
    pub fn name(&self, i: usize) -> &'static str {
        self.types[self.nodes[i].ty as usize].name
    }
    pub fn ty(&self, i: usize) -> &'static NodeTypeData {
        &self.types[self.nodes[i].ty as usize]
    }
    pub fn len(&self) -> usize {
        self.nodes[0].to - self.nodes[0].from
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// `Name(Child,Child)` with positions, mounted trees left out (as `IterMode.IgnoreMounts` walks).
    pub fn dump(&self) -> String {
        let mut out = String::new();
        self.dump_node(0, &mut out);
        out
    }
    fn dump_node(&self, i: usize, out: &mut String) {
        let n = &self.nodes[i];
        out.push_str(&format!("{}[{},{}]", self.name(i), n.from, n.to));
        if !n.children.is_empty() {
            out.push('(');
            for (k, c) in n.children.iter().enumerate() {
                if k > 0 {
                    out.push(',');
                }
                self.dump_node(*c, out);
            }
            out.push(')');
        }
    }
    /// Named children of a node with the given type name.
    pub fn children_named(&self, i: usize, name: &str) -> Vec<usize> {
        self.nodes[i].children.iter().copied().filter(|c| self.name(*c) == name).collect()
    }
    pub fn child_named(&self, i: usize, name: &str) -> Option<usize> {
        self.nodes[i].children.iter().copied().find(|c| self.name(*c) == name)
    }
}

/// A tag written as `@lezer/highlight` prints it (`definition(variableName)`).
pub fn parse_tag(s: &str) -> Tag {
    match s.find('(') {
        None => t(s),
        Some(i) => modify(&s[..i], parse_tag(&s[i + 1..s.len() - 1])),
    }
}

fn rule_tags(rule: &Rule) -> Vec<Tag> {
    rule.tags.iter().map(|s| parse_tag(s)).collect()
}

/// A highlighter: tags to class ids (a `HighlightStyle`'s spec indices). Empty for none.
pub trait Highlighter {
    fn classes(&self, tags: &[Tag]) -> Vec<usize>;
}

impl Highlighter for crate::highlight::HighlightStyle {
    fn classes(&self, tags: &[Tag]) -> Vec<usize> {
        self.classes_for(tags)
    }
}

/// A highlighted range: UTF-16 positions and its classes in the order CodeMirror writes them.
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub from: usize,
    pub to: usize,
    pub classes: Vec<usize>,
}

struct Builder<'a> {
    at: usize,
    class: Vec<usize>,
    spans: Vec<Span>,
    hl: &'a dyn Highlighter,
}

impl Builder<'_> {
    fn start_span(&mut self, at: usize, cls: &[usize]) {
        if cls != self.class.as_slice() {
            self.flush(at);
            if at > self.at {
                self.at = at;
            }
            self.class = cls.to_vec();
        }
    }
    fn flush(&mut self, to: usize) {
        if to > self.at && !self.class.is_empty() {
            self.spans.push(Span { from: self.at, to, classes: self.class.clone() });
        }
    }
}

fn get_rule<'r>(tree: &Tree, i: usize, path: &[&str]) -> Option<&'r Rule> {
    let rules: &'r [Rule] = tree.ty(i).rules;
    rules.iter().find(|r| match r.context {
        None => true,
        Some(ctx) => {
            // matchNodeContext from the node's parent up ("" matches any name)
            let mut k = ctx.len() as i64 - 1;
            let mut p = path.len() as i64 - 1;
            while k >= 0 {
                if p < 0 {
                    return false;
                }
                let want = ctx[k as usize];
                if !want.is_empty() && want != path[p as usize] {
                    return false;
                }
                k -= 1;
                p -= 1;
            }
            true
        }
    })
}

/// `highlightTree(tree, highlighter, putStyle, from, to)`.
pub fn highlight_tree(tree: &Tree, hl: &dyn Highlighter, from: usize, to: usize) -> Vec<Span> {
    let mut b = Builder { at: from, class: vec![], spans: vec![], hl };
    let mut path = vec![];
    highlight_range(&mut b, tree, 0, from, to, &[], &mut path);
    b.flush(to);
    b.spans
}

fn highlight_range(b: &mut Builder, tree: &Tree, i: usize, from: usize, to: usize, inherited: &[usize], path: &mut Vec<&'static str>) {
    let (start, end) = (tree.nodes[i].from, tree.nodes[i].to);
    if start >= to || end <= from {
        return;
    }
    let mut inherited = inherited.to_vec();
    let mut cls = inherited.clone();
    let rule = get_rule(tree, i, path);
    let tag_cls = rule.map(|r| b.hl.classes(&rule_tags(r))).unwrap_or_default();
    if !tag_cls.is_empty() {
        cls.extend(tag_cls.iter().copied());
        if rule.map(|r| r.mode == 1).unwrap_or(false) {
            inherited.extend(tag_cls.iter().copied());
        }
    }
    b.start_span(from.max(start), &cls);
    if rule.map(|r| r.mode == 0).unwrap_or(false) {
        return;
    }
    path.push(tree.name(i));
    let node = &tree.nodes[i];
    match &node.mount {
        Some(m) if m.overlay.is_some() => {
            let overlay = m.overlay.as_ref().unwrap();
            let kids = &node.children;
            let mut ci = 0usize;
            let has_child = !kids.is_empty();
            let mut pos = start;
            let mut k = 0;
            loop {
                let next = overlay.get(k).copied();
                let next_pos = next.map(|r| r.0).unwrap_or(end);
                let range_from = from.max(pos);
                let range_to = to.min(next_pos);
                if range_from < range_to && has_child {
                    while ci < kids.len() && tree.nodes[kids[ci]].from < range_to {
                        highlight_range(b, tree, kids[ci], range_from, range_to, &inherited, path);
                        b.start_span(range_to.min(tree.nodes[kids[ci]].to), &cls);
                        if tree.nodes[kids[ci]].to >= next_pos || ci + 1 >= kids.len() {
                            break;
                        }
                        ci += 1;
                    }
                }
                let Some(r) = next else { break };
                if next_pos > to {
                    break;
                }
                pos = r.1;
                if pos > from {
                    let mut inner_path = path.clone();
                    highlight_range(b, &m.tree, 0, from.max(r.0), to.min(pos), &[], &mut inner_path);
                    b.start_span(to.min(pos), &cls);
                }
                k += 1;
            }
        }
        Some(m) => {
            // a whole mount: the inner tree's top node is the only child, and inheritance stops
            let inner = &m.tree;
            if inner.nodes[0].to > from && inner.nodes[0].from < to {
                highlight_range(b, inner, 0, from, to, &[], path);
                b.start_span(to.min(inner.nodes[0].to), &cls);
            }
        }
        None => {
            for &c in &node.children {
                let (cf, ct) = (tree.nodes[c].from, tree.nodes[c].to);
                if ct <= from {
                    continue;
                }
                if cf >= to {
                    break;
                }
                highlight_range(b, tree, c, from, to, &inherited, path);
                b.start_span(to.min(ct), &cls);
            }
        }
    }
    path.pop();
}
