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
    compile_with(edit, str::to_owned)
}

/// The board text edited by `edit` and each facet file edited by `facet_edit`.
fn compile_with(
    edit: impl Fn(&str) -> String,
    facet_edit: impl Fn(&str) -> String,
) -> Result<Compiled, Failure> {
    let root = example();
    let mut packages = Vec::new();
    for name in ["lib.st", "lib.ti", "lib.example", "lib.generic"] {
        for e in std::fs::read_dir(root.join("pkgs").join(name)).expect("package dir") {
            let path = e.expect("entry").path();
            if path.extension().is_some_and(|x| x == "cupp") {
                let text = std::fs::read_to_string(path).expect("facet file");
                packages.push((name, facet_edit(&text)));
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

fn transfer_of(all: &Value, chain: &str, gain: &str) -> Value {
    at(all, &[chain, "map", gain]).clone()
}

#[test]
fn a_current_chain_publishes_its_gain_keyed_map() {
    let all = chains(&compile(str::to_owned).expect("compiles"));
    let keys = at(&all, &["i_a", "map"])
        .as_map()
        .expect("map")
        .keys()
        .cloned();
    assert_eq!(keys.collect::<Vec<_>>(), ["10", "20", "40", "5"]);
    let g20 = transfer_of(&all, "i_a", "20");
    // 3.3 V / 4096 / (20 * 1 mohm), and the bias at half the span.
    assert_eq!(
        at(&g20, &["scale", "nom"]).print(),
        "0.040283203125[A/count]"
    );
    assert_eq!(at(&g20, &["zero", "nom"]).print(), "-82.5[A]");
    assert_eq!(at(&all, &["i_a", "bits"]).print(), "12");
    assert_eq!(at(&all, &["i_a", "unit"]).print(), "A");
    assert_eq!(at(&all, &["i_a", "gain_reset"]).print(), "20");
    assert_eq!(at(&all, &["i_a", "rails"]).print(), "312..=3784");
    assert_eq!(at(&g20, &["range"]).print(), "-70[A]..=70[A]");
}

#[test]
fn the_bands_enclose_the_nominal_and_the_error_terms_are_positive() {
    let all = chains(&compile(str::to_owned).expect("compiles"));
    let g20 = transfer_of(&all, "i_a", "20");
    let num = |v: &Value| {
        let t = v.print();
        let end = t.find('[').unwrap_or(t.len());
        regolith_num::Exact::from_canonical(&t[..end]).expect("canonical number")
    };
    for part in ["scale", "zero"] {
        let [lo, nom, hi] = ["lo", "nom", "hi"].map(|k| num(at(&g20, &[part, k])));
        assert!(lo <= nom && nom <= hi, "{part}");
    }
    assert!(num(at(&g20, &["offset"])) > regolith_num::Exact::zero());
    assert!(num(at(&g20, &["noise_floor"])) > regolith_num::Exact::zero());
    assert!(num(at(&g20, &["gain_err"])) > regolith_num::Exact::zero());
}

#[test]
fn a_divider_chain_is_one_fixed_map_with_no_zero() {
    let all = chains(&compile(str::to_owned).expect("compiles"));
    let fixed = transfer_of(&all, "v_bus", "fixed");
    // 3.3 V / 4096 * (100 k + 10 k) / 10 k.
    assert_eq!(
        at(&fixed, &["scale", "nom"]).print(),
        "0.0088623046875[V/count]"
    );
    assert_eq!(at(&fixed, &["zero", "nom"]).print(), "0[V]");
    assert_eq!(at(&fixed, &["offset"]).print(), "0[V]");
    assert_eq!(at(&all, &["v_bus", "rails"]).print(), "1..=4094");
    assert!(
        at(&all, &["v_bus"])
            .as_map()
            .expect("map")
            .get("gain_reset")
            .is_none()
    );
}

#[test]
fn a_chain_whose_facet_row_is_absent_publishes_no_transfer_field() {
    let out =
        compile_with(str::to_owned, |t| t.replace("gain_tol:", "gain_tol_x:")).expect("compiles");
    let all = chains(&out);
    let i_a = at(&all, &["i_a"]).as_map().expect("chain");
    for field in ["map", "rails", "bits", "unit"] {
        assert!(!i_a.contains_key(field), "{field}");
    }
    // The divider chain reads other rows and is unaffected.
    assert!(
        at(&all, &["v_bus"])
            .as_map()
            .expect("chain")
            .contains_key("map")
    );
}

#[test]
fn the_transfer_fields_change_no_physical_hash() {
    let a = compile(str::to_owned).expect("compiles");
    let b = compile_with(str::to_owned, |t| {
        t.replace("noise_counts: 2", "noise_counts: 3")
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
