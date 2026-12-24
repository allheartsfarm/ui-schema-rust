//! @lezer/lr 1.4.2's runtime, ported: the GLR parse driver, parse stacks with shared output buffers, the token
//! cache, built-in token automata, local token groups, specializers, dialects, error recovery (insert, delete,
//! force-reduce, restart) and the buffer-to-tree step of @lezer/common's `Tree.build`. Grammar tables are data
//! (`tables/*.rs`, made by `adapters/gates/code-editor/lezer-tables.mjs`); hand-written tokenizers and context
//! trackers are in `tokens.rs`.
//!
//! Positions are UTF-16 code units, as in JavaScript. Not ported: incremental reuse of an earlier tree (every parse
//! is a whole parse, which gives the same tree), and `stopAt`.

use super::tokens::{self, Cx, Tracker};
use super::tree::{Node, Tree};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// ---- table types (filled in by the generated files) ----

pub struct Rule {
    pub tags: &'static [&'static str],
    /// 0 opaque (`!`), 1 inherit (`/...`), 2 normal
    pub mode: u8,
    pub context: Option<&'static [&'static str]>,
}

pub struct NodeTypeData {
    pub name: &'static str,
    pub anonymous: bool,
    pub error: bool,
    pub skipped: bool,
    pub top: bool,
    pub group: &'static [&'static str],
    pub opened_by: &'static [&'static str],
    pub closed_by: &'static [&'static str],
    pub rules: &'static [Rule],
}

pub struct Spec {
    pub term: u32,
    pub values: &'static [(&'static str, i32)],
}

pub enum Tokenizer {
    Group(u32),
    Local { data: &'static str, prec_offset: u32, else_token: Option<u32> },
    External { name: &'static str, contextual: bool, fallback: bool, extend: bool },
}

pub struct Tables {
    pub name: &'static str,
    pub states: &'static str,
    pub data: &'static str,
    pub goto: &'static str,
    pub token_data: &'static str,
    pub tokenizers: &'static [Tokenizer],
    pub top_rules: &'static [(&'static str, u32, u32)],
    pub dialects: &'static [(&'static str, u32)],
    pub dynamic_precedences: &'static [(u32, i32)],
    pub token_prec: u32,
    pub max_term: u32,
    pub min_repeat_term: u32,
    pub specializers: &'static [Spec],
    pub types: &'static [NodeTypeData],
}

// ---- constants (Action, StateFlag, ParseState, Seq, Recover, Rec, Lookahead) ----

const REDUCE_FLAG: u32 = 65536;
const VALUE_MASK: u32 = 65535;
const REDUCE_DEPTH_SHIFT: u32 = 19;
const REPEAT_FLAG: u32 = 131072;
const GOTO_FLAG: u32 = 131072;
const STAY_FLAG: u32 = 262144;
const FLAG_SKIPPED: u32 = 1;
const FLAG_ACCEPTING: u32 = 2;
const SLOT_FLAGS: usize = 0;
const SLOT_ACTIONS: usize = 1;
const SLOT_SKIP: usize = 2;
const SLOT_TOKENIZER_MASK: usize = 3;
const SLOT_DEFAULT_REDUCE: usize = 4;
const SLOT_FORCED_REDUCE: usize = 5;
const SEQ_END: u16 = 65535;
const SEQ_NEXT: u16 = 1;
const SEQ_OTHER: u16 = 2;
const TERM_ERR: u32 = 0;
const LOOKAHEAD_MARGIN: usize = 25;

/// The generated tables' encoding: lowercase hex of little-endian bytes.
fn hex_bytes(s: &str) -> Vec<u8> {
    fn nib(c: u8) -> u8 {
        match c {
            b'0'..=b'9' => c - b'0',
            _ => c - b'a' + 10,
        }
    }
    s.as_bytes().chunks(2).map(|p| (nib(p[0]) << 4) | nib(p[1])).collect()
}

fn u16s(s: &str) -> Vec<u16> {
    hex_bytes(s).chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect()
}

