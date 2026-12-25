//! The one lexer (lithos 3.2): lossless, never fails; bytes outside the lexical table and
//! refused strings become [`TokenKind::Error`] tokens (`R10101 lexical_invalid`).

use crate::pos::Span;

/// The class of a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenKind {
    /// Spaces and TABs.
    Whitespace,
    /// LF, or CR LF.
    Newline,
    /// `// ..` (also `//~ ..`), up to the line end.
    Comment,
    /// `/// ..`, documents the next item.
    DocComment,
    /// `//! ..`, documents the enclosing scope.
    InnerDocComment,
    /// A word (`WORD`, `_` and `_x` included; after `.`, a `MEMBER` that starts with a digit).
    Word,
    /// A decimal literal with its glued unit suffix or `[unit_expr]`.
    Number,
    /// `0x..` pattern literal.
    Hex,
    /// `0b..` pattern literal.
    Bin,
    /// `CODE`: four or five digits with a leading zero (`0402`).
    Code,
    /// A refused leading zero (`007`, `refuse_zero`): `R10101 lexical_invalid` at parse.
    BadNumber,
    /// `DATE`, only directly after `@`.
    Date,
    /// A string the Strings row of 3.2 accepts.
    String,
    /// An operator or bracket.
    Punct,
    /// A printable byte that starts no token (`'`, a backtick): `R10201 syntax_unexpected`.
    Unknown,
    /// An error token: `R10101 lexical_invalid`.
    Error,
}

impl TokenKind {
    /// True for whitespace, line ends and comments.
    pub const fn is_trivia(self) -> bool {
        matches!(
            self,
            Self::Whitespace
                | Self::Newline
                | Self::Comment
                | Self::DocComment
                | Self::InnerDocComment
        )
    }
}

/// A token: its kind and span; the text is the span of the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Token {
    /// Token class.
    pub kind: TokenKind,
    /// Bytes covered.
    pub span: Span,
}

impl Token {
    /// The token's text in `src`.
    pub fn text(self, src: &str) -> &str {
        self.span.text(src)
    }
}

/// Operators and brackets, longest first (grammar.ebnf.md terminals).
const PUNCTS: &[&str] = &[
    "#![", "..=", "+/-", "<->", "+|=", "-|=", "*|=", "+%=", "-%=", "#[", "#(", "==", "!=", "<=",
    ">=", "->", "=>", ":=", "+=", "-=", "*=", "..", "++", "|>", "!>", "<<", ">>", "+|", "-|", "*|",
    "+%", "-%", "+!", "-!", "*!", "/_", "/^", "/~", "/!", "/|", ".*", "./", "{", "}", "(", ")",
    "[", "]", ",", ";", ":", ".", "=", "<", ">", "+", "-", "*", "/", "%", "&", "|", "^", "~", "!",
    "?", "@", "$", "#",
];

/// The words that are never names (grammar.ebnf.md `KW`).
pub(crate) const KW: &[&str] = &[
    "and", "or", "not", "in", "before", "after", "implies", "true", "false", "none", "auto", "use",
    "let", "const", "orelse", "catch", "try", "else", "within",
];

const fn is_word_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

const fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// A byte of the lexical table outside strings: printable ASCII, TAB, LF (CR is handled apart).
const fn in_table(b: u8) -> bool {
    matches!(b, 0x20..=0x7E | b'\t' | b'\n')
}

struct Lexer<'a> {
    src: &'a str,
    b: &'a [u8],
    i: usize,
    out: Vec<Token>,
    /// Index in `out` of the last non-trivia token.
    last_sig: Option<usize>,
}

