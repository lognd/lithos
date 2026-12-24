//! Freeze test of the IC-TIR stub (lithos 14.4.2 item 1; decision N14-L412): every public signature,
//! as a function pointer. It compiles or the contract moved; each is then called once on an input
//! whose result the spec fixes.

// A frozen signature is written out whole; factoring it into aliases would hide the contract.
#![allow(clippy::type_complexity)]

use regolith_carry::{Carry, Lock};
use regolith_diag::Diagnostic;
use regolith_syntax::{Ast, KeywordTable, Product, UseHeader, lower};
use regolith_tir::{Binding, FactBase, Tir, resolve_and_type, resolve_use};
use regolith_units::UnitTable;

#[test]
fn the_ic_tir_stub_signatures_are_the_frozen_ones() {
    let _: fn(&[Carry], &UnitTable, Option<&Lock>) -> Result<FactBase, Vec<Diagnostic>> =
        FactBase::load;
    let _: fn(&FactBase) -> &[Carry] = FactBase::carries;
    let _: fn(&Tir) -> &[Binding] = Tir::uses;
    let _: fn(&UseHeader, &FactBase) -> Result<Binding, Vec<Diagnostic>> = resolve_use;
    let _: fn(&Ast, &FactBase) -> Result<Tir, Vec<Diagnostic>> = resolve_and_type;

    // Behaviour: an empty fact base holds no carry, and a `use` against it is refused
    // `R26003 subject_unresolved` by both entry points; nothing is bound by default.
    let units = regolith_units::UnitTable::core().expect("the core unit table");
    let fb = FactBase::load(&[], &units, None).expect("no carry is accepted trivially");
    assert!(fb.carries().is_empty());
    let src = "use cuprite:sensor_board@b.board_netlist as board;\n";
    let q = Some(Product::Quartzite);
    let parsed = regolith_syntax::parse(src, q);
    let ast = lower(src, &parsed.cst, q, KeywordTable::builtin()).0;
    let header = ast
        .entries
        .iter()
        .find_map(|e| e.use_header.as_ref())
        .expect("one use line");
    let codes = |ds: &[Diagnostic]| ds.iter().map(|d| d.code().to_string()).collect::<Vec<_>>();
    assert_eq!(
        codes(&resolve_use(header, &fb).expect_err("unresolved")),
        ["R26003"]
    );
    assert_eq!(
        codes(&resolve_and_type(&ast, &fb).expect_err("unresolved")),
        ["R26003"]
    );
    let empty = resolve_and_type(
        &lower(
            "",
            &regolith_syntax::parse("", q).cst,
            q,
            KeywordTable::builtin(),
        )
        .0,
        &fb,
    )
    .expect("no use, nothing to refuse");
    assert!(empty.uses().is_empty());
}
