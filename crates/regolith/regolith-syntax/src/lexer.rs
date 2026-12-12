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
            Self::Whitespace | Self::Newline | Self::Comment | Self::DocComment | Self::InnerDocComment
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

/// Lex `src` into tokens whose texts concatenate to `src`.
pub fn lex(src: &str) -> Vec<Token> {
    let _ = src;
    todo!("lexer")
}
