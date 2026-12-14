//! Stages 1 and 2: parse, lower, resolve and type one program (package WP-F2).
//!
//! Order: the source is parsed and lowered (stage 1; an error finding stops the program), its
//! `use` line is checked against the board binding, its items are read (a form outside the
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
/// [`FrontFailure::User`] holds registered codes only (`R10214 spelling_retired`,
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
    let unsupported = |s: String| FrontFailure::Defect(FrontDefect::Unsupported(s));
    let [source] = sources else {
        return Err(unsupported(format!(
            "a program of {} source files",
            sources.len()
        )));
    };
    let src = match std::str::from_utf8(source.bytes) {
        Ok(src) => src,
        Err(e) => return Err(not_utf8(source, e.valid_up_to())),
    };
    let (cst, ast) = stage1(source.path, src)?;
    let mut rd = Rd::new(source.path, src, board, facts);
    rd.alias = Some(use_alias(&ast, board, source.path, src)?);
    rd.ceilings = ceilings.copied();
    let mut reading = Reading::new();
    reading
        .read_file(&mut rd, &cst)
        .map_err(FrontFailure::Defect)?;
    let items = reading.finish(&mut rd)?;
    let tir = typed(&ast, board)?;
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

/// The alias of the program's one `use` line, `use cuprite:<board>@<rev>.board_netlist as <a>;`,
/// which must be the alias the board was bound to.
fn use_alias(ast: &Ast, board: &Board, path: &str, src: &str) -> Result<String, FrontFailure> {
    let index = LineIndex::new(src);
    let at = |s: regolith_syntax::Span, form: &str, what: String| {
        let a = index.line_col(s.start);
        let b = index.line_col(s.end);
        FrontFailure::Defect(FrontDefect::UnsupportedAt(Refusal {
            form: form.to_owned(),
            span: regolith_diag::Span {
                file: path.to_owned(),
                line: a.line,
                col: a.col,
                end_line: b.line,
                end_col: b.col,
            },
            what,
        }))
    };
    let uses: Vec<_> = ast
        .entries
        .iter()
        .filter_map(|e| e.use_header.as_ref())
        .collect();
    let [u] = uses.as_slice() else {
        let s = uses
            .get(1)
            .map_or(regolith_syntax::Span::new(0, 0), |u| u.span);
        return Err(at(
            s,
            "use",
            format!(
                "a program of {} `use` lines; this toolchain reads one, \
                 `use cuprite:<board>@<rev>.board_netlist as <alias>;`",
                uses.len()
            ),
        ));
    };
    if u.product != "cuprite" || u.path != ["board_netlist"] {
        return Err(at(
            u.span,
            "use",
            format!(
                "`use {}:{}`; this toolchain reads `use cuprite:<board>@<rev>.board_netlist as \
                 <alias>;`",
                u.product, u.subject
            ),
        ));
    }
    let Some(alias) = &u.alias else {
        return Err(at(
            u.span,
            "use",
            "a `use` line without `as <alias>`; write `.. as board;`".to_owned(),
        ));
    };
    if alias != board.alias().as_str() {
        return Err(FrontFailure::Defect(FrontDefect::Internal(format!(
            "the board is bound as `{}`, the use line names `{alias}`",
            board.alias()
        ))));
    }
    Ok(alias.clone())
}

/// `resolve_and_type` of IC-TIR over the lowered file, against the board's fact base.
fn typed(ast: &Ast, board: &Board) -> Result<Tir, FrontFailure> {
    regolith_tir::resolve_and_type(ast, board.fact_base()).map_err(FrontFailure::User)
}
