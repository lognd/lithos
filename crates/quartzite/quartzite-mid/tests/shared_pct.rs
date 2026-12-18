//! A `shared` object of a `pct` type holds the exact mantissa of its initial value in the image
//! (decision N14-L585): 37.5% of `pct<u16>` is 3750, bytes `a6 0e`; the written decimals do not
//! change it. A value the front does not check (a layout field) is still refused, never rounded.

use std::path::{Path, PathBuf};

use quartzite_front::{
    Board, Checked, FactDb, File, FrontFailure, bind_board, check_program, compile_facts,
};
use quartzite_lir::{DataKind, Init};
use quartzite_mid::{MidFailure, context_graph};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;

const BLINKY: &str = "examples/blinky/blinky/blinky.qz";

fn repo_root() -> PathBuf {
    quartzite_corpus::root().join("../../..")
}

fn read(rel: &str) -> Vec<u8> {
    let p = repo_root().join(rel);
    std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn front(src: &str) -> (Result<Checked, FrontFailure>, Board, FactDb) {
    let case = quartzite_corpus::root().join("e2e/blinky");
    let st = quartzite_corpus::read_source(Path::new(&case)).expect("e2e/blinky/source.toml");
    let fact_bytes: Vec<Vec<u8>> = st.facts.iter().map(|f| read(f)).collect();
    let fact_files: Vec<File<'_>> = st
        .facts
        .iter()
        .zip(&fact_bytes)
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    let facts = compile_facts(&fact_files).expect("the G474 fact files compile");
    let carry = parse(
        &read(&st.carries[0]),
        KindRegistry::builtin(),
        &[PROFILE_V1],
    )
    .expect("the carry is accepted");
    let board = bind_board(&Symbol::new("board"), &carry, &facts).expect("the board binds");
    let files = [File {
        path: BLINKY,
        bytes: src.as_bytes(),
    }];
    let checked = check_program(&Symbol::new(st.program.as_str()), &files, &board, &facts);
    (checked, board, facts)
}

fn lowered(extra: &str) -> Result<quartzite_mid::Lowered, MidFailure> {
    let src = format!(
        "{}\n{extra}\n",
        String::from_utf8(read(BLINKY)).expect("UTF-8")
    );
    let (checked, board, facts) = front(&src);
    let checked = checked.unwrap_or_else(|e| panic!("front: {e:?}"));
    let g = context_graph(&checked, &board, &facts)?;
    quartzite_mid::lower(&checked, &g, &board, &facts)
}

/// The image bytes of `@rt.shared.p` for `shared p: <ty> = <init>;`.
fn image(ty: &str, init: &str) -> Vec<u8> {
    let out = lowered(&format!("shared p: {ty} = {init};"))
        .unwrap_or_else(|e| panic!("{ty} = {init}: {e:?}"));
    let u = out
        .units
        .iter()
        .find(|u| u.name.as_str() == "rt.shared")
        .expect("rt.shared");
    let d = u
        .data
        .iter()
        .find(|d| d.sym.as_str() == "@rt.shared.p")
        .expect("@rt.shared.p");
    match d.init.as_slice() {
        [Init::Bytes(b)] => {
            assert_eq!(d.kind, DataKind::Data);
            b.clone()
        }
        [Init::Zero(n)] => vec![0; usize::try_from(*n).expect("size")],
        other => panic!("{other:?}"),
    }
}

#[test]
fn shared_pct16_initial_bytes() {
    // 37.5% is 3750 counts of 0.01%: 0x0ea6, little endian
    assert_eq!(image("pct<u16>", "37.5%"), [0xa6, 0x0e]);
    assert_eq!(image("pct<u16>", "100%"), [0x10, 0x27]);
    assert_eq!(image("pct<u16>", "655.35%"), [0xff, 0xff]);
}

#[test]
fn shared_pct16_trailing_zeros_equal() {
    for init in ["37%", "37.0%", "37.00%"] {
        assert_eq!(image("pct<u16>", init), [0x74, 0x0e], "{init}");
    }
}

#[test]
fn shared_pct8_initial_bytes() {
    assert_eq!(image("pct<u8>", "69%"), [0x45]);
}

#[test]
fn shared_ranged_pct_initial_bytes() {
    assert_eq!(image("pct<u16, 10%..=90%>", "50%"), [0x88, 0x13]);
}

#[test]
fn shared_pct_zero_is_the_zero_image() {
    assert_eq!(image("pct<u16>", "0%"), [0, 0]);
}

#[test]
fn a_layout_pct_field_off_the_step_is_refused_not_rounded() {
    let item = "layout Duo { a: pct<u16>, b: pct<u16> }\nshared p: Duo = Duo(a: 37.505%, b: 1%);";
    match lowered(item) {
        Err(MidFailure::Defect(d)) => {
            let text = format!("{d:?}");
            assert!(text.contains("rounded") || text.contains("whole"), "{text}");
        }
        other => panic!("want a refusal, got {:?}", other.map(|_| ())),
    }
}

#[test]
fn a_layout_pct_field_is_its_mantissa() {
    let out =
        lowered("layout Duo { a: pct<u16>, b: pct<u8> }\nshared p: Duo = Duo(a: 37.5%, b: 69%);")
            .unwrap_or_else(|e| panic!("{e:?}"));
    let u = out
        .units
        .iter()
        .find(|u| u.name.as_str() == "rt.shared")
        .expect("rt.shared");
    let d = u
        .data
        .iter()
        .find(|d| d.sym.as_str() == "@rt.shared.p")
        .expect("p");
    assert_eq!(d.init, [Init::Bytes(vec![0xa6, 0x0e, 0x45, 0x00])]);
}
