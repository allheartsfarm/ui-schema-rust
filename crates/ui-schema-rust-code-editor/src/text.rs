//! The document: CodeMirror's `Text` as the two packages use it. Positions count UTF-16 code units, as in the browser
//! (`doc.length`, change `from`/`to`, selection heads), and line breaks are normalised to `\n` the way
//! `EditorState.create({doc})` and inserted strings are split on `/\r\n?|\n/`.

/// Splits on `\r\n`, `\r` or `\n` and joins with `\n`, as CodeMirror's default line separator does.
pub fn normalize_breaks(s: &str) -> String {
    if !s.contains('\r') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push('\n');
        } else {
            out.push(c);
        }
    }
    out
}

/// Length in UTF-16 code units (JavaScript's `string.length`).
pub fn len16(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

/// The byte offset of a UTF-16 position. A position inside a surrogate pair rounds down to the character's start,
/// where the browser would split the pair; CodeMirror itself never places a cursor there.
pub fn byte_at16(s: &str, pos16: usize) -> usize {
    let mut units = 0;
    for (i, c) in s.char_indices() {
        if units >= pos16 {
            return i;
        }
        units += c.len_utf16();
        if units > pos16 {
            return i;
        }
    }
    s.len()
}

/// The UTF-16 position of a char index (egui's cursor counts chars).
pub fn pos16_of_char(s: &str, char_index: usize) -> usize {
    s.chars().take(char_index).map(char::len_utf16).sum()
}

/// The char index of a UTF-16 position.
pub fn char_of_pos16(s: &str, pos16: usize) -> usize {
    s[..byte_at16(s, pos16)].chars().count()
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Doc {
    text: String,
}

impl Doc {
    pub fn new(text: &str) -> Self {
        Doc { text: normalize_breaks(text) }
    }
    /// `doc.length`
    pub fn len(&self) -> usize {
        len16(&self.text)
    }
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
    /// `doc.lines`
    pub fn lines(&self) -> usize {
        self.text.matches('\n').count() + 1
    }
    /// `doc.toString()`
    pub fn as_str(&self) -> &str {
        &self.text
    }
    /// `doc.sliceString(from, to)`
    pub fn slice(&self, from: usize, to: usize) -> &str {
        &self.text[byte_at16(&self.text, from)..byte_at16(&self.text, to)]
    }
    pub(crate) fn replace(&mut self, from: usize, to: usize, insert: &str) {
        let (a, b) = (byte_at16(&self.text, from), byte_at16(&self.text, to));
        self.text.replace_range(a..b, &normalize_breaks(insert));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn utf16_positions() {
        let d = Doc::new("héllo 😀");
        assert_eq!(d.len(), 8);
        assert_eq!(d.slice(6, 8), "😀");
        assert_eq!(Doc::new("a\r\nb\rc").as_str(), "a\nb\nc");
        assert_eq!(char_of_pos16("a😀b", 3), 2);
        assert_eq!(pos16_of_char("a😀b", 2), 3);
    }
}
