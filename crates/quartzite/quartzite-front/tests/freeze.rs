//! Freeze test of IC-QZ, `quartzite-front` (lithos 14.4.2 item 1; decision N14-L412): every public
//! signature, as a function pointer. It compiles or the contract moved; it calls nothing, since
//! every body is `todo!()`.

// A frozen signature is written out whole; factoring it into aliases would hide the contract.
#![allow(clippy::type_complexity)]

use quartzite_front::{
    ArchFacts, Board, CacheFact, Checked, ClockPlan, FactDb, File, FrontFailure, ImageFact,
    PeripheralFact, PinFact, RegionFact, RegisterFact, ResetCauseFact, Runtime, SequenceFact,
    UnusedMode, VectorFact, bind_board, check_program, compile_facts,
};
use regolith_carry::Carry;
use regolith_diag::{Diagnostic, Symbol};
use regolith_num::Exact;
use regolith_tir::FactBase;

#[test]
fn the_fact_compiler_signatures_are_the_frozen_ones() {
    let _: fn(&[File<'_>]) -> Result<FactDb, FrontFailure> = compile_facts;
    let _: fn(&FactDb) -> &ArchFacts = FactDb::arch;
    let _: fn(&FactDb) -> &Symbol = FactDb::part;
    let _: for<'a> fn(&'a FactDb, &Symbol) -> Option<&'a RegionFact> = FactDb::region;
    let _: for<'a> fn(&'a FactDb, &Symbol) -> Option<&'a ImageFact> = FactDb::image;
    let _: for<'a> fn(&'a FactDb, &Symbol) -> Option<&'a VectorFact> = FactDb::vector;
    let _: fn(&FactDb) -> u32 = FactDb::vector_words;
    let _: fn(&FactDb, u32) -> Option<u64> = FactDb::level_value;
    let _: for<'a> fn(&'a FactDb, &Symbol) -> Option<&'a PeripheralFact> = FactDb::peripheral;
    let _: for<'a> fn(&'a FactDb, &Symbol, &Symbol) -> Option<&'a RegisterFact> = FactDb::register;
    let _: for<'a> fn(&'a FactDb, &Symbol, &Symbol) -> Option<&'a SequenceFact> = FactDb::sequence;
    let _: for<'a> fn(&'a FactDb, &Symbol) -> Option<&'a CacheFact> = FactDb::cache;
    let _: fn(&FactDb) -> Option<&ResetCauseFact> = FactDb::reset_cause;
    let _: fn(&FactDb) -> Option<&Runtime> = FactDb::runtime_default;
    let _: for<'a> fn(&'a FactDb, &Exact) -> Result<&'a ClockPlan, Vec<Diagnostic>> =
        FactDb::clock_plan;
}

#[test]
fn the_board_binding_signatures_are_the_frozen_ones() {
    let _: fn(&Symbol, &Carry, &FactDb) -> Result<Board, FrontFailure> = bind_board;
    let _: fn(&Board) -> &Symbol = Board::alias;
    let _: fn(&Board) -> &Symbol = Board::mcu;
    let _: fn(&Board) -> &Symbol = Board::mcu_identity;
    let _: for<'a> fn(&'a Board, &Symbol) -> Option<&'a PinFact> = Board::pin;
    let _: fn(&Board) -> Option<UnusedMode> = Board::unused;
    let _: fn(&Board) -> bool = Board::has_identity;
    let _: fn(&Board, &Symbol) -> Option<Exact> = Board::sysclk_hz;
    let _: fn(&Board) -> &FactBase = Board::fact_base;
}

#[test]
fn the_check_program_signature_is_the_frozen_one() {
    let _: fn(&Symbol, &[File<'_>], &Board, &FactDb) -> Result<Checked, FrontFailure> =
        check_program;
}
