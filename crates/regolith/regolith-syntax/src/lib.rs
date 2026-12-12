//! `regolith-syntax` (layer L2): the one lexer, lossless CST, AST lowering, keyword tables, `fmt`, the K7 semantic-hash normaliser.
//!
//! Specified by lithos 14.1 (interface contract IC-LEX, IC-CST, IC-AST, IC-FRONTEND, task T08, T09); its edges are the rows of lithos 14.2.2. Toolchain 0.1.
//! Implemented so far: the lexer of lithos 3.2 ([`lex`]), byte spans and `line:col` positions
//! ([`LineIndex`]), the keyword tables of `registry/keywords.tsv` ([`KeywordTable`]) and the
//! generic entry/block parser of the shared grammar ([`parse`]): a lossless CST of entries,
//! blocks and bracket groups (`print(parse(b)) == b`). The full PEG of `grammar.ebnf.md`
//! (expressions, clauses, refusal productions, CST checks) is not implemented yet.

mod cst;
mod diag;
mod keywords;
mod lexer;
mod parser;
mod pos;

pub use cst::{Delim, Element, EntryKind, Node, NodeKind};
pub use diag::Diagnostic;
pub use keywords::{KeywordTable, Position, Product};
pub use lexer::{Token, TokenKind, lex};
pub use parser::{Parse, parse, parse_with};
pub use pos::{LineCol, LineIndex, Span};
