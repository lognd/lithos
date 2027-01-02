//! The test items of a member's `tests/` sources, read for the `qz test` runner (quartzite 28.3,
//! lithos 11.2; decision N14-L474).
//!
//! A test source is lexed, parsed and lowered by the caller. This reads each `test` item's header
//! (`test <name> [for <subject>] [runs [<level>, ..]] [forall ..] [expects <slug>] [skip ..] { .. }`)
//! and the statement heads of its body by token tree. It resolves no name, reads no value and runs
//! nothing: whether a test can be executed is the runner's question, and this crate holds only the
//! reading. A header it does not know is kept as written (the runner refuses what it does not
//! know, it never guesses).

use regolith_syntax::{Delim, KeywordTable, LineIndex, Product, lower, parse};

use crate::items::{Tt, entry_trees, word};
use crate::types::File;

/// What a test says about being skipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipKind {
    /// No `skip` clause: the test is to run.
    No,
    /// `skip assumed(..)`: a counted waiver, the test is not run (28.3).
    Waived,
    /// `skip` without `assumed(..)`: `T10101 skip_without_waiver`.
    Unwaived,
}

/// One `test` item as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestRow {
    /// The source path.
    pub file: String,
    /// The line of the `test` word, from 1.
    pub line: u32,
    /// The column of the `test` word, from 1.
    pub col: u32,
    /// The test's name.
    pub name: String,
    /// The head word of each level of `runs [..]` (`sim`, `twin`, `bench`); `["sim"]` when there is
    /// no `runs` clause (lithos 11.2: the default is `[sim]`).
    pub levels: Vec<String>,
    /// The `skip` clause.
    pub skip: SkipKind,
    /// The test carries `expects <slug>`: a refusal fixture, decided by the compiler.
    pub fixture: bool,
    /// The number of `expect` statements of the body, nested blocks included.
    pub expects: usize,
    /// The statement heads of the body that are not `expect` (`world`, `drive`, `fault`, `let`,
    /// `var`, `const`, `latent`, `forall`, `step`, ..), each once, in first-seen order.
    pub uses: Vec<String>,
}

/// The `test` items of `tests`, in source order. A source that does not parse is not read (the
/// caller refuses it first).
// frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_test_plan_signature_is_the_frozen_one
// frob:tests crates/quartzite/quartzite-front/tests/testplan.rs::each_test_item_is_read_with_its_header_and_body_heads
pub fn read_tests(tests: &[File<'_>]) -> Vec<TestRow> {
    let mut out = Vec::new();
    for t in tests {
        let Ok(text) = std::str::from_utf8(t.bytes) else {
            continue;
        };
        let q = Some(Product::Quartzite);
        let p = parse(text, q);
        if !p.diagnostics.is_empty()
            || !lower(text, &p.cst, q, KeywordTable::builtin()).1.is_empty()
        {
            continue;
        }
        let index = LineIndex::new(text);
        for n in p.cst.entries() {
            let ts = entry_trees(n, text);
            if ts.first().and_then(|t| word(t, text)) != Some("test") {
                continue;
            }
            let Some(name) = ts.get(1).and_then(|t| word(t, text)) else {
                continue;
            };
            let at = index.line_col(ts[0].span().start);
            let mut row = TestRow {
                file: t.path.to_owned(),
                line: at.line,
                col: at.col,
                name: name.to_owned(),
                levels: vec!["sim".to_owned()],
                skip: SkipKind::No,
                fixture: false,
                expects: 0,
                uses: Vec::new(),
            };
            header(&ts, text, &mut row);
            if let Some(Tt::Block(body)) = ts.last() {
                scan(body, text, &mut row);
            }
            out.push(row);
        }
    }
    out
}

/// The clauses between the name and the body.
fn header(ts: &[Tt<'_>], text: &str, row: &mut TestRow) {
    let mut i = 2;
    while i < ts.len() {
        match word(&ts[i], text) {
            Some("runs") => {
                if let Some(Tt::Group(Delim::Bracket, inner, _)) = ts.get(i + 1) {
                    row.levels = inner
                        .iter()
                        .enumerate()
                        .filter(|(k, _)| {
                            *k == 0 || matches!(&inner[k - 1], Tt::Tok(t) if t.text(text) == ",")
                        })
                        .filter_map(|(_, t)| word(t, text).map(str::to_owned))
                        .collect();
                    i += 1;
                }
            }
            Some("expects") => row.fixture = true,
            Some("skip") => {
                row.skip = if ts.get(i + 1).and_then(|t| word(t, text)) == Some("assumed") {
                    SkipKind::Waived
                } else {
                    SkipKind::Unwaived
                };
            }
            _ => {}
        }
        i += 1;
    }
}

/// The statement heads of a body, nested blocks included.
fn scan(body: &regolith_syntax::Node, text: &str, row: &mut TestRow) {
    for e in body.entries() {
        let ts = entry_trees(e, text);
        let Some(head) = ts.first().and_then(|t| word(t, text)) else {
            continue;
        };
        if head == "expect" {
            row.expects += 1;
        } else if !row.uses.iter().any(|u| u == head) {
            row.uses.push(head.to_owned());
        }
        if let Some(Tt::Block(b)) = ts.last() {
            scan(b, text, row);
        }
    }
}