fn u32s(s: &str) -> Vec<u32> {
    hex_bytes(s).chunks(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}

fn pair(data: &[u16], off: usize) -> u32 {
    data[off] as u32 | ((data[off + 1] as u32) << 16)
}

/// The decoded tables of one grammar (shared by every configuration of it).
pub struct Decoded {
    pub t: &'static Tables,
    states: Vec<u32>,
    data: Vec<u16>,
    goto: Vec<u16>,
    token_data: Vec<u16>,
    locals: Vec<Option<Vec<u16>>>,
    spec_maps: Vec<(u32, HashMap<&'static str, i32>)>,
    dyn_prec: HashMap<u32, i32>,
}

impl Decoded {
    fn new(t: &'static Tables) -> Self {
        Decoded {
            t,
            states: u32s(t.states),
            data: u16s(t.data),
            goto: u16s(t.goto),
            token_data: u16s(t.token_data),
            locals: t
                .tokenizers
                .iter()
                .map(|tk| match tk {
                    Tokenizer::Local { data, .. } => Some(u16s(data)),
                    _ => None,
                })
                .collect(),
            spec_maps: t.specializers.iter().map(|s| (s.term, s.values.iter().copied().collect())).collect(),
            dyn_prec: t.dynamic_precedences.iter().copied().collect(),
        }
    }
}

/// A configured parser: tables, top rule, dialect.
#[derive(Clone)]
pub struct Parser {
    pub d: Rc<Decoded>,
    pub top: (u32, u32),
    disabled: Option<Rc<Vec<u8>>>,
    dialect_flags: Vec<bool>,
    pub tracker: Tracker,
}

fn decoded(t: &'static Tables) -> Rc<Decoded> {
    thread_local! {
        static CACHE: RefCell<Vec<(usize, Rc<Decoded>)>> = const { RefCell::new(vec![]) };
    }
    let key = t as *const Tables as usize;
    CACHE.with(|c| {
        if let Some((_, d)) = c.borrow().iter().find(|(k, _)| *k == key) {
            return d.clone();
        }
        let d = Rc::new(Decoded::new(t));
        c.borrow_mut().push((key, d.clone()));
        d
    })
}

impl Parser {
    /// `parser.configure({top, dialect})` on the grammar's tables.
    pub fn new(t: &'static Tables, top: Option<&str>, dialect: Option<&str>) -> Parser {
        let d = decoded(t);
        let top = match top {
            Some(name) => t.top_rules.iter().find(|r| r.0 == name).map(|r| (r.1, r.2)).expect("top rule"),
            None => (t.top_rules[0].1, t.top_rules[0].2),
        };
        let mut p = Parser { d, top, disabled: None, dialect_flags: vec![], tracker: tokens::tracker_for(t.name) };
        p.parse_dialect(dialect);
        p
    }

    fn parse_dialect(&mut self, dialect: Option<&str>) {
        let names: Vec<&str> = self.d.t.dialects.iter().map(|d| d.0).collect();
        let mut flags = vec![false; names.len()];
        if let Some(dia) = dialect {
            for part in dia.split(' ') {
                if let Some(i) = names.iter().position(|n| *n == part) {
                    flags[i] = true;
                }
            }
        }
        let mut disabled: Option<Vec<u8>> = None;
        for (i, f) in flags.iter().enumerate() {
            if !*f {
                let mut j = self.d.t.dialects[i].1 as usize;
                loop {
                    let id = self.d.data[j];
                    j += 1;
                    if id == SEQ_END {
                        break;
                    }
                    disabled.get_or_insert_with(|| vec![0; self.d.t.max_term as usize + 1])[id as usize] = 1;
                }
            }
        }
        self.disabled = disabled.map(Rc::new);
        self.dialect_flags = flags;
    }

    pub fn types(&self) -> &'static [NodeTypeData] {
        self.d.t.types
    }
    pub fn max_node(&self) -> u32 {
        self.d.t.types.len() as u32 - 1
    }
    pub fn eof_term(&self) -> u32 {
        self.max_node() + 1
    }
    fn min_repeat_term(&self) -> u32 {
        self.d.t.min_repeat_term
    }
    pub fn dialect_enabled(&self, id: usize) -> bool {
        self.dialect_flags.get(id).copied().unwrap_or(false)
    }
    fn allows(&self, term: u32) -> bool {
        match &self.disabled {
            None => true,
            Some(d) => d[term as usize] == 0,
        }
    }
    fn state_slot(&self, state: usize, slot: usize) -> u32 {
        self.d.states[state * 6 + slot]
    }
    fn state_flag(&self, state: usize, flag: u32) -> bool {
        self.state_slot(state, SLOT_FLAGS) & flag > 0
    }
    fn dynamic_precedence(&self, term: u32) -> i32 {
        self.d.dyn_prec.get(&term).copied().unwrap_or(0)
    }
    /// `getGoto`; -1 for none
    fn get_goto(&self, state: usize, term: u32, loose: bool) -> i64 {
        let table = &self.d.goto;
        if term as usize >= table[0] as usize {
            return -1;
        }
        let mut pos = table[term as usize + 1] as usize;
        loop {
            let group_tag = table[pos] as usize;
            pos += 1;
            let last = group_tag & 1;
            let target = table[pos] as i64;
            pos += 1;
            if last == 1 && loose {
                return target;
            }
            let end = pos + (group_tag >> 1);
            while pos < end {
                if table[pos] as usize == state {
                    return target;
                }
                pos += 1;
            }
            if last == 1 {
                return -1;
            }
        }
    }
    fn has_action(&self, state: usize, terminal: u32) -> u32 {
        let data = &self.d.data;
        for set in 0..2 {
            let mut i = self.state_slot(state, if set == 1 { SLOT_SKIP } else { SLOT_ACTIONS }) as usize;
            loop {
                let mut next = data[i];
                if next == SEQ_END {
                    if data[i + 1] == SEQ_NEXT {
                        i = pair(data, i + 2) as usize;
                        next = data[i];
                    } else if data[i + 1] == SEQ_OTHER {
                        return pair(data, i + 2);
                    } else {
                        break;
                    }
                }
                if next as u32 == terminal || next as u32 == TERM_ERR {
                    return pair(data, i + 1);
                }
                i += 3;
            }
        }
        0
    }
    fn all_actions<R>(&self, state: usize, mut action: impl FnMut(u32) -> Option<R>) -> Option<R> {
        let deflt = self.state_slot(state, SLOT_DEFAULT_REDUCE);
        let mut result = if deflt != 0 { action(deflt) } else { None };
        let data = &self.d.data;
        let mut i = self.state_slot(state, SLOT_ACTIONS) as usize;
        while result.is_none() {
            if data[i] == SEQ_END {
                if data[i + 1] == SEQ_NEXT {
                    i = pair(data, i + 2) as usize;
                } else {
                    break;
                }
            }
            result = action(pair(data, i + 1));
            i += 3;
        }
        result
    }
    fn valid_action(&self, state: usize, action: u32) -> bool {
        self.all_actions(state, |a| if a == action { Some(true) } else { None }).is_some()
    }
    fn next_states(&self, state: usize) -> Vec<usize> {
        let mut result: Vec<usize> = vec![];
        let data = &self.d.data;
        let mut i = self.state_slot(state, SLOT_ACTIONS) as usize;
        loop {
            if data[i] == SEQ_END {
                if data[i + 1] == SEQ_NEXT {
                    i = pair(data, i + 2) as usize;
                } else {
                    break;
                }
            }
            if (data[i + 2] as u32 & (REDUCE_FLAG >> 16)) == 0 {
                let value = data[i + 1] as usize;
                if !result.iter().enumerate().any(|(j, v)| j & 1 == 1 && *v == value) {
                    result.push(data[i] as usize);
                    result.push(value);
                }
            }
            i += 3;
        }
        result
    }

    /// Parse the text's `ranges` (UTF-16 offsets into `input`) into a tree.
    pub fn parse(&self, input: Rc<[u16]>, ranges: Vec<(usize, usize)>) -> Tree {
        Parse::new(self.clone(), input, ranges).run()
    }
}

// ---- input ----

#[derive(Clone, Copy, Debug)]
pub struct CachedToken {
    pub start: usize,
    pub value: i64,
    pub end: usize,
    pub extended: i64,
    pub look_ahead: usize,
    pub mask: u32,
    pub context: u32,
}

impl CachedToken {
    fn new() -> Self {
        CachedToken { start: usize::MAX, value: -1, end: usize::MAX, extended: -1, look_ahead: 0, mask: 0, context: 0 }
    }
}

/// `InputStream`: the text as the tokenizers see it.
pub struct InputStream {
    input: Rc<[u16]>,
    ranges: Vec<(usize, usize)>,
    range_index: usize,
    pub pos: usize,
    pub end: usize,
    pub next: i32,
    pub token: CachedToken,
}

impl InputStream {
    fn new(input: Rc<[u16]>, ranges: Vec<(usize, usize)>) -> Self {
        let pos = ranges[0].0;
        let end = ranges[ranges.len() - 1].1;
        let mut s = InputStream { input, ranges, range_index: 0, pos, end, next: -1, token: CachedToken::new() };
        s.read_next();
        s
    }
    fn range(&self) -> (usize, usize) {
        self.ranges[self.range_index]
    }
    fn char_at(&self, pos: usize) -> i32 {
        self.input.get(pos).map(|c| *c as i32).unwrap_or(-1)
    }
    fn resolve_offset(&self, offset: i64, assoc: i32) -> Option<usize> {
        let mut range = self.range();
        let mut index = self.range_index;
        let mut pos = self.pos as i64 + offset;
        while pos < range.0 as i64 {
            if index == 0 {
                return None;
            }
            index -= 1;
            let next = self.ranges[index];
            pos -= range.0 as i64 - next.1 as i64;
            range = next;
        }
        while if assoc < 0 { pos > range.1 as i64 } else { pos >= range.1 as i64 } {
            if index == self.ranges.len() - 1 {
                return None;
            }
            index += 1;
            let next = self.ranges[index];
            pos += next.0 as i64 - range.1 as i64;
            range = next;
        }
        Some(pos as usize)
    }
    fn clip_pos(&self, pos: usize) -> usize {
        let r = self.range();
        if pos >= r.0 && pos < r.1 {
            return pos;
        }
        for range in &self.ranges {
            if range.1 > pos {
                return pos.max(range.0);
            }
        }
        self.end
    }
    pub fn peek(&mut self, offset: i64) -> i32 {
        let Some(pos) = self.resolve_offset(offset, 1) else { return -1 };
        let result = self.char_at(pos);
        if pos >= self.token.look_ahead {
            self.token.look_ahead = pos + 1;
        }
        result
    }
    pub fn accept_token(&mut self, token: u32, end_offset: i64) {
        let end = if end_offset != 0 { self.resolve_offset(end_offset, -1) } else { Some(self.pos) };
        match end {
            Some(e) if e >= self.token.start || self.token.start == usize::MAX => {
                self.token.value = token as i64;
                self.token.end = e;
            }
            _ => panic!("Token end out of bounds"),
        }
    }
    fn read_next(&mut self) -> i32 {
        let r = self.range();
        self.next = if self.pos >= r.1 || self.pos >= self.end { -1 } else { self.char_at(self.pos) };
        self.next
    }
    pub fn advance(&mut self, n: usize) -> i32 {
        let mut n = n;
        while self.pos + n >= self.range().1 {
            if self.range_index == self.ranges.len() - 1 {
                return self.set_done();
            }
            n -= self.range().1 - self.pos;
            self.range_index += 1;
            self.pos = self.range().0;
        }
        self.pos += n;
        if self.pos >= self.token.look_ahead {
            self.token.look_ahead = self.pos + 1;
        }
        self.read_next()
    }
    fn set_done(&mut self) -> i32 {
        self.pos = self.end;
        self.range_index = self.ranges.len() - 1;
        self.next = -1;
        -1
    }
    /// `reset(pos, token)`; `None` for the token is @lezer/lr's `nullToken`
    pub fn reset(&mut self, pos: usize, token: Option<CachedToken>) {
        match token {
            Some(mut t) => {
                t.start = pos;
                t.look_ahead = pos + 1;
                t.value = -1;
                t.extended = -1;
                self.token = t;
            }
            None => self.token = CachedToken::new(),
        }
        if self.pos != pos {
            self.pos = pos;
            if pos == self.end {
                self.set_done();
                return;
            }
            while pos < self.range().0 {
                self.range_index -= 1;
            }
            while pos >= self.range().1 {
                self.range_index += 1;
            }
            self.read_next();
        }
    }
    pub fn read(&self, from: usize, to: usize) -> String {
        let mut units = vec![];
        for r in &self.ranges {
            if r.0 >= to {
                break;
            }
            if r.1 > from {
                units.extend_from_slice(&self.input[r.0.max(from)..r.1.min(to)]);
            }
        }
        String::from_utf16_lossy(&units)
    }
}

// ---- stacks ----

struct Buf {
    data: RefCell<Vec<i32>>,
    base: usize,
    parent: Option<Rc<Buf>>,
}

#[derive(Clone)]
pub struct Stack {
    stack: Vec<usize>,
    pub state: usize,
    reduce_pos: usize,
    pub pos: usize,
    score: i32,
    buf: Rc<Buf>,
    pub context: Cx,
    look_ahead: usize,
}

/// What the parse shares with its stacks.
pub struct Ctx {
    pub parser: Parser,
    pub stream: InputStream,
    ranges: Vec<(usize, usize)>,
    last_big_reduction_start: i64,
    last_big_reduction_size: usize,
    big_reduction_count: usize,
}

impl Stack {
    fn start(cx: &Ctx, state: usize, pos: usize) -> Stack {
        Stack {
            stack: vec![],
            state,
            reduce_pos: pos,
            pos,
            score: 0,
            buf: Rc::new(Buf { data: RefCell::new(vec![]), base: 0, parent: None }),
            context: cx.parser.tracker.start(),
            look_ahead: 0,
        }
    }
    fn buffer_len(&self) -> usize {
        self.buf.data.borrow().len()
    }
    fn push_state(&mut self, state: usize, start: usize) {
        let blen = self.buf.base + self.buffer_len();
        self.stack.push(self.state);
        self.stack.push(start);
        self.stack.push(blen);
        self.state = state;
    }
    fn reduce(&mut self, cx: &mut Ctx, action: u32) {
        let depth = (action >> REDUCE_DEPTH_SHIFT) as usize;
        let ty = action & VALUE_MASK;
        let lookahead_record = self.reduce_pos + LOOKAHEAD_MARGIN < self.pos;
        if lookahead_record {
            self.set_look_ahead(self.pos);
        }
        let d_prec = cx.parser.dynamic_precedence(ty);
        if d_prec != 0 {
            self.score += d_prec;
        }
        if depth == 0 {
            let g = cx.parser.get_goto(self.state, ty, true) as usize;
            self.push_state(g, self.reduce_pos);
            if ty < cx.parser.min_repeat_term() {
                self.store_node(ty, self.reduce_pos, self.reduce_pos, if lookahead_record { 8 } else { 4 }, true);
            }
            self.reduce_context(cx, ty, self.reduce_pos);
            return;
        }
        let base = self.stack.len() - ((depth - 1) * 3) - if action & STAY_FLAG != 0 { 6 } else { 0 };
        let start = if base > 0 { self.stack[base - 2] } else { cx.ranges[0].0 };
        let size = self.reduce_pos.saturating_sub(start);
        if size >= 2000 && !cx.parser.types().get(ty as usize).map(|t| t.anonymous).unwrap_or(false) {
            if start as i64 == cx.last_big_reduction_start {
                cx.big_reduction_count += 1;
                cx.last_big_reduction_size = size;
            } else if cx.last_big_reduction_size < size {
                cx.big_reduction_count = 1;
                cx.last_big_reduction_start = start as i64;
                cx.last_big_reduction_size = size;
            }
        }
        let buffer_base = if base > 0 { self.stack[base - 1] } else { 0 };
        let count = self.buf.base + self.buffer_len() - buffer_base;
        if ty < cx.parser.min_repeat_term() || action & REPEAT_FLAG != 0 {
            let pos = if cx.parser.state_flag(self.state, FLAG_SKIPPED) { self.pos } else { self.reduce_pos };
            self.store_node(ty, start, pos, count as i32 + 4, true);
        }
        if action & STAY_FLAG != 0 {
            self.state = self.stack[base];
        } else {
            let base_state = self.stack[base - 3];
            self.state = cx.parser.get_goto(base_state, ty, true) as usize;
        }
        self.stack.truncate(base);
        self.reduce_context(cx, ty, start);
    }
    fn store_node(&mut self, term: u32, start: usize, end: usize, size: i32, must_sink: bool) {
        let mut size = size;
        if term == TERM_ERR
            && (self.stack.is_empty() || self.stack[self.stack.len() - 1] < self.buffer_len() + self.buf.base)
        {
            let mut cur = self.buf.clone();
            let mut top = self.buffer_len();
            if top == 0 {
                if let Some(p) = cur.parent.clone() {
                    top = cur.base - p.base;
                    cur = p;
                }
            }
            if top > 0 {
                let mut b = cur.data.borrow_mut();
                if b[top - 4] == TERM_ERR as i32 && b[top - 1] > -1 {
                    if start == end {
                        return;
                    }
                    if b[top - 2] >= start as i32 {
                        b[top - 2] = end as i32;
                        return;
                    }
                }
            }
        }
        let mut b = self.buf.data.borrow_mut();
        if !must_sink || self.pos == end {
            b.extend_from_slice(&[term as i32, start as i32, end as i32, size]);
        } else {
            let mut index = b.len();
            if index > 0 && b[index - 4] != TERM_ERR as i32 {
                let mut must_move = false;
                let mut scan = index;
                while scan > 0 && b[scan - 2] > end as i32 {
                    if b[scan - 1] >= 0 {
                        must_move = true;
                        break;
                    }
                    scan -= 4;
                }
                if must_move {
                    while index > 0 && b[index - 2] > end as i32 {
                        if b.len() < index + 4 {
                            b.resize(index + 4, 0);
                        }
                        b[index] = b[index - 4];
                        b[index + 1] = b[index - 3];
                        b[index + 2] = b[index - 2];
                        b[index + 3] = b[index - 1];
                        index -= 4;
                        if size > 4 {
                            size -= 4;
                        }
                    }
                }
            }
            if b.len() < index + 4 {
                b.resize(index + 4, 0);
            }
            b[index] = term as i32;
            b[index + 1] = start as i32;
            b[index + 2] = end as i32;
            b[index + 3] = size;
        }
    }
    fn shift(&mut self, cx: &mut Ctx, action: u32, ty: u32, start: usize, end: usize) {
        if action & GOTO_FLAG != 0 {
            self.push_state((action & VALUE_MASK) as usize, self.pos);
        } else if action & STAY_FLAG == 0 {
            let next_state = action as usize;
            if end > self.pos || ty <= cx.parser.max_node() {
                self.pos = end;
                if !cx.parser.state_flag(next_state, FLAG_SKIPPED) {
                    self.reduce_pos = end;
                }
            }
            self.push_state(next_state, start);
            self.shift_context(cx, ty, start);
            if ty <= cx.parser.max_node() {
                self.buf.data.borrow_mut().extend_from_slice(&[ty as i32, start as i32, end as i32, 4]);
            }
        } else {
            self.pos = end;
            self.shift_context(cx, ty, start);
            if ty <= cx.parser.max_node() {
                self.buf.data.borrow_mut().extend_from_slice(&[ty as i32, start as i32, end as i32, 4]);
            }
        }
    }
    fn apply(&mut self, cx: &mut Ctx, action: u32, next: u32, next_start: usize, next_end: usize) {
        if action & REDUCE_FLAG != 0 {
            self.reduce(cx, action)
        } else {
            self.shift(cx, action, next, next_start, next_end)
        }
    }
    fn split(&self) -> Stack {
        let b = self.buf.data.borrow();
        let mut off = b.len();
        while off > 0 && b[off - 2] > self.reduce_pos as i32 {
            off -= 4;
        }
        let buffer = b[off..].to_vec();
        let base = self.buf.base + off;
        drop(b);
        let mut parent = Some(self.buf.clone());
        while let Some(p) = parent.clone() {
            if base == p.base {
                parent = p.parent.clone();
            } else {
                break;
            }
        }
        Stack {
            stack: self.stack.clone(),
            state: self.state,
            reduce_pos: self.reduce_pos,
            pos: self.pos,
            score: self.score,
            buf: Rc::new(Buf { data: RefCell::new(buffer), base, parent }),
            context: self.context.clone(),
            look_ahead: self.look_ahead,
        }
    }
    fn recover_by_delete(&mut self, cx: &Ctx, next: u32, next_end: usize) {
        let is_node = next <= cx.parser.max_node();
        if is_node {
            self.store_node(next, self.pos, next_end, 4, false);
        }
        self.store_node(TERM_ERR, self.pos, next_end, if is_node { 8 } else { 4 }, false);
        self.pos = next_end;
        self.reduce_pos = next_end;
        self.score -= 190;
    }
    /// `canShift`
    pub fn can_shift(&self, parser: &Parser, term: u32) -> bool {
        let mut sim = Sim { stack: self.stack.clone(), state: self.state, base: self.stack.len() };
        loop {
            let d = parser.state_slot(sim.state, SLOT_DEFAULT_REDUCE);
            let action = if d != 0 { d } else { parser.has_action(sim.state, term) };
            if action == 0 {
                return false;
            }
            if action & REDUCE_FLAG == 0 {
                return true;
            }
            sim.reduce(parser, action);
        }
    }
    fn recover_by_insert(&self, cx: &mut Ctx, next: u32) -> Vec<Stack> {
        if self.stack.len() >= 300 {
            return vec![];
        }
        let mut next_states = cx.parser.next_states(self.state);
        if next_states.len() > 4 << 1 || self.stack.len() >= 120 {
            let mut best = vec![];
            let mut i = 0;
            while i < next_states.len() {
                let s = next_states[i + 1];
                if s != self.state && cx.parser.has_action(s, next) != 0 {
                    best.push(next_states[i]);
                    best.push(s);
                }
                i += 2;
            }
            if self.stack.len() < 120 {
                let mut i = 0;
                while best.len() < 4 << 1 && i < next_states.len() {
                    let s = next_states[i + 1];
                    if !best.iter().enumerate().any(|(j, v)| j & 1 == 1 && *v == s) {
                        best.push(next_states[i]);
                        best.push(s);
                    }
                    i += 2;
                }
            }
            next_states = best;
        }
        let mut result = vec![];
        let mut i = 0;
        while i < next_states.len() && result.len() < 4 {
            let s = next_states[i + 1];
            if s != self.state {
                let mut stack = self.split();
                stack.push_state(s, self.pos);
                let p = stack.pos;
                stack.store_node(TERM_ERR, p, p, 4, true);
                stack.shift_context(cx, next_states[i] as u32, self.pos);
                stack.reduce_pos = self.pos;
                stack.score -= 200;
                result.push(stack);
            }
            i += 2;
        }
        result
    }
    fn force_reduce(&mut self, cx: &mut Ctx) -> bool {
        let mut reduce = cx.parser.state_slot(self.state, SLOT_FORCED_REDUCE);
        if reduce & REDUCE_FLAG == 0 {
            return false;
        }
        if !cx.parser.valid_action(self.state, reduce) {
            let depth = (reduce >> REDUCE_DEPTH_SHIFT) as i64;
            let term = reduce & VALUE_MASK;
            let target = self.stack.len() as i64 - depth * 3;
            if target < 0 || cx.parser.get_goto(self.stack[target as usize], term, false) < 0 {
                match self.find_forced_reduction(&cx.parser) {
                    None => return false,
                    Some(b) => reduce = b,
                }
            }
            let p = self.pos;
            self.store_node(TERM_ERR, p, p, 4, true);
            self.score -= 100;
        }
        self.reduce_pos = self.pos;
        self.reduce(cx, reduce);
        true
    }
    fn find_forced_reduction(&self, parser: &Parser) -> Option<u32> {
        let mut seen: Vec<usize> = vec![];
        fn explore(s: &Stack, parser: &Parser, seen: &mut Vec<usize>, state: usize, depth: i64) -> Option<u32> {
            if seen.contains(&state) {
                return None;
            }
            seen.push(state);
            // allActions over the state, recursing into shift targets
            let deflt = parser.state_slot(state, SLOT_DEFAULT_REDUCE);
            let visit = |action: u32, seen: &mut Vec<usize>| -> Option<u32> {
                if action & (STAY_FLAG | GOTO_FLAG) != 0 {
                    None
                } else if action & REDUCE_FLAG != 0 {
                    let r_depth = (action >> REDUCE_DEPTH_SHIFT) as i64 - depth;
                    if r_depth > 1 {
                        let term = action & VALUE_MASK;
                        let target = s.stack.len() as i64 - r_depth * 3;
                        if target >= 0 && parser.get_goto(s.stack[target as usize], term, false) >= 0 {
                            return Some(((r_depth as u32) << REDUCE_DEPTH_SHIFT) | REDUCE_FLAG | term);
                        }
                    }
                    None
                } else {
                    explore(s, parser, seen, action as usize, depth + 1)
                }
            };
            let mut result = if deflt != 0 { visit(deflt, seen) } else { None };
            let data = &parser.d.data;
            let mut i = parser.state_slot(state, SLOT_ACTIONS) as usize;
            while result.is_none() {
                if data[i] == SEQ_END {
                    if data[i + 1] == SEQ_NEXT {
                        i = pair(data, i + 2) as usize;
                    } else {
                        break;
                    }
                }
                result = visit(pair(data, i + 1), seen);
                i += 3;
            }
            result
        }
        explore(self, parser, &mut seen, self.state, 0)
    }
    fn force_all(&mut self, cx: &mut Ctx) {
        while !cx.parser.state_flag(self.state, FLAG_ACCEPTING) {
            if !self.force_reduce(cx) {
                let p = self.pos;
                self.store_node(TERM_ERR, p, p, 4, true);
                break;
            }
        }
    }
    fn dead_end(&self, parser: &Parser) -> bool {
        if self.stack.len() != 3 {
            return false;
        }
        parser.d.data[parser.state_slot(self.state, SLOT_ACTIONS) as usize] == SEQ_END
            && parser.state_slot(self.state, SLOT_DEFAULT_REDUCE) == 0
    }
    fn restart(&mut self) {
        let p = self.pos;
        self.store_node(TERM_ERR, p, p, 4, true);
        self.state = self.stack[0];
        self.stack.clear();
    }
    fn same_state(&self, other: &Stack) -> bool {
        if self.state != other.state || self.stack.len() != other.stack.len() {
            return false;
        }
        let mut i = 0;
        while i < self.stack.len() {
            if self.stack[i] != other.stack[i] {
                return false;
            }
            i += 3;
        }
        true
    }
    fn shift_context(&mut self, cx: &mut Ctx, term: u32, start: usize) {
        if !matches!(cx.parser.tracker, Tracker::None) {
            cx.stream.reset(start, None);
            self.context = cx.parser.tracker.shift(&self.context, term, &mut cx.stream);
        }
    }
    fn reduce_context(&mut self, cx: &mut Ctx, term: u32, start: usize) {
        if !matches!(cx.parser.tracker, Tracker::None) {
            cx.stream.reset(start, None);
            self.context = cx.parser.tracker.reduce(&self.context, term);
        }
    }
    fn emit_look_ahead(&mut self) {
        let mut b = self.buf.data.borrow_mut();
        let last = b.len();
        if last == 0 || b[last - 1] != -4 {
            b.extend_from_slice(&[self.look_ahead as i32, self.pos as i32, self.pos as i32, -4]);
        }
    }
    fn set_look_ahead(&mut self, look_ahead: usize) {
        if look_ahead > self.look_ahead {
            self.emit_look_ahead();
            self.look_ahead = look_ahead;
        }
    }
    fn close(&mut self) {
        // context trackers here are not strict, so only the look-ahead is emitted
        if self.look_ahead > 0 {
            self.emit_look_ahead();
        }
    }
    /// The buffer from the root, parents' prefixes first (what `StackBufferCursor` walks backward).
    fn flat_buffer(&self) -> Vec<i32> {
        let mut parts: Vec<Vec<i32>> = vec![self.buf.data.borrow().clone()];
        let mut cur = self.buf.clone();
        while let Some(p) = cur.parent.clone() {
            let n = cur.base - p.base;
            parts.push(p.data.borrow()[..n].to_vec());
            cur = p;
        }
        parts.reverse();
        parts.concat()
    }
}

struct Sim {
    stack: Vec<usize>,
    state: usize,
    base: usize,
}

impl Sim {
    fn reduce(&mut self, parser: &Parser, action: u32) {
        let term = action & VALUE_MASK;
        let depth = (action >> REDUCE_DEPTH_SHIFT) as usize;
        if depth == 0 {
            // as in @lezer/lr: pushed at the end of the array, not at `base`
            self.stack.push(self.state);
            self.stack.push(0);
            self.stack.push(0);
            self.base += 3;
        } else {
            self.base -= (depth - 1) * 3;
        }
        self.state = parser.get_goto(self.stack[self.base - 3], term, true) as usize;
    }
}

// ---- tokens ----

fn read_token(
    data: &[u16],
    input: &mut InputStream,
    parser: &Parser,
    group: u32,
    prec_table: &[u16],
    prec_offset: usize,
) {
    let mut state = 0usize;
    let group_mask: u32 = 1 << group;
    'scan: loop {
        if group_mask & data[state] as u32 == 0 {
            break;
        }
        let acc_end = data[state + 1] as usize;
        let mut i = state + 3;
        while i < acc_end {
            if (data[i + 1] as u32 & group_mask) > 0 {
                let term = data[i] as u32;
                if parser.allows(term)
                    && (input.token.value == -1
                        || input.token.value == term as i64
                        || overrides(term, input.token.value as u32, prec_table, prec_offset))
                {
                    input.accept_token(term, 0);
                    break;
                }
            }
            i += 2;
        }
        let next = input.next;
        let mut low = 0usize;
        let mut high = data[state + 2] as usize;
        if input.next < 0 && high > low && data[acc_end + high * 3 - 3] == SEQ_END {
            state = data[acc_end + high * 3 - 1] as usize;
            continue 'scan;
        }
        while low < high {
            let mid = (low + high) >> 1;
            let index = acc_end + mid + (mid << 1);
            let from = data[index] as i32;
            let to = if data[index + 1] == 0 { 0x10000 } else { data[index + 1] as i32 };
            if next < from {
                high = mid;
            } else if next >= to {
                low = mid + 1;
            } else {
                state = data[index + 2] as usize;
                input.advance(1);
                continue 'scan;
            }
        }
        break;
    }
}

