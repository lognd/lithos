//! `SenseChain@1`, structural layer (cuprite 7.5, decision D8), read from the shipped
//! `bldc_esc` board.

use std::path::{Path, PathBuf};

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_carry::{KindRegistry, PROFILE_V1, Value, parse, print};

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/bldc_esc")
}

/// The board text edited by `edit`, compiled against the facets of the example.
fn compile(edit: impl Fn(&str) -> String) -> Result<Compiled, Failure> {
    let root = example();
    let mut packages = Vec::new();
    for name in ["lib.st", "lib.ti", "lib.example", "lib.generic"] {
        for e in std::fs::read_dir(root.join("pkgs").join(name)).expect("package dir") {
            let path = e.expect("entry").path();
            if path.extension().is_some_and(|x| x == "cupp") {
                packages.push((name, std::fs::read_to_string(path).expect("facet file")));
            }
        }
    }
    let facets: Vec<(&str, Source<'_>)> = packages
        .iter()
        .map(|(n, text)| (*n, Source { path: n, text }))
        .collect();
    let text = edit(&std::fs::read_to_string(root.join("board/esc_a.cup")).expect("board"));
    compile_board(
        Source {
            path: "board/esc_a.cup",
            text: &text,
        },
        &facets,
    )
}

fn chains(out: &Compiled) -> Value {
    let c =
        parse(&print(&out.carry), KindRegistry::builtin(), &[PROFILE_V1]).expect("accepted carry");
    c.values()
        .expect("values")
        .get("sense_chain")
        .expect("sense_chain")
        .clone()
}

fn at<'a>(v: &'a Value, path: &[&str]) -> &'a Value {
    path.iter().fold(v, |v, k| &v.as_map().expect(k)[*k])
}

#[test]
fn a_chain_is_published_with_its_structure_and_the_rows_not_run() {
    let out = compile(str::to_owned).expect("compiles");
    let all = chains(&out);
    let [i_a, v_bus] = [&["i_a"][..], &["v_bus"]].map(|p| at(&all, p));
    assert_eq!(at(i_a, &["quantity"]).print(), "Current");
    assert_eq!(at(i_a, &["in_modes"]).print(), "[drive, brake]");
    assert_eq!(at(i_a, &["plant"]).print(), "drive_a");
    assert_eq!(at(i_a, &["unchecked"]).print(), "[h1, h2, h3, h4]");
    assert_eq!(at(v_bus, &["unchecked"]).print(), "[h3, h4]");
    assert!(
        at(v_bus, &["in_modes"]).print().contains("coast"),
        "{}",
        v_bus.print()
    );
}

#[test]
fn the_adc_stage_names_the_mcu_pin_and_its_net() {
    let all = chains(&compile(str::to_owned).expect("compiles"));
    let adc = at(&all, &["i_a", "adc"]);
    for (k, want) in [
        ("block", "adc1"),
        ("channel", "1"),
        ("net", "so_a"),
        ("pin", "mcu.pa0"),
    ] {
        assert_eq!(at(adc, &[k]).print(), want, "{k}");
    }
    assert_eq!(at(&all, &["v_bus", "adc", "pin"]).print(), "mcu.pa6");
}

#[test]
fn a_stage_names_its_parts_and_the_pins_of_its_channel() {
    let all = chains(&compile(str::to_owned).expect("compiles"));
    let amp = at(&all, &["i_a", "stages", "amp"]);
    assert_eq!(at(amp, &["parts"]).print(), "[drv]");
    assert_eq!(at(amp, &["function"]).print(), "csa");
    assert_eq!(at(amp, &["pins"]).print(), "[drv.sna, drv.soa, drv.spa]");
    let div = at(&all, &["v_bus", "stages", "div"]);
    assert_eq!(at(div, &["parts"]).print(), "[r_vt, r_vb]");
    assert_eq!(at(div, &["function"]).print(), "divider");
}

#[test]
fn a_chain_is_no_longer_a_row_that_is_not_checked() {
    let out = compile(str::to_owned).expect("compiles");
    assert!(
        !out.skipped.iter().any(|s| s == "sense_chain"),
        "{:?}",
        out.skipped
    );
}

#[test]
fn an_adc_channel_the_board_does_not_wire_is_name_unresolved() {
    let err = compile(|b| b.replace("mcu.adc1.ch(2)", "mcu.adc1.ch(7)")).expect_err("refused");
    match err {
        Failure::User(d) => assert_eq!(d[0].code().to_string(), "R20201", "{d:?}"),
        other @ Failure::NotBuilt { .. } => panic!("{other:?}"),
    }
}

#[test]
fn a_chain_changes_no_physical_hash() {
    let a = compile(str::to_owned).expect("compiles");
    let b = compile(|s| {
        s.replace(
            "in_modes [drive, brake]; plant drive_a; }",
            "in_modes [drive]; plant drive_a; }",
        )
    })
    .expect("compiles");
    let h = |o: &Compiled| {
        let c = parse(&print(&o.carry), KindRegistry::builtin(), &[PROFILE_V1]).expect("carry");
        c.values()
            .expect("values")
            .get("h_phys")
            .expect("h_phys")
            .print()
    };
    assert_eq!(h(&a), h(&b));
}
