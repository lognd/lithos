//! Rows 95 and 96 of the slice 2 plan (docs/notes/slice2_plan.md section 7 M): every generated unit
//! of Blinky passes the verifier and holds no masked region and no float (29.5.5, decision N14-Q248;
//! 29.5.1 LV1 to LV15, LI7), and stage 6 is a pure function (29.3). Package WP-M3.
//!
//! The fixture (Blinky after stage 3 and the G474 facts, stated as values) is the one of
//! `tests/runtime.rs`, included below; its tests run here a second time.

#![allow(clippy::doc_markdown)] // `LIR@1` and rule ids in prose

#[path = "runtime.rs"]
mod runtime;

use quartzite_lir::{LirTy, Op, parse_unit, print_unit, verify_all};
use runtime::{blinky, build_units, g474, generate};

// ---- row 95 ----

#[test]
fn every_unit_of_blinky_passes_verify_all_and_holds_no_mask_or_float() {
    let out = generate();
    let names: Vec<&str> = std::iter::once(&out.boot)
        .chain(&out.levels)
        .chain(std::iter::once(&out.panic))
        .map(|u| u.name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "rt.boot",
            "rt.expiry",
            "rt.tick",
            "rt.dispatch.0",
            "rt.panic"
        ],
        "unit order of 29.5.5"
    );
    let units = build_units(&out);
    if let Err(r) = verify_all(&units, &[]) {
        panic!("refused: {r:#?}");
    }
    for u in &units {
        assert_eq!(
            u.context,
            if u.name.as_str() == "rt.boot" || u.name.as_str() == "startup" {
                runtime::sym("boot")
            } else {
                u.name.clone()
            }
        );
        for f in &u.fns {
            for b in &f.blocks {
                for p in &b.params {
                    assert!(!matches!(p.ty, LirTy::F32 | LirTy::F64));
                }
                for i in &b.instrs {
                    if let Some(r) = i.result {
                        assert!(!matches!(r.ty, LirTy::F32 | LirTy::F64), "{}: float", f.sym);
                    }
                    assert!(
                        !matches!(
                            i.op,
                            Op::MaskRaise(_)
                                | Op::MaskRestore(_)
                                | Op::Barrier
                                | Op::SpSet(_)
                                | Op::Fconst(_)
                                | Op::Fcmp { .. }
                                | Op::Float { .. }
                        ),
                        "{}: {:?}",
                        f.sym,
                        i.op
                    );
                }
            }
        }
    }
}

// ---- row 96 ----

#[test]
fn two_lowerings_give_equal_lir_text() {
    let a = generate();
    let b = quartzite_mid::rt::generate(&blinky(), &g474()).expect("generates");
    assert_eq!(a, b);
    let ua = build_units(&a);
    let ub = build_units(&b);
    for (x, y) in ua.iter().zip(&ub) {
        let tx = print_unit(x);
        assert_eq!(tx, print_unit(y), "unit {}", x.name);
        assert_eq!(
            parse_unit(&tx).as_ref(),
            Ok(x),
            "unit {} is canonical (LV10)",
            x.name
        );
    }
}