fn find_offset(data: &[u16], start: usize, term: u32) -> i64 {
    let mut i = start;
    loop {
        let next = data[i];
        if next == SEQ_END {
            return -1;
        }
        if next as u32 == term {
            return (i - start) as i64;
        }
        i += 1;
    }
}

fn overrides(token: u32, prev: u32, table: &[u16], offset: usize) -> bool {
    let i_prev = find_offset(table, offset, prev);
    i_prev < 0 || find_offset(table, offset, token) < i_prev
}

struct TokenCache {
    tokens: Vec<CachedToken>,
    main_token: Option<CachedToken>,
    actions: Vec<u32>,
}

impl TokenCache {
    fn get_actions(&mut self, cx: &mut Ctx, stack: &mut Stack) -> Vec<u32> {
        let mut action_index = 0usize;
        let mut main: Option<CachedToken> = None;
        let mask = cx.parser.state_slot(stack.state, SLOT_TOKENIZER_MASK);
        let context = 0u32;
        let mut look_ahead = 0usize;
        let tokenizers = cx.parser.d.t.tokenizers;
        for (i, tokenizer) in tokenizers.iter().enumerate() {
            if (1u32 << i) & mask == 0 {
                continue;
            }
            let (contextual, fallback, extend) = match tokenizer {
                Tokenizer::External { contextual, fallback, extend, .. } => (*contextual, *fallback, *extend),
                _ => (false, false, false),
            };
            if main.is_some() && !fallback {
                continue;
            }
            {
                let token = self.tokens[i];
                if contextual || token.start != stack.pos || token.mask != mask || token.context != context {
                    let mut t = self.update_cached_token(cx, token, i, stack);
                    t.mask = mask;
                    t.context = context;
                    self.tokens[i] = t;
                }
            }
            let token = self.tokens[i];
            if token.look_ahead > token.end.wrapping_add(LOOKAHEAD_MARGIN) {
                look_ahead = look_ahead.max(token.look_ahead);
            }
            if token.value != TERM_ERR as i64 {
                let start_index = action_index;
                if token.extended > -1 {
                    action_index = self.add_actions(cx, stack, token.extended as u32, token.end, action_index);
                }
                action_index = self.add_actions(cx, stack, token.value as u32, token.end, action_index);
                if !extend {
                    main = Some(token);
                    if action_index > start_index {
                        break;
                    }
                }
            }
        }
        self.actions.truncate(action_index);
        if look_ahead != 0 {
            stack.set_look_ahead(look_ahead);
        }
        if main.is_none() && stack.pos == cx.stream.end {
            let mut m = CachedToken::new();
            m.value = cx.parser.eof_term() as i64;
            m.start = stack.pos;
            m.end = stack.pos;
            action_index = self.add_actions(cx, stack, m.value as u32, m.end, action_index);
            self.actions.truncate(action_index);
            main = Some(m);
        }
        self.main_token = main;
        self.actions.clone()
    }
    fn get_main_token(&self, cx: &Ctx, stack: &Stack) -> CachedToken {
        if let Some(m) = self.main_token {
            return m;
        }
        let mut m = CachedToken::new();
        m.start = stack.pos;
        m.end = (stack.pos + 1).min(cx.stream.end);
        m.value = if stack.pos == cx.stream.end { cx.parser.eof_term() as i64 } else { TERM_ERR as i64 };
        m
    }
    fn update_cached_token(&mut self, cx: &mut Ctx, token: CachedToken, index: usize, stack: &Stack) -> CachedToken {
        let start = cx.stream.clip_pos(stack.pos);
        cx.stream.reset(start, Some(token));
        let parser = cx.parser.clone();
        match &parser.d.t.tokenizers[index] {
            Tokenizer::Group(id) => {
                let d = &parser.d;
                read_token(&d.token_data, &mut cx.stream, &parser, *id, &d.data, d.t.token_prec as usize);
            }
            Tokenizer::Local { prec_offset, else_token, .. } => {
                let data = parser.d.locals[index].as_ref().unwrap();
                local_token(data, *prec_offset as usize, *else_token, &mut cx.stream, &parser);
            }
            Tokenizer::External { name, .. } => {
                tokens::external(name, &mut cx.stream, stack, &parser);
            }
        }
        let mut token = cx.stream.token;
        if token.value > -1 {
            for (term, map) in &parser.d.spec_maps {
                if *term as i64 == token.value {
                    let text = cx.stream.read(token.start, token.end);
                    let result = map.get(text.as_str()).copied().unwrap_or(-1);
                    if result >= 0 && parser.allows((result >> 1) as u32) {
                        if result & 1 == 0 {
                            token.value = (result >> 1) as i64;
                        } else {
                            token.extended = (result >> 1) as i64;
                        }
                        break;
                    }
                }
            }
        } else {
            token.value = TERM_ERR as i64;
            token.end = cx.stream.clip_pos(start + 1);
        }
        token
    }
    fn put_action(&mut self, action: u32, token: u32, end: usize, index: usize) -> usize {
        let mut i = 0;
        while i < index {
            if self.actions[i] == action {
                return index;
            }
            i += 3;
        }
        if self.actions.len() < index + 3 {
            self.actions.resize(index + 3, 0);
        }
        self.actions[index] = action;
        self.actions[index + 1] = token;
        self.actions[index + 2] = end as u32;
        index + 3
    }
    fn add_actions(&mut self, cx: &Ctx, stack: &Stack, token: u32, end: usize, index: usize) -> usize {
        let mut index = index;
        let state = stack.state;
        let parser = &cx.parser;
        let data = &parser.d.data;
        for set in 0..2 {
            let mut i = parser.state_slot(state, if set == 1 { SLOT_SKIP } else { SLOT_ACTIONS }) as usize;
            loop {
                if data[i] == SEQ_END {
                    if data[i + 1] == SEQ_NEXT {
                        i = pair(data, i + 2) as usize;
                    } else {
                        if index == 0 && data[i + 1] == SEQ_OTHER {
                            index = self.put_action(pair(data, i + 2), token, end, index);
                        }
                        break;
                    }
                }
                if data[i] as u32 == token {
                    index = self.put_action(pair(data, i + 1), token, end, index);
                }
                i += 3;
            }
        }
        index
    }
}

