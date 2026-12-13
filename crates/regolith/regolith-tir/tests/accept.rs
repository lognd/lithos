//! IC-TIR, the slice 2 part (package WP-F1): carry acceptance into `FactBase`, `resolve_use`,
//! `resolve_and_type` over `use` lines. Fixture: the sealed `sensor_board` rev b carry
//! (cuprite 7.12, N14-Q247).

use regolith_carry::{Carry, KindRegistry, Lock, PROFILE_V1, parse};
use regolith_diag::Diagnostic;
use regolith_syntax::{Ast, KeywordTable, Product, lower};
use regolith_tir::{FactBase, resolve_and_type, resolve_use};
use regolith_units::UnitTable;

const BOARD: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";

fn repo(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(rel)
}

fn board() -> Carry {
    let bytes = std::fs::read(repo(BOARD)).expect("the fixture carry");
    parse(&bytes, KindRegistry::builtin(), &[PROFILE_V1]).expect("the fixture carry is accepted")
}

fn units() -> UnitTable {
    UnitTable::core().expect("the core unit table")
}

fn ast(src: &str) -> Ast {
    let q = Some(Product::Quartzite);
    let p = regolith_syntax::parse(src, q);
    lower(src, &p.cst, q, KeywordTable::builtin()).0
}

fn codes(ds: &[Diagnostic]) -> Vec<String> {
    ds.iter().map(|d| d.code().to_string()).collect()
}

#[test]
fn a_carry_that_fails_acceptance_is_refused_with_its_kernel_code() {
    let mut bad = board();
    bad.header_mut().set("status", "bogus");
    let err = FactBase::load(&[board(), bad], &units(), None).expect_err("refused");
    assert_eq!(codes(&err), ["R00811"]);
    let mut bad = board();
    bad.header_mut().set("kind", "NoSuchKind@1");
    let err = FactBase::load(&[bad], &units(), None).expect_err("refused");
    assert_eq!(codes(&err), ["R00803"]);
}

#[test]
fn the_accepted_carries_keep_their_order() {
    let fb = FactBase::load(&[board()], &units(), None).expect("accepted");
    assert_eq!(fb.carries().len(), 1);
    assert_eq!(fb.carries()[0].subject(), "cuprite:sensor_board@b");
}

#[test]
fn a_use_binds_its_alias_to_the_carry_of_its_subject_and_record() {
    let fb = FactBase::load(&[board()], &units(), None).expect("accepted");
    let a = ast("use cuprite:sensor_board@b.board_netlist as board;\n");
    let u = a.entries[0].use_header.as_ref().expect("a use header");
    let b = resolve_use(u, &fb).expect("resolved");
    assert_eq!(
        (b.alias.as_str(), b.subject.as_str(), b.carry),
        ("board", "cuprite:sensor_board@b", 0)
    );
}

#[test]
fn a_use_of_another_rev_or_record_is_r26003() {
    let fb = FactBase::load(&[board()], &units(), None).expect("accepted");
    for src in [
        "use cuprite:sensor_board@c.board_netlist as board;\n",
        "use cuprite:sensor_board@b.board_mech as pcb;\n",
    ] {
        let a = ast(src);
        let u = a.entries[0].use_header.as_ref().expect("a use header");
        let err = resolve_use(u, &fb).expect_err(src);
        assert_eq!(codes(&err), ["R26003"], "{src}");
    }
}

#[test]
fn a_hand_edited_carry_is_r26004_and_a_failed_one_r26007() {
    let mut c = board();
    c.header_mut().set("posture", "measured");
    let fb = FactBase::load(&[c], &units(), None).expect("accepted: the hash is not acceptance");
    let a = ast("use cuprite:sensor_board@b.board_netlist as board;\n");
    let u = a.entries[0].use_header.as_ref().expect("a use header");
    assert_eq!(codes(&resolve_use(u, &fb).expect_err("edited")), ["R26004"]);

    let mut c = board();
    c.header_mut().set("status", "failed");
    c.seal();
    let fb = FactBase::load(&[c], &units(), None).expect("accepted");
    assert_eq!(codes(&resolve_use(u, &fb).expect_err("failed")), ["R26007"]);
}

#[test]
fn a_carry_locked_at_another_hash_is_r26005() {
    let lock_text = "lithos-lock 1\n[locked]\ncarry cuprite:sensor_board@b sha256:0000000000000000000000000000000000000000000000000000000000000000\n[packages]\n[engines]\n[store]\n[refdes]\n[computed]\n";
    let lock = Lock::parse(lock_text.as_bytes()).expect("a lock");
    let fb = FactBase::load(&[board()], &units(), Some(&lock)).expect("accepted");
    let a = ast("use cuprite:sensor_board@b.board_netlist as board;\n");
    let u = a.entries[0].use_header.as_ref().expect("a use header");
    assert_eq!(codes(&resolve_use(u, &fb).expect_err("stale")), ["R26005"]);
}

#[test]
fn resolve_and_type_binds_every_use_in_source_order() {
    let fb = FactBase::load(&[board()], &units(), None).expect("accepted");
    let a = ast(
        "use cuprite:sensor_board@b.board_netlist as board;\nuse cuprite:sensor_board@b.board_netlist as again;\n",
    );
    let tir = resolve_and_type(&a, &fb).expect("typed");
    let aliases: Vec<&str> = tir.uses().iter().map(|b| b.alias.as_str()).collect();
    assert_eq!(aliases, ["board", "again"]);

    let a = ast(
        "use cuprite:sensor_board@b.board_netlist as board;\nuse cuprite:other@a.board_netlist as o;\nuse cuprite:third@a.board_netlist as t;\n",
    );
    let err = resolve_and_type(&a, &fb).expect_err("unresolved");
    assert_eq!(codes(&err), ["R26003", "R26003"]);
}
