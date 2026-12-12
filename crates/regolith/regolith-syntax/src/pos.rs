//! Byte spans and `line:col` positions (diagnostics print `line:col`, CANON K30).

use std::fmt;

/// A half-open byte range `start..end` into one source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Span {
    /// First byte.
    pub start: u32,
    /// One past the last byte.
    pub end: u32,
}

impl Span {
    /// The span `start..end`.
    pub const fn new(start: u32, end: u32) -> Self {
        Self { start, end }
    }

    /// Length in bytes.
    pub const fn len(self) -> u32 {
        self.end - self.start
    }

    /// True when the span covers no byte.
    pub const fn is_empty(self) -> bool {
        self.start == self.end
    }

    /// The text this span covers in `src`.
    ///
    /// # Panics
    ///
    /// Panics when the span is not a char-boundary range of `src`.
    pub fn text(self, src: &str) -> &str {
        &src[self.start as usize..self.end as usize]
    }
}

/// A 1-based line and column; the column counts chars, so a TAB is one column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LineCol {
    /// 1-based line.
    pub line: u32,
    /// 1-based column in chars.
    pub col: u32,
}

impl fmt::Display for LineCol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { line, col } = *self;
        write!(f, "{line}:{col}")
    }
}

/// Maps byte offsets of one source text to `line:col`.
#[derive(Debug, Clone)]
pub struct LineIndex {
    starts: Vec<u32>,
    src: String,
}

impl LineIndex {
    /// Index the line starts of `src` (a line ends at LF; a CR before LF belongs to its line).
    ///
    /// # Panics
    ///
    /// Panics when `src` is 4 GiB or longer.
    pub fn new(src: &str) -> Self {
        let mut starts = vec![0];
        for (i, b) in src.bytes().enumerate() {
            if b == b'\n' {
                starts.push(u32::try_from(i + 1).expect("source under 4 GiB"));
            }
        }
        Self {
            starts,
            src: src.to_owned(),
        }
    }

    /// The `line:col` of byte `offset`; an offset past the end is clamped to the end.
    pub fn line_col(&self, offset: u32) -> LineCol {
        let offset = offset.min(u32::try_from(self.src.len()).unwrap_or(u32::MAX));
        let line = match self.starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let start = self.starts[line] as usize;
        let mut end = offset as usize;
        while !self.src.is_char_boundary(end) {
            end -= 1;
        }
        let col = self.src[start..end].chars().count();
        LineCol {
            line: u32::try_from(line + 1).unwrap_or(u32::MAX),
            col: u32::try_from(col + 1).unwrap_or(u32::MAX),
        }
    }
}