fn local_token(data: &[u16], prec_offset: usize, else_token: Option<u32>, input: &mut InputStream, parser: &Parser) {
    let start = input.pos;
    let mut skipped = 0i64;
    loop {
        let at_eof = input.next < 0;
        let next_pos = input.resolve_offset(1, 1);
        read_token(data, input, parser, 0, data, prec_offset);
        if input.token.value > -1 {
            break;
        }
        if else_token.is_none() {
            return;
        }
        if !at_eof {
            skipped += 1;
        }
        match next_pos {
            None => break,
            Some(p) => {
                let t = input.token;
                input.reset(p, Some(t));
            }
        }
    }
    if skipped > 0 {
        let t = input.token;
        input.reset(start, Some(t));
        input.accept_token(else_token.unwrap(), skipped);
    }
}

// ---- the parse ----

struct Parse {
    cx: Ctx,
    tokens: TokenCache,
    stacks: Vec<Stack>,
    recovering: usize,
    min_stack_pos: usize,
    top_term: u32,
}

impl Parse {
    fn new(parser: Parser, input: Rc<[u16]>, ranges: Vec<(usize, usize)>) -> Parse {
        let stream = InputStream::new(input, ranges.clone());
        let n = parser.d.t.tokenizers.len();
        let top = parser.top;
        let from = ranges[0].0;
        let cx = Ctx {
            parser,
            stream,
            ranges,
            last_big_reduction_start: -1,
            last_big_reduction_size: 0,
            big_reduction_count: 0,
        };
        let first = Stack::start(&cx, top.0 as usize, from);
        Parse {
            cx,
            tokens: TokenCache { tokens: vec![CachedToken::new(); n], main_token: None, actions: vec![] },
            stacks: vec![first],
            recovering: 0,
            min_stack_pos: from,
            top_term: top.1,
        }
    }

