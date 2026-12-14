//! Freeze test of the IC-TIR stub (lithos 14.4.2 item 1; decision N14-L412): every public signature,
//! as a function pointer. It compiles or the contract moved; it calls nothing, since every body is
//! `todo!()`.

// A frozen signature is written out whole; factoring it into aliases would hide the contract.
#![allow(clippy::type_complexity)]

use regolith_carry::{Carry, Lock};
use regolith_diag::Diagnostic;
use regolith_syntax::{Ast, UseHeader};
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
}