impl Lexer<'_> {
    fn at(&self, k: usize) -> u8 {
        self.b.get(self.i + k).copied().unwrap_or(0)
    }

    fn push(&mut self, kind: TokenKind, end: usize) {
        let span = Span::new(off(self.i), off(end));
        if !kind.is_trivia() {
            self.last_sig = Some(self.out.len());
        }
        self.out.push(Token { kind, span });
        self.i = end;
    }

    /// The last significant token's text when it ends exactly here (no trivia between).
    fn glued_prev(&self) -> Option<&str> {
        let t = self.out[self.last_sig?];
        (t.span.end as usize == self.i).then(|| t.text(self.src))
    }

    fn run(&self, mut j: usize, f: impl Fn(u8) -> bool) -> usize {
        while j < self.b.len() && f(self.b[j]) {
            j += 1;
        }
        j
    }

    /// One char (not byte) past `j`.
    fn next_char(&self, j: usize) -> usize {
        let mut k = j + 1;
        while k < self.b.len() && !self.src.is_char_boundary(k) {
            k += 1;
        }
        k
    }

    fn step(&mut self) {
        let c = self.at(0);
        let i = self.i;
        match c {
            b' ' | b'\t' => {
                let e = self.run(i, |b| b == b' ' || b == b'\t');
                self.push(TokenKind::Whitespace, e);
            }
            b'\n' => self.push(TokenKind::Newline, i + 1),
            b'\r' if self.at(1) == b'\n' => self.push(TokenKind::Newline, i + 2),
            b'/' if self.at(1) == b'/' => self.comment(),
            b'"' => self.string(),
            b'0'..=b'9' => {
                if self.glued_prev() == Some(".") {
                    let e = self.run(i, is_word_byte);
                    self.push(TokenKind::Word, e);
                } else if self.glued_prev() == Some("@") && self.date().is_some() {
                    let e = self.date().unwrap_or(i + 1);
                    self.push(TokenKind::Date, e);
                } else {
                    self.number();
                }
            }
            _ if is_word_start(c) => {
                let e = self.run(i, is_word_byte);
                self.push(TokenKind::Word, e);
            }
            _ if in_table(c) => {
                let rest = &self.src[i..];
                if let Some(p) = PUNCTS.iter().find(|p| rest.starts_with(**p)) {
                    self.push(TokenKind::Punct, i + p.len());
                } else {
                    self.push(TokenKind::Unknown, i + 1);
                }
            }
            _ => {
                // a run of bytes outside the table (non-ASCII, control, DEL, a CR not before LF)
                let mut e = i;
                while e < self.b.len() {
                    let b = self.b[e];
                    let bad = !(in_table(b) || (b == b'\r' && self.b.get(e + 1) == Some(&b'\n')));
                    if !bad {
                        break;
                    }
                    e = self.next_char(e);
                }
                self.push(TokenKind::Error, e);
            }
        }
    }

    fn comment(&mut self) {
        let kind = if self.at(2) == b'/' {
            TokenKind::DocComment
        } else if self.at(2) == b'!' {
            TokenKind::InnerDocComment
        } else {
            TokenKind::Comment
        };
        self.comment_body(kind);
    }

    /// Comment text up to the line end; a byte outside the table splits it into an error token
    /// and a `Comment` continuation.
    fn comment_body(&mut self, kind: TokenKind) {
        let start = self.i;
        let e = self.run(start, |b| b != b'\n' && b != b'\r' && in_table(b));
        if e > start {
            self.push(kind, e);
        }
        let c = self.at(0);
        if self.i >= self.b.len() || c == b'\n' || (c == b'\r' && self.at(1) == b'\n') {
            return;
        }
        let mut j = self.i;
        while j < self.b.len() {
            let b = self.b[j];
            if b == b'\n' || (b == b'\r' && self.b.get(j + 1) == Some(&b'\n')) || in_table(b) {
                break;
            }
            j = self.next_char(j);
        }
        self.push(TokenKind::Error, j);
        self.comment_body(TokenKind::Comment);
    }

    fn date(&self) -> Option<usize> {
        let d = |k: usize| self.b.get(self.i + k).is_some_and(u8::is_ascii_digit);
        if !((0..4).all(d) && self.at(4) == b'-' && d(5) && d(6)) {
            return None;
        }
        let mut e = 7;
        if self.at(7) == b'-' && d(8) && d(9) {
            e = 10;
        }
        (!is_word_byte(self.at(e))).then_some(self.i + e)
    }

    fn digits_grouped(&self, j: usize, f: impl Fn(u8) -> bool + Copy) -> usize {
        let mut e = self.run(j, f);
        while self.b.get(e) == Some(&b'_') && self.b.get(e + 1).is_some_and(|b| f(*b)) {
            e = self.run(e + 1, f);
        }
        e
    }

    fn number(&mut self) {
        let i = self.i;
        let (c0, c1) = (self.at(0), self.at(1));
        if c0 == b'0' && (c1 == b'x' || c1 == b'b') {
            let f: fn(u8) -> bool = if c1 == b'x' {
                |b: u8| b.is_ascii_hexdigit()
            } else {
                |b| b == b'0' || b == b'1'
            };
            if self.b.get(i + 2).is_some_and(|b| f(*b)) {
                let e = self.digits_grouped(i + 2, f);
                self.push(
                    if c1 == b'x' {
                        TokenKind::Hex
                    } else {
                        TokenKind::Bin
                    },
                    e,
                );
                return;
            }
        }
        let int_end = self.run(i, |b| b.is_ascii_digit());
        if c0 == b'0' && int_end > i + 1 {
            let n = int_end - i;
            let next = self.b.get(int_end).copied().unwrap_or(0);
            if (n == 4 || n == 5) && !(is_word_byte(next) || next == b'.') {
                self.push(TokenKind::Code, int_end);
            } else {
                let e = self.run(int_end, |b| b.is_ascii_digit() || b == b'_');
                self.push(TokenKind::BadNumber, e);
            }
            return;
        }
        let mut e = self.digits_grouped(i, |b| b.is_ascii_digit());
        if self.b.get(e) == Some(&b'.') && self.b.get(e + 1).is_some_and(u8::is_ascii_digit) {
            e = self.digits_grouped(e + 1, |b| b.is_ascii_digit());
        }
        if matches!(self.b.get(e), Some(b'e' | b'E')) {
            let mut k = e + 1;
            if matches!(self.b.get(k), Some(b'+' | b'-')) {
                k += 1;
            }
            if self.b.get(k).is_some_and(u8::is_ascii_digit) {
                e = self.run(k, |b| b.is_ascii_digit());
            }
        }
        // unit: `[unit_expr]`, `%`, or a glued word
        match self.b.get(e) {
            Some(b'[') if self.revision_digits(i) => {}
            Some(b'[') => {
                if let Some(close) = self.unit_bracket(e) {
                    e = close;
                }
            }
            Some(b'%') => e += 1,
            Some(b) if b.is_ascii_alphabetic() => e = self.run(e, is_word_byte),
            _ => {}
        }
        self.push(TokenKind::Number, e);
    }

    /// True when the digits at `i` follow an `@` that is glued to a name on its left and to the
    /// digits on its right (`Dev@2[Open]`): a revision number, so a `[` after it is not a unit.
    fn revision_digits(&self, i: usize) -> bool {
        let Some(at) = self.last_sig else {
            return false;
        };
        let t = self.out[at];
        t.span.end as usize == i
            && t.text(self.src) == "@"
            && at > 0
            && self.out[at - 1].kind == TokenKind::Word
            && self.out[at - 1].span.end == t.span.start
    }

    /// The end (past `]`) of a `[unit_expr]` starting at `open`, if it looks like one.
    fn unit_bracket(&self, open: usize) -> Option<usize> {
        let first = *self.b.get(open + 1)?;
        let starts = first.is_ascii_alphabetic()
            || first == b'('
            || first == b'%'
            || (first == b'1' && matches!(self.b.get(open + 2), Some(b'/' | b'*')));
        if !starts {
            return None;
        }
        let mut j = open + 1;
        while let Some(&b) = self.b.get(j) {
            match b {
                b']' => return Some(j + 1),
                b'a'..=b'z'
                | b'A'..=b'Z'
                | b'0'..=b'9'
                | b'_'
                | b'%'
                | b'*'
                | b'/'
                | b'^'
                | b'('
                | b')'
                | b'-' => j += 1,
                _ => return None,
            }
        }
        None
    }

    /// `"..."`; a refused string (unclosed on its line, bad escape, stray brace, lone CR) is one
    /// error token, ending at its closing `"` or before the line end.
    fn string(&mut self) {
        let mut j = self.i + 1;
        let mut ok = true;
        loop {
            let Some(&b) = self.b.get(j) else {
                self.push(TokenKind::Error, j);
                return;
            };
            match b {
                b'"' => {
                    self.push(
                        if ok {
                            TokenKind::String
                        } else {
                            TokenKind::Error
                        },
                        j + 1,
                    );
                    return;
                }
                b'\n' => {
                    self.push(TokenKind::Error, j);
                    return;
                }
                b'\r' if self.b.get(j + 1) == Some(&b'\n') => {
                    self.push(TokenKind::Error, j);
                    return;
                }
                b'\r' | b'}' => {
                    ok = false;
                    j += 1;
                }
                b'\\' => match self.b.get(j + 1) {
                    Some(b'"' | b'\\' | b'n' | b'r' | b't' | b'0' | b'{' | b'}') => j += 2,
                    Some(b'x')
                        if self.b.get(j + 2).is_some_and(u8::is_ascii_hexdigit)
                            && self.b.get(j + 3).is_some_and(u8::is_ascii_hexdigit) =>
                    {
                        j += 4;
                    }
                    _ => {
                        ok = false;
                        j += 1;
                    }
                },
                b'{' => {
                    if let Some(e) = self.interpolation(j) {
                        j = e;
                    } else {
                        ok = false;
                        j += 1;
                    }
                }
                _ => j = self.next_char(j),
            }
        }
    }

    /// The end (past `}`) of an interpolation `{name(.member)*(:spec)?}` at `open`.
    fn interpolation(&self, open: usize) -> Option<usize> {
        let b = self.b;
        let mut j = open + 1;
        if !b.get(j)?.is_ascii_lowercase() {
            return None;
        }
        let name_end = self.run(j, |c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_'
        });
        let name = &self.src[j..name_end];
        j = name_end;
        if KW.contains(&name) && matches!(b.get(j), Some(b'.' | b':' | b'}')) {
            return None;
        }
        while b.get(j) == Some(&b'.') {
            let e = self.run(j + 1, is_word_byte);
            if e == j + 1 {
                return None;
            }
            j = e;
        }
        if b.get(j) == Some(&b':') {
            let e = self.run(j + 1, |c| {
                c.is_ascii_alphanumeric() || b"_%.[]()*/^-".contains(&c)
            });
            if e == j + 1 {
                return None;
            }
            j = e;
        }
        (b.get(j) == Some(&b'}')).then_some(j + 1)
    }
}

fn off(i: usize) -> u32 {
    u32::try_from(i).expect("source under 4 GiB")
}

/// Lex `src` into tokens whose texts concatenate to `src`; never fails.
///
/// # Panics
///
/// Panics when `src` is 4 GiB or longer.
pub fn lex(src: &str) -> Vec<Token> {
    let mut lx = Lexer {
        src,
        b: src.as_bytes(),
        i: 0,
        out: Vec::new(),
        last_sig: None,
    };
    while lx.i < lx.b.len() {
        lx.step();
    }
    lx.out
}
