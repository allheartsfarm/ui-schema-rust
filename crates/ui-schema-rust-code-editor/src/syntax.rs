//! The syntax tree as @lezer/common's TreeNode walks it, for the commands that read it (indentation, bracket
//! matching, closeBrackets' string checks, language data at a position): anonymous nodes are transparent, a mounted
//! tree (HTML's scripts and styles) is entered as a child whose root belongs to the inner language, and resolve,
//! resolveInner, childAfter, childBefore, lastChild and enterUnfinishedNodesBefore follow lezer's side rules
//! (checkSide). Overlay mounts (event and style attributes) are not entered here.
//!
//! @node package-translation.bpmn pt_ports

use crate::lezer::lr::NodeTypeData;
use crate::lezer::tree::Tree;
use crate::lezer::Lang;

pub struct SNode {
    pub ty: &'static NodeTypeData,
    pub from: usize,
    pub to: usize,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub lang: Lang,
}

/// A parsed document, flattened for walking. Node 0 is the top.
pub struct Syntax {
    pub nodes: Vec<SNode>,
}

fn lang_of(top: &str, outer: Lang) -> Lang {
    match top {
        "JsonText" => Lang::Json,
        "Script" | "SingleExpression" => match outer {
            Lang::JavaScript { .. } => outer,
            _ => Lang::JavaScript { jsx: false, typescript: false },
        },
        "StyleSheet" | "Styles" => Lang::Css,
        "Document" => Lang::Html,
        _ => outer,
    }
}

impl Syntax {
    pub fn parse(lang: Lang, text: &str) -> Syntax {
        let tree = lang.parse_str(text);
        let mut s = Syntax { nodes: vec![] };
        s.add(&tree, 0, None, lang);
        s
    }
    fn add(&mut self, tree: &Tree, i: usize, parent: Option<usize>, lang: Lang) -> usize {
        let n = &tree.nodes[i];
        let lang = if parent.is_none() || n.parent.is_none() { lang_of(tree.name(i), lang) } else { lang };
        let id = self.nodes.len();
        self.nodes.push(SNode { ty: tree.ty(i), from: n.from, to: n.to, parent, children: vec![], lang });
        if let Some(m) = n.mount.as_ref().filter(|m| m.overlay.is_none()) {
            let c = self.add(&m.tree, 0, Some(id), lang);
            self.nodes[id].children.push(c);
            return id;
        }
        let mut kids = vec![];
        self.lift(tree, i, id, lang, &mut kids);
        self.nodes[id].children = kids;
        id
    }
    fn lift(&mut self, tree: &Tree, i: usize, id: usize, lang: Lang, out: &mut Vec<usize>) {
        for &k in &tree.nodes[i].children {
            if tree.ty(k).anonymous && tree.nodes[k].mount.is_none() {
                self.lift(tree, k, id, lang, out);
            } else {
                out.push(self.add(tree, k, Some(id), lang));
            }
        }
    }

    pub fn name(&self, n: usize) -> &'static str {
        self.nodes[n].ty.name
    }
    /// `type.is(name)`: the name or one of its groups
    pub fn is(&self, n: usize, name: &str) -> bool {
        let t = self.nodes[n].ty;
        t.name == name || t.group.contains(&name)
    }
    pub fn first_child(&self, n: usize) -> Option<usize> {
        self.nodes[n].children.first().copied()
    }
    pub fn last_child(&self, n: usize) -> Option<usize> {
        self.nodes[n].children.last().copied()
    }
    pub fn prev_sibling(&self, n: usize) -> Option<usize> {
        let p = self.nodes[n].parent?;
        let k = self.nodes[p].children.iter().position(|&c| c == n)?;
        k.checked_sub(1).map(|j| self.nodes[p].children[j])
    }
    fn check(side: i8, pos: usize, from: usize, to: usize) -> bool {
        match side {
            -2 => from < pos,
            -1 => to >= pos && from < pos,
            0 => from < pos && to > pos,
            1 => from <= pos && to > pos,
            2 => to > pos,
            _ => true,
        }
    }
    /// `enter(pos, side)`: the first child (or the last, for sides below 0 when walking back) that holds pos
    fn enter(&self, n: usize, pos: usize, side: i8) -> Option<usize> {
        let kids = &self.nodes[n].children;
        if side < -1 {
            kids.iter().rev().copied().find(|&c| Self::check(side, pos, self.nodes[c].from, self.nodes[c].to))
        } else {
            kids.iter().copied().find(|&c| Self::check(side, pos, self.nodes[c].from, self.nodes[c].to))
        }
    }
    pub fn child_after(&self, n: usize, pos: usize) -> Option<usize> {
        self.enter(n, pos, 2)
    }
    pub fn child_before(&self, n: usize, pos: usize) -> Option<usize> {
        self.enter(n, pos, -2)
    }
    /// resolveNode from n: up to a node that holds pos, then down into the innermost
    pub fn resolve_from(&self, mut n: usize, pos: usize, side: i8) -> usize {
        loop {
            let (f, t) = (self.nodes[n].from, self.nodes[n].to);
            let out = f == t || (if side < 1 { f >= pos } else { f > pos }) || (if side > -1 { t <= pos } else { t < pos });
            if !out {
                break;
            }
            match self.nodes[n].parent {
                Some(p) => n = p,
                None => return n,
            }
        }
        while let Some(c) = self.enter(n, pos, side) {
            n = c;
        }
        n
    }
    /// `tree.resolveInner(pos, side)`
    pub fn resolve_inner(&self, pos: usize, side: i8) -> usize {
        self.resolve_from(0, pos, side)
    }
    /// `node.enterUnfinishedNodesBefore(pos)`
    pub fn enter_unfinished_nodes_before(&self, n: usize, pos: usize) -> usize {
        let mut node = n;
        let mut child = self.child_before(n, pos);
        while let Some(c) = child {
            let Some(last) = self.last_child(c) else { break };
            if self.nodes[last].to != self.nodes[c].to {
                break;
            }
            if self.nodes[last].ty.error && self.nodes[last].from == self.nodes[last].to {
                node = c;
                child = self.prev_sibling(last);
            } else {
                child = Some(last);
            }
        }
        node
    }
    /// The innermost language at pos (languageDataAt's language)
    pub fn lang_at(&self, pos: usize, side: i8) -> Lang {
        self.nodes[self.resolve_inner(pos, side)].lang
    }
    pub fn is_parent(&self, parent: usize, of: usize) -> bool {
        let mut cur = Some(of);
        while let Some(c) = cur {
            if c == parent {
                return true;
            }
            cur = self.nodes[c].parent;
        }
        false
    }
}
