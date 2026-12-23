//! `regolith-syntax` (layer L2): the one lexer, lossless CST, AST lowering, keyword tables, `fmt`, the K7 semantic-hash normaliser.
//!
//! Specified by lithos 14.1 (interface contract IC-LEX, IC-CST, IC-AST, IC-FRONTEND, task T08, T09); its edges are the rows of lithos 14.2.2. Toolchain 0.1.
//! Implemented so far: the lexer of lithos 3.2 ([`lex`]), byte spans and `line:col` positions
//! ([`LineIndex`]), the keyword tables of `registry/keywords.tsv` ([`KeywordTable`]), the
//! generic entry/block parser of the shared grammar ([`parse`]): a lossless CST of entries,
//! blocks and bracket groups (`print(parse(b)) == b`), and over it the stage-1 checks: the
//! expressions and precedence of rule X7 ([`parse_expression`]), the refusal productions
//! `refuse_reserved`, `refuse_foreign`, `refuse_head` (near miss), `refuse_andor`,
//! `refuse_bitmix`, `refuse_chain`, `refuse_temporal_mix`, `refuse_unit_parens`,
//! `refuse_elab_empty`, `refuse_arg_order`, `refuse_underscore`, `refuse_compound`,
//! `refuse_dot_number`, and CST checks 10 (bare SI prefix) and 12 (operator trivia); the
//! lexical-table report `R10107 line_end_or_tab_noncanonical`; AST lowering ([`lower`]: items,
//! names, bodies with their registered body kind, directives, `#[allow]` waivers, docs, `use`
//! headers, spans) with rule T (`R10211 terminator_mismatch`, the code-body `key: value`
//! refusal) and the kernel directive table of 3.2.2 (`R10202 directive_unknown` on a qualifier
//! naming no language, `R10203 directive_target_invalid`); [`fmt`], the canonical layout over the
//! CST (trivia, hex case, digit groups, the `;` after a declaration body; see its module for the
//! forms not applied yet); the CANON K7 normaliser over expressions ([`semantic_sexp`],
//! [`semantic_hash`], with a [`ResolveCtx`]; items and the K7 Fallback rule are not covered).
//! Not implemented yet: the entry tails and clauses of the PEG (so a refusal the generic parse
//! cannot see, for example `refuse_clause`, is not raised), the Refusals step-3 farthest-failure
//! selection (each check reports at its own refusal start), step-6 product spelling codes, CST
//! checks 1 (declared-name case), 5, 6, 7, 11 and 13, per-language directive tables (no
//! registry lists them), rule T on bodies the registry does not fix (see [`lower`]), the
//! `LayoutTable` and `ProfileVersion` arguments of IC-CST/IC-AST, `parse_term`, `register`/`FrontEnd`. `R25415 interval_half_open_quantity`
//! is a stage-2 type-spine code (it needs the quantity's type), so `regolith-tir`'s.

mod ast;
mod check;
mod cst;
mod diag;
mod expr;
mod fmt;
mod keywords;
mod lexer;
mod parser;
mod pos;
mod semantic;
mod states;

pub use ast::{Ast, AstEntry, Body, Directive, UseHeader, Waiver, lower};
pub use cst::{Delim, Element, EntryKind, Node, NodeKind};
pub use diag::{Diagnostic, Level, SYNTAX_CODES};
pub use expr::{Expr, OpGroup, parse_expression};
pub use fmt::fmt;
pub use keywords::{BodyKind, KeywordTable, Position, Product};
pub use lexer::{Token, TokenKind, lex};
pub use parser::{Parse, parse, parse_with};
pub use pos::{LineCol, LineIndex, Span};
pub use regolith_hash::{Sexp, Sha256};
pub use semantic::{NormaliseError, Resolution, ResolveCtx, semantic_hash, semantic_sexp};
