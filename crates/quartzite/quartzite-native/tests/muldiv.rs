//! Multiply and divide come from the architecture's `instructions` rows (N14-Q287, D9): a unit that
//! needs a row the architecture file does not state is `HardwareAbsent`, naming the row; no helper
//! routine stands in for it.

use quartzite_lir::{Symbol, parse_unit, verify_all};
use quartzite_mc::thumb;
use quartzite_native::{Backend, BackendDefect, InstructionRow, native_thumb, native_thumb_with};

/// Lower `v2 = <op> v0, v1` (a divide carries its trap site).
fn lower(op: &str, backend: &dyn Backend) -> Result<(), BackendDefect> {
    let site = if op.contains("div") || op.contains("rem") {
        " site #1"
    } else {
        ""
    };
    let text = format!(
        "lir 1\nunit app context main\nspace mem bits 32\n\
         fn @f(v0: i32, v1: i32) -> i32 {{\nb0():\n    v2: i32 = {op} v0, v1{site}\n    ret v2\n}}\n\
         span @f b0.0 app.qz:1:5\nspan @f b0.1 app.qz:2:5\n"
    );
    let u = parse_unit(text.as_bytes()).expect("parse");
    let vb = verify_all(std::slice::from_ref(&u), &[]).expect("verify");
    backend.lower(&vb, &u, thumb()).map(|_| ())
}

fn rows(names: &[&str]) -> Vec<InstructionRow> {
    names
        .iter()
        .map(|n| InstructionRow {
            row: Symbol::new(*n),
            cycles_lo: 1,
            cycles_hi: 12,
        })
        .collect()
}

#[test]
fn a_missing_row_is_hardware_absent_naming_the_row() {
    for (op, row) in [
        ("mul.wrap", "muls"),
        ("udiv.trap", "udiv"),
        ("sdiv.trap", "sdiv"),
    ] {
        let got = lower(op, &native_thumb());
        assert!(
            matches!(got, Err(BackendDefect::HardwareAbsent(r)) if r == row),
            "{op}: {got:?}"
        );
    }
}

#[test]
fn a_remainder_needs_muls_as_well_as_the_divide() {
    let got = lower("urem.trap", &native_thumb_with(&rows(&["udiv"])));
    assert!(
        matches!(got, Err(BackendDefect::HardwareAbsent("muls"))),
        "{got:?}"
    );
    assert!(lower("urem.trap", &native_thumb_with(&rows(&["udiv", "muls"]))).is_ok());
}

#[test]
fn the_rows_the_file_states_are_enough() {
    let be = native_thumb_with(&rows(&["muls", "sdiv", "udiv"]));
    for op in [
        "mul.wrap",
        "udiv.trap",
        "sdiv.trap",
        "urem.trap",
        "srem.trap",
    ] {
        assert!(lower(op, &be).is_ok(), "{op}");
    }
}
