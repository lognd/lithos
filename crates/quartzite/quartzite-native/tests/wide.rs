//! Two-word values (N14-Q297, N14-L450): a product of two sign-extended words is `smull`, a product
//! added to a two-word sum is `smlal`; both come from the architecture's `instructions` rows, and a
//! unit that needs one the file does not state is `HardwareAbsent` naming it. Every other use of an
//! `i64` is refused by name.

use std::fmt::Write as _;

use quartzite_lir::{Symbol, parse_unit, verify_all};
use quartzite_mc::thumb;
use quartzite_native::{Backend, BackendDefect, InstructionRow, native_thumb_with};
use quartzite_obj::{Obj, SectionContents};

fn rows(names: &[&str]) -> Vec<InstructionRow> {
    names
        .iter()
        .map(|n| InstructionRow {
            row: Symbol::new(*n),
            cycles_lo: 1,
            cycles_hi: 1,
        })
        .collect()
}

/// Lower `body` (lines of `@f(v0: i32, v1: i32, v2: i32) -> i32`) with the rows `have`.
fn lower(body: &str, have: &[&str]) -> Result<Obj, BackendDefect> {
    let n = body.lines().count();
    let mut text = format!(
        "lir 1\nunit app context main\nspace mem bits 32\n\
         fn @f(v0: i32, v1: i32, v2: i32) -> i32 {{\nb0():\n{body}}}\n"
    );
    for i in 0..n {
        writeln!(text, "span @f b0.{i} app.qz:{}:5", i + 1).expect("string write");
    }
    let u = parse_unit(text.as_bytes()).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let vb = verify_all(std::slice::from_ref(&u), &[]).unwrap_or_else(|e| panic!("{e:?}"));
    native_thumb_with(&rows(have)).lower(&vb, &u, thumb())
}

/// `(v0 * v1 + v2 * v2) >> 15`, narrowed.
const MAC: &str = "    v3: i64 = sext v0\n    v4: i64 = sext v1\n    v5: i64 = mul.wrap v3, v4\n    v6: i64 = sext v2\n    v7: i64 = mul.wrap v6, v6\n    v8: i64 = add.wrap v5, v7\n    v9: i64 = iconst 15\n    v10: i64 = ashr v8, v9\n    v11: i32 = trunc v10\n    ret v11\n";

fn code_bytes(o: &Obj) -> usize {
    o.sections
        .iter()
        .map(|s| match &s.contents {
            SectionContents::Bytes(b) => b.len(),
            SectionContents::Size(n) => usize::try_from(*n).unwrap_or(0),
        })
        .sum()
}

#[test]
fn a_two_word_product_without_the_smull_row_is_hardware_absent() {
    let got = lower(MAC, &["muls"]);
    assert!(
        matches!(got, Err(BackendDefect::HardwareAbsent("smull"))),
        "{:?}",
        got.err()
    );
}

#[test]
fn smlal_is_used_when_the_row_is_stated_and_smull_alone_is_enough() {
    let plain = lower(MAC, &["smull"]).expect("smull alone lowers");
    let fused = lower(MAC, &["smull", "smlal"]).expect("both rows lower");
    assert!(
        code_bytes(&fused) < code_bytes(&plain),
        "the fused form is shorter: {} against {}",
        code_bytes(&fused),
        code_bytes(&plain)
    );
}

#[test]
fn an_i64_use_outside_the_two_word_forms_is_refused_by_name() {
    let shl = "    v3: i64 = sext v0\n    v4: i64 = iconst 3\n    v5: i64 = shl v3, v4\n    v6: i32 = trunc v5\n    ret v6\n";
    let mul = "    v3: i64 = iconst 5\n    v4: i64 = mul.wrap v3, v3\n    v5: i32 = trunc v4\n    ret v5\n";
    let ret = "    v3: i64 = sext v0\n    v4: i32 = trunc v3\n    v5: i64 = sext v4\n    v6: i1 = icmp.slt v5, v3\n    v7: i32 = zext v6\n    ret v7\n";
    for (name, body) in [
        ("shl", shl),
        ("mul of non-sext operands", mul),
        ("icmp", ret),
    ] {
        let got = lower(body, &["smull", "smlal", "muls"]);
        assert!(
            matches!(got, Err(BackendDefect::Unsupported(_))),
            "{name}: {:?}",
            got.err()
        );
    }
}
