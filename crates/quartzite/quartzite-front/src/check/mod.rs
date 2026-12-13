//! Stages 1 and 2: parse, lower, resolve and type one program (package WP-F2).
//!
//! Order: the source is parsed and lowered (stage 1; an error finding stops the program), its
//! `use` line is checked against the board binding, its items are read (a form outside the
//! subset is `FrontDefect::Unsupported`, a name that does not resolve is `R20201
//! name_unresolved`), and the lowered file is typed by `regolith-tir` (IC-TIR).
//!
//! GAP (reported by ~QYS8995): `resolve_and_type` needs a `regolith_tir::FactBase` holding the
//! board carry, and nothing of IC-QZ hands one to `check_program`: `Board` exposes no carry or
//! fact base, and `quartzite-front` has no `regolith-units` edge to build one
//! (`FactBase::load` takes a `UnitTable`). Until that is decided, a program whose items read
//! cleanly stops at the typing step with `FrontDefect::Internal` naming the gap.

use regolith_diag::Symbol;
use regolith_syntax::{Ast, KeywordTable, Level, LineIndex, Node, Product, lower, parse};
use regolith_tir::Tir;

use crate::board::Board;
use crate::facts::FactDb;
use crate::items::{Rd, Reading};
use crate::types::{Checked, File, FrontDefect, FrontFailure};

/// Parse, lower, `resolve_and_type` and read the items of a program.
///
/// # Errors
/// [`FrontFailure::User`] holds registered codes only (`R10214 spelling_retired`,
/// `R20201 name_unresolved`, `Q07009 hardware_absent` and their kin); a form outside the subset
/// is `FrontDefect::Unsupported` naming it.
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
    let unsupported = |s: String| FrontFailure::Defect(FrontDefect::Unsupported(s));
    let [source] = sources else {
        return Err(unsupported(format!(
            "a program of {} source files",
            sources.len()
        )));
    };
    let Ok(src) = std::str::from_utf8(source.bytes) else {
        return Err(unsupported(format!(
            "{}: source that is not UTF-8",
            source.path
        )));
    };
    let (cst, ast) = stage1(source.path, src)?;
    let mut rd = Rd::new(source.path, src, board, facts);
    rd.alias = Some(use_alias(&ast, board)?);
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
    let (ast, _) = lower(src, &p.cst, q, KeywordTable::builtin());
    Ok((p.cst, ast))
}

/// The alias of the program's one `use` line, `use cuprite:<board>@<rev>.board_netlist as <a>;`,
/// which must be the alias the board was bound to.
fn use_alias(ast: &Ast, board: &Board) -> Result<String, FrontFailure> {
    let unsupported = |s: String| FrontFailure::Defect(FrontDefect::Unsupported(s));
    let uses: Vec<_> = ast
        .entries
        .iter()
        .filter_map(|e| e.use_header.as_ref())
        .collect();
    let [u] = uses.as_slice() else {
        return Err(unsupported(format!(
            "a program of {} use lines",
            uses.len()
        )));
    };
    if u.product != "cuprite" || u.path != ["board_netlist"] {
        return Err(unsupported(format!("use {}:{}", u.product, u.subject)));
    }
    let Some(alias) = &u.alias else {
        return Err(unsupported("use without as".to_owned()));
    };
    if alias != board.alias().as_str() {
        return Err(FrontFailure::Defect(FrontDefect::Internal(format!(
            "the board is bound as `{}`, the use line names `{alias}`",
            board.alias()
        ))));
    }
    Ok(alias.clone())
}

/// `resolve_and_type` of IC-TIR over the lowered file. See the GAP note of this module.
fn typed(_ast: &Ast, _board: &Board) -> Result<Tir, FrontFailure> {
    Err(FrontFailure::Defect(FrontDefect::Internal(
        "IC-QZ gap: no regolith_tir::FactBase reaches check_program, so resolve_and_type cannot run"
            .to_owned(),
    )))
}
