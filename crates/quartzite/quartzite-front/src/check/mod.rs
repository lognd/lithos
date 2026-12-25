//! Stages 1 and 2: parse, lower, resolve and type one program (package WP-F2).
//!
//! Order: every source is parsed and lowered (stage 1; an error finding stops the program), the
//! `use` lines are checked against the board binding, the items are read into one scope (N14-L443) (a form outside the
//! subset is `FrontDefect::UnsupportedAt`, located, N14-L417; a name that does not resolve is `R20201
//! name_unresolved`), and the lowered file is typed by `regolith-tir` (IC-TIR).
//! The board carry reaches `resolve_and_type` through [`Board::fact_base`] (N14-L414).

use regolith_diag::Symbol;
use regolith_syntax::{Ast, KeywordTable, Level, LineIndex, Node, Product, lower, parse};
use regolith_tir::Tir;

use crate::board::Board;
use crate::facts::FactDb;
use crate::items::{Rd, Reading};
use crate::types::{Ceilings, Checked, File, FrontDefect, FrontFailure, Refusal};

/// Parse, lower, `resolve_and_type` and read the items of a program.
///
/// # Errors
/// [`FrontFailure::User`] holds registered codes only (`R10214 other_language_word`,
/// `R20201 name_unresolved`, `Q07009 hardware_absent`, `Q07216 decision_startup_identity_missing`,
/// `R26344 waiver_ceiling_exceeded`, the policy rows of 27.5 and their kin); a form outside the
/// subset is `FrontDefect::UnsupportedAt` naming it with its file, line and column.
// frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_check_program_signature_is_the_frozen_one
// frob:tests crates/quartzite/quartzite-front/tests/items.rs::each_form_outside_the_subset_is_unsupported_naming_it
// frob:tests crates/quartzite/quartzite-front/tests/items.rs::an_unknown_board_name_is_r20201
// frob:tests crates/quartzite/quartzite-front/tests/items.rs::blinky_reads_to_its_typed_items
pub fn check_program(
    program: &Symbol,
    sources: &[File<'_>],
    board: &Board,
    facts: &FactDb,
) -> Result<Checked, FrontFailure> {
    check_program_under(program, sources, board, facts, None)
}

/// [`check_program`] in a workspace whose root manifest writes these `[policy]` ceilings (lithos
/// 10.2 Policy homes and precedence; decisions N14-L356, N14-L438): a source key loosened past
/// its ceiling is `M00128 policy_exceeds_workspace` at its entry, and a ceiling the source does
/// not write is the workspace's. `None`: a program with no manifest.
///
/// # Errors
/// As [`check_program`].
// frob:tests crates/quartzite/qz/tests/wp_r_findings.rs::a_source_key_past_its_ceiling_is_m00128_at_the_entry
pub fn check_program_under(
    program: &Symbol,
    sources: &[File<'_>],
    board: &Board,
    facts: &FactDb,
    ceilings: Option<&Ceilings>,
) -> Result<Checked, FrontFailure> {
    if sources.is_empty() {
        return Err(FrontFailure::Defect(FrontDefect::Unsupported(
            "a program of 0 source files".to_owned(),
        )));
    }
    let (mut files, mut errors) = (Vec::new(), Vec::new());
    for source in sources {
        let read = match std::str::from_utf8(source.bytes) {
            Ok(src) => stage1(source.path, src).map(|(cst, ast)| (source.path, src, cst, ast)),
            Err(e) => Err(not_utf8(source, e.valid_up_to())),
        };
        match read {
            Ok(f) => files.push(f),
            Err(FrontFailure::User(mut ds)) => errors.append(&mut ds),
            Err(d) => return Err(d),
        }
    }
    if !errors.is_empty() {
        return Err(FrontFailure::User(errors));
    }
    let mut bound = None;
    for (path, src, _, ast) in &files {
        if let Some(alias) = use_alias(ast, board, path, src)? {
            bound.get_or_insert((alias, ast));
        }
    }
    let (path, src, ..) = &files[0];
    let Some((alias, used)) = bound else {
        return Err(use_refusal(
            path,
            src,
            regolith_syntax::Span::new(0, 0),
            "a program of 0 `use` lines; this toolchain reads one, \
             `use cuprite:<board>@<rev>.board_netlist as <alias>;`"
                .to_owned(),
        ));
    };
    let mut rd = Rd::new(path, src, board, facts);
    rd.alias = Some(alias);
    rd.ceilings = ceilings.cloned();
    let mut reading = Reading::new();
    for (path, src, cst, _) in &files {
        rd.enter(path, src);
        reading
            .read_file(&mut rd, cst)
            .map_err(FrontFailure::Defect)?;
    }
    let items = reading.finish(&mut rd)?;
    let tir = typed(used, board)?;
    Ok(Checked {
        program: program.clone(),
        tir,
        items,
    })
}

/// `R10101 lexical_invalid` at the first byte that is not UTF-8 (lithos 3.2, Encoding): a user's
/// mistake in a source, never a tool defect.
fn not_utf8(source: &File<'_>, valid: usize) -> FrontFailure {
    let head = source
        .bytes
        .get(..valid)
        .and_then(|b| std::str::from_utf8(b).ok())
        .unwrap_or_default();
    let at = LineIndex::new(head).line_col(u32::try_from(head.len()).unwrap_or(u32::MAX));
    let d = regolith_diag::Diagnostic::new("R10101".parse().expect("a registered literal code"))
        .span(regolith_diag::Span {
            file: source.path.to_owned(),
            line: at.line,
            col: at.col,
            end_line: at.line,
            end_col: at.col + 1,
        })
        .note("a byte that is not UTF-8; delete it or save the file as UTF-8".to_owned());
    FrontFailure::User(vec![d])
}

/// Parse and lower one file; its error findings are the program's stage 1 failure.
fn stage1(path: &str, src: &str) -> Result<(Node, Ast), FrontFailure> {
    let q = Some(Product::Quartzite);
    let p = parse(src, q);
    let index = LineIndex::new(src);
    let errors: Vec<_> = p
        .diagnostics
        .iter()
        .filter(|d| d.level() == Level::Error)
        .map(|d| d.to_diag(path, &index))
        .collect();
    if !errors.is_empty() {
        return Err(FrontFailure::User(errors));
    }
    let (ast, found) = lower(src, &p.cst, q, KeywordTable::builtin());
    let errors: Vec<_> = found
        .iter()
        .filter(|d| d.level() == Level::Error)
        .map(|d| d.to_diag(path, &index))
        .collect();
    if !errors.is_empty() {
        return Err(FrontFailure::User(errors));
    }
    Ok((p.cst, ast))
}

/// A located refusal of a `use` line.
fn use_refusal(path: &str, src: &str, s: regolith_syntax::Span, what: String) -> FrontFailure {
    let index = LineIndex::new(src);
    let (a, b) = (index.line_col(s.start), index.line_col(s.end));
    FrontFailure::Defect(FrontDefect::UnsupportedAt(Refusal {
        form: "use".to_owned(),
        span: regolith_diag::Span {
            file: path.to_owned(),
            line: a.line,
            col: a.col,
            end_line: b.line,
            end_col: b.col,
        },
        what,
    }))
}

/// The alias of the `use` line of one file, if it writes one:
/// `use cuprite:<board>@<rev>.board_netlist as <a>;`, the alias the board was bound to.
fn use_alias(
    ast: &Ast,
    board: &Board,
    path: &str,
    src: &str,
) -> Result<Option<String>, FrontFailure> {
    let at = |s, what| Err(use_refusal(path, src, s, what));
    let uses: Vec<_> = ast
        .entries
        .iter()
        .filter_map(|e| e.use_header.as_ref())
        .collect();
    let u = match uses.as_slice() {
        [] => return Ok(None),
        [u] => u,
        [_, second, ..] => {
            return at(
                second.span,
                format!(
                    "a program of {} `use` lines; this toolchain reads one, \
                     `use cuprite:<board>@<rev>.board_netlist as <alias>;`",
                    uses.len()
                ),
            );
        }
    };
    if u.product != "cuprite" || u.path != ["board_netlist"] {
        return at(
            u.span,
            format!(
                "`use {}:{}`; this toolchain reads `use cuprite:<board>@<rev>.board_netlist as \
                 <alias>;`",
                u.product, u.subject
            ),
        );
    }
    let Some(alias) = &u.alias else {
        return at(
            u.span,
            "a `use` line without `as <alias>`; write `.. as board;`".to_owned(),
        );
    };
    if alias != board.alias().as_str() {
        return at(
            u.span,
            format!(
                "`as {alias}` where another file binds the board as `{}`; write one alias",
                board.alias()
            ),
        );
    }
    Ok(Some(alias.clone()))
}

/// `resolve_and_type` of IC-TIR over the lowered file, against the board's fact base.
fn typed(ast: &Ast, board: &Board) -> Result<Tir, FrontFailure> {
    regolith_tir::resolve_and_type(ast, board.fact_base()).map_err(FrontFailure::User)
}
