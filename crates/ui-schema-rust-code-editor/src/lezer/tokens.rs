//! The hand-written tokenizers and context trackers of @lezer/javascript 1.5.1, @lezer/css 1.3.0 and @lezer/html
//! 1.3.10 (their `src/tokens.js`), ported line for line. Term ids come from the generated tables.

use super::lr::{InputStream, Parser, Stack};
use super::tables::{css::terms as c, html::terms as h, javascript::terms as j};
use std::rc::Rc;

/// A parse context value (`ContextTracker` contexts).
#[derive(Clone, Debug, PartialEq)]
pub enum Cx {
    None,
    /// JavaScript's `trackNewline`: whether a newline was shifted since the last token
    Bool(bool),
    /// HTML's open elements, innermost first
    Element(Option<Rc<Element>>),
}

#[derive(Debug, PartialEq)]
pub struct Element {
    pub name: String,
    pub parent: Option<Rc<Element>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tracker {
    None,
    JsNewline,
    HtmlElements,
}

pub fn tracker_for(grammar: &str) -> Tracker {
    match grammar {
        "javascript" => Tracker::JsNewline,
        "html" => Tracker::HtmlElements,
        _ => Tracker::None,
    }
}

impl Tracker {
    pub fn start(self) -> Cx {
        match self {
            Tracker::None => Cx::None,
            Tracker::JsNewline => Cx::Bool(false),
            Tracker::HtmlElements => Cx::Element(None),
        }
    }
    pub fn shift(self, cx: &Cx, term: u32, input: &mut InputStream) -> Cx {
        match self {
            Tracker::None => cx.clone(),
            Tracker::JsNewline => {
                if term == j::LineComment || term == j::BlockComment || term == j::spaces {
                    cx.clone()
                } else {
                    Cx::Bool(term == j::newline)
                }
            }
            Tracker::HtmlElements => {
                const START: [u32; 5] =
                    [h::StartTag, h::StartSelfClosingTag, h::StartScriptTag, h::StartStyleTag, h::StartTextareaTag];
                if START.contains(&term) {
                    let name = match tag_name_after(input, 1) {
                        TagName::Name(n) => n,
                        _ => String::new(),
                    };
                    let parent = if let Cx::Element(p) = cx { p.clone() } else { None };
                    Cx::Element(Some(Rc::new(Element { name, parent })))
                } else {
                    cx.clone()
                }
            }
        }
    }
    pub fn reduce(self, cx: &Cx, term: u32) -> Cx {
        match (self, cx) {
            (Tracker::HtmlElements, Cx::Element(Some(e))) if term == h::Element => Cx::Element(e.parent.clone()),
            _ => cx.clone(),
        }
    }
}

/// Run the external tokenizer the grammar names.
pub fn external(name: &str, input: &mut InputStream, stack: &Stack, parser: &Parser) {
    match (parser.d.t.name, name) {
        ("javascript", "insertSemicolon") => js_insert_semicolon(input, stack),
        ("javascript", "noSemicolon") => js_no_semicolon(input, stack),
        ("javascript", "noSemicolonType") => {
            if input.next == 91 && !js_context(stack) {
                input.accept_token(j::noSemiType, 0);
            }
        }
        ("javascript", "operatorToken") => js_operator(input, stack, parser),
        ("javascript", "jsx") => js_jsx(input, parser),
        ("css", "descendant") => css_descendant(input),
        ("css", "unitToken") => css_unit(input),
        ("css", "identifiers") => css_identifier(input, stack, parser, c::identifier, c::VariableName, c::callee),
        ("css", "queryIdentifiers") => {
            css_identifier(input, stack, parser, c::queryIdentifier, c::queryVariableName, c::QueryCallee)
        }
        ("html", "tagStart") => html_tag_start(input, stack, parser),
        ("html", "commentContent") => html_comment(input),
        ("html", "endTag") => html_end_tag(input, stack, parser),
        ("html", "scriptTokens") => html_content(input, "script", h::scriptText, h::StartCloseScriptTag),
        ("html", "styleTokens") => html_content(input, "style", h::styleText, h::StartCloseStyleTag),
        ("html", "textareaTokens") => html_content(input, "textarea", h::textareaText, h::StartCloseTextareaTag),
        (g, n) => panic!("no tokenizer {n} for {g}"),
    }
}

// ---- JavaScript ----

const JS_SPACE: [i32; 25] = [
    9, 10, 11, 12, 13, 32, 133, 160, 5760, 8192, 8193, 8194, 8195, 8196, 8197, 8198, 8199, 8200, 8201, 8202, 8232, 8233,
    8239, 8287, 12288,
];

fn js_context(stack: &Stack) -> bool {
    matches!(stack.context, Cx::Bool(true))
}

fn js_insert_semicolon(input: &mut InputStream, stack: &Stack) {
    let next = input.next;
    if next == 125 || next == -1 || js_context(stack) {
        input.accept_token(j::insertSemi, 0);
    }
}

fn js_no_semicolon(input: &mut InputStream, stack: &Stack) {
    let next = input.next;
    if JS_SPACE.contains(&next) {
        return;
    }
    if next == 47 {
        let after = input.peek(1);
        if after == 47 || after == 42 {
            return;
        }
    }
    if next != 125 && next != 59 && next != -1 && !js_context(stack) {
        input.accept_token(j::noSemi, 0);
    }
}

fn js_operator(input: &mut InputStream, stack: &Stack, parser: &Parser) {
    let next = input.next;
    if next == 43 || next == 45 {
        input.advance(1);
        if next == input.next {
            input.advance(1);
            let may_postfix = !js_context(stack) && stack.can_shift(parser, j::incdec);
            input.accept_token(if may_postfix { j::incdec } else { j::incdecPrefix }, 0);
        }
    } else if next == 63 && input.peek(1) == 46 {
        input.advance(1);
        input.advance(1);
        if input.next < 48 || input.next > 57 {
            input.accept_token(j::questionDot, 0);
        }
    }
}

fn js_identifier_char(ch: i32, start: bool) -> bool {
    (65..=90).contains(&ch) || (97..=122).contains(&ch) || ch == 95 || ch >= 192 || !start && (48..=57).contains(&ch)
}

fn js_jsx(input: &mut InputStream, parser: &Parser) {
    if input.next != 60 || !parser.dialect_enabled(j::Dialect_jsx as usize) {
        return;
    }
    input.advance(1);
    if input.next == 47 {
        return;
    }
    let mut back: i64 = 0;
    while JS_SPACE.contains(&input.next) {
        input.advance(1);
        back += 1;
    }
    if js_identifier_char(input.next, true) {
        input.advance(1);
        back += 1;
        while js_identifier_char(input.next, false) {
            input.advance(1);
            back += 1;
        }
        while JS_SPACE.contains(&input.next) {
            input.advance(1);
            back += 1;
        }
        if input.next == 44 {
            return;
        }
        let ext: Vec<i32> = "extends".encode_utf16().map(|c| c as i32).collect();
        let mut i = 0;
        loop {
            if i == 7 {
                if !js_identifier_char(input.next, true) {
                    return;
                }
                break;
            }
            if input.next != ext[i] {
                break;
            }
            input.advance(1);
            back += 1;
            i += 1;
        }
    }
    input.accept_token(j::JSXStartTag, -back);
}

// ---- CSS ----

const CSS_SPACE: [i32; 25] = JS_SPACE;

fn css_alpha(ch: i32) -> bool {
    (65..=90).contains(&ch) || (97..=122).contains(&ch) || ch >= 161
}
fn css_digit(ch: i32) -> bool {
    (48..=57).contains(&ch)
}
fn css_hex(ch: i32) -> bool {
    css_digit(ch) || (97..=102).contains(&ch) || (65..=70).contains(&ch)
}

fn css_identifier(input: &mut InputStream, stack: &Stack, parser: &Parser, id: u32, var_name: u32, callee: u32) {
    let mut inside = false;
    let mut dashes = 0;
    let mut i = 0;
    loop {
        let next = input.next;
        if css_alpha(next) || next == 45 || next == 95 || (inside && css_digit(next)) {
            if !inside && (next != 45 || i > 0) {
                inside = true;
            }
            if dashes == i && next == 45 {
                dashes += 1;
            }
            input.advance(1);
        } else if next == 92 && input.peek(1) != 10 {
            input.advance(1);
            if css_hex(input.next) {
                loop {
                    input.advance(1);
                    if !css_hex(input.next) {
                        break;
                    }
                }
                if input.next == 32 {
                    input.advance(1);
                }
            } else if input.next > -1 {
                input.advance(1);
            }
            inside = true;
        } else {
            if inside {
                let t = if dashes == 2 && stack.can_shift(parser, c::VariableName) {
                    var_name
                } else if next == 40 {
                    callee
                } else {
                    id
                };
                input.accept_token(t, 0);
            }
            break;
        }
        i += 1;
    }
}

fn css_descendant(input: &mut InputStream) {
    if CSS_SPACE.contains(&input.peek(-1)) {
        let next = input.next;
        if css_alpha(next)
            || next == 95
            || next == 35
            || next == 46
            || next == 42
            || next == 91
            || next == 58 && css_alpha(input.peek(1))
            || next == 45
            || next == 38
        {
            input.accept_token(c::descendantOp, 0);
        }
    }
}

fn css_unit(input: &mut InputStream) {
    if !CSS_SPACE.contains(&input.peek(-1)) {
        let next = input.next;
        if next == 37 {
            input.advance(1);
            input.accept_token(c::Unit, 0);
        }
        if css_alpha(next) {
            loop {
                input.advance(1);
                if !(css_alpha(input.next) || css_digit(input.next)) {
                    break;
                }
            }
            input.accept_token(c::Unit, 0);
        }
    }
}

// ---- HTML ----

const SELF_CLOSERS: &[&str] = &[
    "area", "base", "br", "col", "command", "embed", "frame", "hr", "img", "input", "keygen", "link", "meta", "param",
    "source", "track", "wbr", "menuitem",
];
const IMPLICITLY_CLOSED: &[&str] = &["dd", "li", "optgroup", "option", "p", "rp", "rt", "tbody", "td", "tfoot", "th", "tr"];

fn close_on_open(parent: &str, name: &str) -> bool {
    let set: &[&str] = match parent {
        "dd" | "dt" => &["dd", "dt"],
        "li" => &["li"],
        "option" => &["option", "optgroup"],
        "optgroup" => &["optgroup"],
        "p" => &[
            "address", "article", "aside", "blockquote", "dir", "div", "dl", "fieldset", "footer", "form", "h1", "h2", "h3",
            "h4", "h5", "h6", "header", "hgroup", "hr", "menu", "nav", "ol", "p", "pre", "section", "table", "ul",
        ],
        "rp" | "rt" => &["rp", "rt"],
        "tbody" => &["tbody", "tfoot"],
        "td" | "th" => &["td", "th"],
        "tfoot" => &["tbody"],
        "thead" => &["tbody", "tfoot"],
        "tr" => &["tr"],
        _ => &[],
    };
    set.contains(&name)
}

fn html_name_char(ch: i32) -> bool {
    ch == 45 || ch == 46 || ch == 58 || (65..=90).contains(&ch) || ch == 95 || (97..=122).contains(&ch) || ch >= 161
}
fn html_space(ch: i32) -> bool {
    ch == 9 || ch == 10 || ch == 13 || ch == 32
}

enum TagName {
    Name(String),
    /// `<?` or `<!` (undefined in JavaScript)
    Special,
    /// nothing (null)
    Missing,
}

fn tag_name_after(input: &mut InputStream, offset: i64) -> TagName {
    let mut offset = offset;
    let mut next = input.peek(offset);
    while html_space(next) {
        offset += 1;
        next = input.peek(offset);
    }
    let mut name: Vec<u16> = vec![];
    while html_name_char(next) {
        name.push(next as u16);
        offset += 1;
        next = input.peek(offset);
    }
    if !name.is_empty() {
        TagName::Name(js_lower(&String::from_utf16_lossy(&name)))
    } else if next == 63 || next == 33 {
        TagName::Special
    } else {
        TagName::Missing
    }
}

/// `String.prototype.toLowerCase` for the tag-name characters (ASCII plus ≥ U+00A1, where Rust's lowercasing
/// agrees with JavaScript's for single code points).
fn js_lower(s: &str) -> String {
    s.chars().flat_map(|c| c.to_lowercase()).collect()
}

fn html_cx(stack: &Stack) -> Option<Rc<Element>> {
    if let Cx::Element(e) = &stack.context {
        e.clone()
    } else {
        None
    }
}

fn html_tag_start(input: &mut InputStream, stack: &Stack, parser: &Parser) {
    if input.next != 60 {
        if input.next < 0 && html_cx(stack).is_some() {
            input.accept_token(h::missingCloseTag, 0);
        }
        return;
    }
    input.advance(1);
    let close = input.next == 47;
    if close {
        input.advance(1);
    }
    let name = match tag_name_after(input, 0) {
        TagName::Special => return,
        TagName::Missing => {
            input.accept_token(if close { h::IncompleteCloseTag } else { h::StartTag }, 0);
            return;
        }
        TagName::Name(n) => n,
    };
    let cx = html_cx(stack);
    let parent = cx.as_ref().map(|e| e.name.clone());
    if close {
        if Some(&name) == parent.as_ref() {
            return input.accept_token(h::StartCloseTag, 0);
        }
        if let Some(p) = &parent {
            if IMPLICITLY_CLOSED.contains(&p.as_str()) {
                return input.accept_token(h::missingCloseTag, -2);
            }
        }
        if parser.dialect_enabled(h::Dialect_noMatch as usize) {
            return input.accept_token(h::NoMatchStartCloseTag, 0);
        }
        let mut c = cx.clone();
        while let Some(e) = c {
            if e.name == name {
                return;
            }
            c = e.parent.clone();
        }
        input.accept_token(h::MismatchedStartCloseTag, 0);
    } else {
        match name.as_str() {
            "script" => return input.accept_token(h::StartScriptTag, 0),
            "style" => return input.accept_token(h::StartStyleTag, 0),
            "textarea" => return input.accept_token(h::StartTextareaTag, 0),
            n if SELF_CLOSERS.contains(&n) => return input.accept_token(h::StartSelfClosingTag, 0),
            _ => {}
        }
        if parent.as_ref().map(|p| close_on_open(p, &name)).unwrap_or(false) {
            input.accept_token(h::missingCloseTag, -1);
        } else {
            input.accept_token(h::StartTag, 0);
        }
    }
}

fn html_comment(input: &mut InputStream) {
    let mut dashes = 0;
    let mut i = 0;
    loop {
        if input.next < 0 {
            if i > 0 {
                input.accept_token(h::commentContent_1, 0);
            }
            break;
        }
        if input.next == 45 {
            dashes += 1;
        } else if input.next == 62 && dashes >= 2 {
            if i >= 3 {
                input.accept_token(h::commentContent_1, -2);
            }
            break;
        } else {
            dashes = 0;
        }
        input.advance(1);
        i += 1;
    }
}

fn html_end_tag(input: &mut InputStream, stack: &Stack, parser: &Parser) {
    if input.next == 47 && input.peek(1) == 62 {
        let mut foreign = false;
        let mut c = html_cx(stack);
        while let Some(e) = c {
            if e.name == "svg" || e.name == "math" {
                foreign = true;
                break;
            }
            c = e.parent.clone();
        }
        let self_closing = parser.dialect_enabled(h::Dialect_selfClosing as usize) || foreign;
        input.accept_token(if self_closing { h::SelfClosingEndTag } else { h::EndTag }, 2);
    } else if input.next == 62 {
        input.accept_token(h::EndTag, 1);
    }
}

fn html_content(input: &mut InputStream, tag: &str, text_token: u32, end_token: u32) {
    let tag: Vec<i32> = tag.encode_utf16().map(|c| c as i32).collect();
    let last_state = 2 + tag.len();
    let mut state = 0usize;
    let mut matched_len: i64 = 0;
    let mut i: i64 = 0;
    loop {
        if input.next < 0 {
            if i > 0 {
                input.accept_token(text_token, 0);
            }
            break;
        }
        if state == 0 && input.next == 60
            || state == 1 && input.next == 47
            || state >= 2 && state < last_state && input.next == tag[state - 2]
        {
            state += 1;
            matched_len += 1;
        } else if (state == 2 || state == last_state) && html_space(input.next) {
            matched_len += 1;
        } else if state == last_state && input.next == 62 {
            if i > matched_len {
                input.accept_token(text_token, -matched_len);
            } else {
                input.accept_token(end_token, -(matched_len - 2));
            }
            break;
        } else if (input.next == 10 || input.next == 13) && i > 0 {
            input.accept_token(text_token, 1);
            break;
        } else {
            state = 0;
            matched_len = 0;
        }
        input.advance(1);
        i += 1;
    }
}
