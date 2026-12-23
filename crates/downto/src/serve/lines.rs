//! Positions of one document version: byte offsets of the UTF-8 text and
//! the zero-based line and UTF-16 character of the protocol.
//!
//! The index is built once per version, in one pass over the text. A byte
//! maps to a position by two binary searches. A position maps to a byte by
//! walking its own line only, so a request never costs more than the line it
//! names.

/// Line starts and the multibyte characters of one text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineIndex {
    /// The byte offset of each line's first character. A line ends at a line
    /// feed, a carriage return and line feed, or a lone carriage return.
    starts: Vec<usize>,
    /// For each character that is not ASCII, the byte offset just after it
    /// and the bytes its UTF-8 encoding uses beyond its UTF-16 code units,
    /// summed over it and every earlier one.
    excess: Vec<(usize, usize)>,
    len: usize,
}

impl LineIndex {
    pub fn new(text: &str) -> Self {
        let bytes = text.as_bytes();
        let mut starts = vec![0];
        let mut excess = Vec::new();
        let mut total = 0;
        for (i, c) in text.char_indices() {
            match c {
                '\n' => starts.push(i + 1),
                '\r' if bytes.get(i + 1) != Some(&b'\n') => starts.push(i + 1),
                c if !c.is_ascii() => {
                    total += c.len_utf8() - c.len_utf16();
                    excess.push((i + c.len_utf8(), total));
                }
                _ => {}
            }
        }
        Self {
            starts,
            excess,
            len: text.len(),
        }
    }

    /// The number of lines: one more than the number of line terminators.
    pub fn lines(&self) -> usize {
        self.starts.len()
    }

    /// UTF-16 code units of the text before `byte`.
    fn units(&self, byte: usize) -> usize {
        let i = self.excess.partition_point(|&(end, _)| end <= byte);
        byte - if i == 0 { 0 } else { self.excess[i - 1].1 }
    }

    /// The line and UTF-16 character of a byte offset, which is clamped to
    /// the end of the text.
    pub fn position(&self, byte: usize) -> (usize, usize) {
        let byte = byte.min(self.len);
        let line = self.starts.partition_point(|&s| s <= byte) - 1;
        (line, self.units(byte) - self.units(self.starts[line]))
    }

    /// The bytes of line `line` without its terminator.
    fn line_range(&self, text: &str, line: usize) -> (usize, usize) {
        let start = self.starts[line];
        let mut end = self.starts.get(line + 1).copied().unwrap_or(self.len);
        let b = text.as_bytes();
        if end > start && b[end - 1] == b'\n' {
            end -= 1;
        }
        if end > start && b[end - 1] == b'\r' {
            end -= 1;
        }
        (start, end)
    }

    /// The byte offset of a position, as the protocol resolves it: a line
    /// past the last one means the end of the text, and a character past
    /// the end of its line means the end of that line. A character that
    /// falls between the two code units of a surrogate pair means the start
    /// of that character. `text` is the text the index was built from.
    pub fn offset(&self, text: &str, line: usize, character: usize) -> usize {
        if line >= self.starts.len() {
            return self.len;
        }
        let (start, end) = self.line_range(text, line);
        let mut units = 0;
        for (i, c) in text[start..end].char_indices() {
            units += c.len_utf16();
            if units > character {
                return start + i;
            }
        }
        end
    }

    /// Like [`LineIndex::offset`], but `None` for a position outside the
    /// text: a line past the last or a character past the end of its line.
    pub fn exact_offset(&self, text: &str, line: usize, character: usize) -> Option<usize> {
        if line >= self.starts.len() {
            return None;
        }
        let (start, end) = self.line_range(text, line);
        let offset = self.offset(text, line, character);
        (self.units(offset) - self.units(start) == character && offset <= end).then_some(offset)
    }
}

#[cfg(test)]
mod tests {
    use super::LineIndex;

    #[test]
    fn positions_count_utf16_units_per_line() {
        let text = "a\u{e9}\u{1f4a1}b\r\nx\ry\n\u{20ac}z";
        let index = LineIndex::new(text);
        assert_eq!(index.lines(), 4);
        // 'b' follows a 2-byte and a 4-byte character: 1 + 1 + 2 units.
        let b = text.find('b').unwrap();
        assert_eq!(index.position(b), (0, 4));
        assert_eq!(index.offset(text, 0, 4), b);
        // Inside the surrogate pair: the start of the character.
        assert_eq!(index.offset(text, 0, 3), b - 4);
        assert_eq!(index.exact_offset(text, 0, 3), None);
        // Past the end of a line: before its terminator.
        assert_eq!(index.offset(text, 0, 99), b + 1);
        assert_eq!(index.exact_offset(text, 0, 99), None);
        assert_eq!(index.position(text.find('y').unwrap()), (2, 0));
        let z = text.find('z').unwrap();
        assert_eq!(index.position(z), (3, 1));
        assert_eq!(index.offset(text, 3, 1), z);
        assert_eq!(index.offset(text, 9, 0), text.len());
        assert_eq!(index.position(text.len() + 5), (3, 2));
    }
}