    fn run(mut self) -> Tree {
        loop {
            if let Some(t) = self.advance() {
                return t;
            }
        }
    }

    fn advance(&mut self) -> Option<Tree> {
        let mut stacks = std::mem::take(&mut self.stacks);
        let pos = self.min_stack_pos;
        let mut new_stacks: Vec<Stack> = vec![];
        let mut stopped: Vec<Stack> = vec![];
        let mut stopped_tokens: Vec<(u32, usize)> = vec![];
        if self.cx.big_reduction_count > 300 && stacks.len() == 1 {
            let s = &mut stacks[0];
            while s.force_reduce(&mut self.cx)
                && !s.stack.is_empty()
                && s.stack[s.stack.len() - 2] as i64 >= self.cx.last_big_reduction_start
            {}
            self.cx.big_reduction_count = 0;
            self.cx.last_big_reduction_size = 0;
        }
        let mut i = 0;
        while i < stacks.len() {
            let mut stack = stacks[i].clone();
            loop {
                self.tokens.main_token = None;
                if stack.pos > pos {
                    new_stacks.push(stack);
                    break;
                }
                let mut split = vec![];
                let advanced = self.advance_stack(&mut stack, Some(&mut new_stacks), Some(&mut split));
                stacks.extend(split);
                if advanced {
                    continue;
                }
                let tok = self.tokens.get_main_token(&self.cx, &stack);
                stopped_tokens.push((tok.value as u32, tok.end));
                stopped.push(stack);
                break;
            }
            i += 1;
        }
        if new_stacks.is_empty() {
            if let Some(f) = find_finished(&self.cx, &stopped) {
                let s = stopped[f].clone();
                return Some(self.stack_to_tree(s));
            }
            if self.recovering == 0 {
                self.recovering = 5;
            }
        }
        if self.recovering > 0 && !stopped.is_empty() {
            if let Some(mut finished) = self.run_recovery(stopped, stopped_tokens, &mut new_stacks) {
                finished.force_all(&mut self.cx);
                return Some(self.stack_to_tree(finished));
            }
        }
        if self.recovering > 0 {
            let max_remaining = if self.recovering == 1 { 1 } else { self.recovering * 3 };
            if new_stacks.len() > max_remaining {
                new_stacks.sort_by_key(|s| std::cmp::Reverse(s.score));
                new_stacks.truncate(max_remaining);
            }
            if new_stacks.iter().any(|s| s.reduce_pos > pos) {
                self.recovering -= 1;
            }
        } else if new_stacks.len() > 1 {
            let mut i = 0i64;
            'outer: while (i as usize) + 1 < new_stacks.len() {
                let mut j = i + 1;
                while (j as usize) < new_stacks.len() {
                    let (a, b) = (&new_stacks[i as usize], &new_stacks[j as usize]);
                    if a.same_state(b) || a.buffer_len() > 500 && b.buffer_len() > 500 {
                        let diff = if a.score != b.score {
                            a.score as i64 - b.score as i64
                        } else {
                            a.buffer_len() as i64 - b.buffer_len() as i64
                        };
                        if diff > 0 {
                            new_stacks.remove(j as usize);
                            j -= 1;
                        } else {
                            new_stacks.remove(i as usize);
                            i -= 1;
                            i += 1;
                            continue 'outer;
                        }
                    }
                    j += 1;
                }
                i += 1;
            }
            if new_stacks.len() > 12 {
                new_stacks.truncate(12);
            }
        }
        self.min_stack_pos = new_stacks[0].pos;
        for s in &new_stacks[1..] {
            if s.pos < self.min_stack_pos {
                self.min_stack_pos = s.pos;
            }
        }
        self.stacks = new_stacks;
        None
    }

    fn advance_stack(&mut self, stack: &mut Stack, stacks: Option<&mut Vec<Stack>>, split: Option<&mut Vec<Stack>>) -> bool {
        let start = stack.pos;
        let default_reduce = self.cx.parser.state_slot(stack.state, SLOT_DEFAULT_REDUCE);
        if default_reduce > 0 {
            stack.reduce(&mut self.cx, default_reduce);
            return true;
        }
        if stack.stack.len() >= 8400 {
            while stack.stack.len() > 6000 && stack.force_reduce(&mut self.cx) {}
        }
        let actions = self.tokens.get_actions(&mut self.cx, stack);
        let has_split = split.is_some();
        let mut stacks = stacks;
        let mut split = split;
        let mut i = 0;
        while i < actions.len() {
            let action = actions[i];
            let term = actions[i + 1];
            let end = actions[i + 2] as usize;
            i += 3;
            let last = i == actions.len() || !has_split;
            let main_start = self.tokens.main_token.map(|m| m.start);
            if last {
                let s = main_start.unwrap_or(stack.pos);
                stack.apply(&mut self.cx, action, term, s, end);
                return true;
            }
            let mut local = stack.split();
            let s = main_start.unwrap_or(local.pos);
            local.apply(&mut self.cx, action, term, s, end);
            if local.pos > start {
                stacks.as_mut().unwrap().push(local);
            } else {
                split.as_mut().unwrap().push(local);
            }
        }
        false
    }

    fn advance_fully(&mut self, stack: &mut Stack, new_stacks: &mut Vec<Stack>) -> bool {
        let pos = stack.pos;
        loop {
            if !self.advance_stack(stack, None, None) {
                return false;
            }
            if stack.pos > pos {
                push_stack_dedup(stack.clone(), new_stacks);
                return true;
            }
        }
    }

    fn run_recovery(&mut self, stacks: Vec<Stack>, tokens: Vec<(u32, usize)>, new_stacks: &mut Vec<Stack>) -> Option<Stack> {
        let mut finished: Option<Stack> = None;
        let mut restarted = false;
        for (i, mut stack) in stacks.into_iter().enumerate() {
            let (mut token, mut token_end) = tokens[i];
            if stack.dead_end(&self.cx.parser) {
                if restarted {
                    continue;
                }
                restarted = true;
                stack.restart();
                if self.advance_fully(&mut stack, new_stacks) {
                    continue;
                }
            }
            let mut force = stack.split();
            let mut j = 0;
            while force.force_reduce(&mut self.cx) && j < 10 {
                if self.advance_fully(&mut force, new_stacks) {
                    break;
                }
                j += 1;
            }
            for mut insert in stack.recover_by_insert(&mut self.cx, token) {
                self.advance_fully(&mut insert, new_stacks);
            }
            if self.cx.stream.end > stack.pos {
                if token_end == stack.pos {
                    token_end += 1;
                    token = TERM_ERR;
                }
                stack.recover_by_delete(&self.cx, token, token_end);
                push_stack_dedup(stack, new_stacks);
            } else if finished.as_ref().map(|f| f.score < stack.score).unwrap_or(true) {
                finished = Some(stack);
            }
        }
        finished
    }

    fn stack_to_tree(&mut self, mut stack: Stack) -> Tree {
        stack.close();
        let buffer = stack.flat_buffer();
        let from = self.cx.ranges[0].0;
        build_tree(&self.cx.parser, &buffer, self.top_term, from, stack.pos)
    }
}

