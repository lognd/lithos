//! The generic entry/block parser of the shared grammar (grammar.ebnf.md `file`, `entry`,
//! `brace`, `attr`, `inner_attr`, `sep`).

use crate::cst::Node;
use crate::diag::Diagnostic;
use crate::keywords::{KeywordTable, Product};

/// The result of a parse: the lossless CST and the stage-1 diagnostics in source order.
#[derive(Debug, Clone)]
pub struct Parse {
    /// The `File` node.
    pub cst: Node,
    /// Findings, sorted by start offset.
    pub diagnostics: Vec<Diagnostic>,
}

/// Parse `src`, classifying entries with the built-in keyword table for `product`.
pub fn parse(src: &str, product: Option<Product>) -> Parse {
    parse_with(src, product, KeywordTable::builtin())
}

/// Parse `src` with an explicit keyword table.
pub fn parse_with(src: &str, product: Option<Product>, table: &KeywordTable) -> Parse {
    let _ = (src, product, table);
    todo!("parser")
}