fn find_finished(cx: &Ctx, stacks: &[Stack]) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (i, s) in stacks.iter().enumerate() {
        if s.pos == cx.stream.end
            && cx.parser.state_flag(s.state, FLAG_ACCEPTING)
            && best.map(|b| stacks[b].score < s.score).unwrap_or(true)
        {
            best = Some(i);
        }
    }
    best
}

fn push_stack_dedup(stack: Stack, new_stacks: &mut Vec<Stack>) {
    for other in new_stacks.iter_mut() {
        if other.pos == stack.pos && other.same_state(&stack) {
            if other.score < stack.score {
                *other = stack;
            }
            return;
        }
    }
    new_stacks.push(stack);
}

/// @lezer/common's `Tree.build`, keeping named nodes (repeat nodes and balancing are anonymous and invisible to
/// highlighting and node lookups, so they are flattened away).
fn build_tree(parser: &Parser, buffer: &[i32], top: u32, from: usize, end: usize) -> Tree {
    let min_repeat = parser.min_repeat_term() as i32;
    let mut nodes: Vec<Node> = vec![Node { ty: top, from, to: end, children: vec![], parent: None, mount: None }];
    let mut pos = buffer.len();
    // children are collected in reverse, as the buffer is read from the end
    fn take(buffer: &[i32], pos: &mut usize, nodes: &mut Vec<Node>, out: &mut Vec<usize>, min_repeat: i32) {
        let (id, start, end, size) = (buffer[*pos - 4], buffer[*pos - 3], buffer[*pos - 2], buffer[*pos - 1]);
        if size < 0 {
            *pos -= 4;
            return; // -3 context, -4 look-ahead (no reused nodes in a whole parse)
        }
        let end_pos = *pos - size as usize;
        *pos -= 4;
        let mut kids = vec![];
        while *pos > end_pos {
            take(buffer, pos, nodes, &mut kids, min_repeat);
        }
        if id >= min_repeat {
            out.extend(kids);
        } else {
            kids.reverse();
            let idx = nodes.len();
            nodes.push(Node { ty: id as u32, from: start as usize, to: end as usize, children: kids, parent: None, mount: None });
            out.push(idx);
        }
    }
    let mut top_kids = vec![];
    while pos > 0 {
        take(buffer, &mut pos, &mut nodes, &mut top_kids, min_repeat);
    }
    top_kids.reverse();
    nodes[0].children = top_kids;
    let mut tree = Tree { nodes, types: parser.types() };
    tree.link_parents();
    tree
}
