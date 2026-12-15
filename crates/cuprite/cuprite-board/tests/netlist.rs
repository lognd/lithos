//! `BoardNetlist@1` from `.cup` source (cuprite 7.12).

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_carry::{KindRegistry, PROFILE_V1, Value, parse, print};

const BOARD: &str = include_str!("data/led_board.cup");
/// The sealed authored stand-in quartzite reads (cuprite 7.12, decision N14-Q247).
const FIXTURE: &[u8] =
    include_bytes!("../../../../conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart");

fn packages() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "lib.st",
            include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.st/facets.cupp"),
        ),
        (
            "lib.fx",
            include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp"),
        ),
        (
            "lib.generic",
            include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.generic/facets.cupp"),
        ),
    ]
}

fn compile(text: &str) -> Result<Compiled, Failure> {
    let pk = packages();
    let facets: Vec<(&str, Source<'_>)> = pk
        .iter()
        .map(|(name, text)| (*name, Source { path: name, text }))
        .collect();
    let board = Source {
        path: "board/sensor_board.cup",
        text,
    };
    compile_board(board, &facets)
}

fn values(bytes: &[u8]) -> Vec<(String, Value)> {
    let c = parse(bytes, KindRegistry::builtin(), &[PROFILE_V1]).expect("accepted carry");
    let v = c.values().expect("values");
    v.iter().map(|(k, x)| (k.clone(), x.clone())).collect()
}

fn field(v: &[(String, Value)], path: &[&str]) -> String {
    let mut at = &v.iter().find(|(k, _)| k == path[0]).expect(path[0]).1;
    for p in &path[1..] {
        at = &at.as_map().expect(p)[*p];
    }
    at.print()
}

#[test]
fn the_fields_quartzite_reads_match_the_authored_fixture() {
    let out = compile(BOARD).expect("compiles");
    assert_eq!(out.board, "sensor_board");
    assert_eq!(out.rev, "b");
    let bytes = print(&out.carry);
    let (ours, theirs) = (values(&bytes), values(FIXTURE));
    for path in [
        &["boot"][..],
        &["identity"],
        &["nets", "led"],
        &["parts", "u2", "class"],
        &["parts", "u2", "identity"],
        &["power_modes"],
        &["unused"],
    ] {
        assert_eq!(field(&ours, path), field(&theirs, path), "{path:?}");
    }
    assert_eq!(out.carry.subject(), "cuprite:sensor_board@b");
    assert_eq!(out.carry.header().get("origin"), Some("derived"));
}

#[test]
fn rails_and_references_are_carried() {
    let v = values(&print(&compile(BOARD).expect("compiles").carry));
    assert_eq!(
        field(&v, &["rails"]),
        "{ v3v3: { from: u9.o, members: [{ pin: u2.vdd }, { pin: u2.vdda }] } }"
    );
    assert_eq!(
        field(&v, &["refs"]),
        "{ gnd: { kind: ground, members: [{ pin: u2.vss }, { pin: r_ledpd.p2 }, { pin: d1.k }] } }"
    );
}

#[test]
fn two_runs_are_byte_identical_and_a_comment_moves_neither_hash() {
    let a = compile(BOARD).expect("compiles").carry;
    assert_eq!(print(&a), print(&compile(BOARD).expect("compiles").carry));
    let b = compile(&format!("// another comment\n{BOARD}"))
        .expect("compiles")
        .carry;
    let (a, b) = (values(&print(&a)), values(&print(&b)));
    assert_eq!(a, b);
}

#[test]
fn connectivity_moves_h_phys_and_a_power_mode_does_not() {
    let h = |text: &str| {
        let v = values(&print(&compile(text).expect("compiles").carry));
        field(&v, &["h_phys"])
    };
    let moved = BOARD.replace("r_ledpd.p2, d1.k", "r_ledpd.p2, d1.k, u2.ep");
    assert_ne!(h(BOARD), h(&moved));
    assert_eq!(h(BOARD), h(&BOARD.replace("170MHz", "16MHz")));
}

fn codes(text: &str) -> Vec<String> {
    match compile(text) {
        Err(Failure::User(ds)) => ds.iter().map(|d| d.code().to_string()).collect(),
        other => panic!("expected a user refusal, got {other:?}"),
    }
}

#[test]
fn wrong_boards_are_refused_with_their_codes() {
    let cases = [
        ("u2.pa5 as gpio.out", "u2.pa99 as gpio.out", "R20201"),
        ("r_led.p1, r_ledpd.p1", "r_nope.p1, r_ledpd.p1", "R20201"),
        ("part u9: vsrc;", "part u9: lib.fx.no_such;", "R20201"),
        ("u2.pa5 as gpio.out", "u2.pa5 as usart1.tx", "C52201"),
        ("    derating: none;\n", "", "C53110"),
        (", reset: u2.nrst", "", "C53117"),
    ];
    for (from, to, code) in cases {
        assert_eq!(codes(&BOARD.replace(from, to)), [code], "{to:?}");
    }
}

#[test]
fn a_construct_the_compiler_does_not_read_is_named_never_dropped() {
    let cases = [
        (
            "part u9: vsrc;",
            "part u9: generic.resistor { r: 1kohm }",
            "generic",
        ),
        (
            "    unused u2: analog;",
            "    parasitic led { c: 1pF..=2pF }",
            "parasitic",
        ),
        ("{ u2.vss,", "{ u2.vss, u2.vss,", "u2.vss"),
        // A shape the reader does not know is not called the user's error.
        (
            "part u9: vsrc;",
            "part u9: vsrc when fitted;",
            "`when` on a part",
        ),
    ];
    for (from, to, what) in cases {
        match compile(&BOARD.replace(from, to)) {
            Err(Failure::NotBuilt { what: w, line, .. }) => {
                assert!(w.contains(what), "{w}");
                assert!(line > 1);
            }
            other => panic!("{to:?}: {other:?}"),
        }
    }
}

#[test]
fn rows_that_do_not_enter_the_netlist_are_reported_as_skipped() {
    let extra = "    require budget: v3v3.i_load <= 1mA over power_mode;\n    testpoint tp: Probe { net: led, class: .pad }\n    unused u2: analog;";
    let out = compile(&BOARD.replace("    unused u2: analog;", extra)).expect("compiles");
    assert_eq!(out.skipped, ["require", "testpoint"]);
}

/// The two LED resistors of [`BOARD`] written as one indexed part.
fn indexed() -> String {
    BOARD
        .replace(
            "part r_led: res;\n    part r_ledpd: res;",
            "part r[2]: res;",
        )
        .replace("r_ledpd.", "r[1].")
        .replace("r_led.", "r[0].")
}

#[test]
fn an_indexed_part_places_each_element() {
    let v = values(&print(&compile(&indexed()).expect("compiles").carry));
    let parts = field(&v, &["parts"]);
    assert!(
        parts.contains("r[0]: {") && parts.contains("r[1]: {"),
        "{parts}"
    );
    assert!(!parts.contains("r_led:"), "{parts}");
    let led = field(&v, &["nets", "led", "members"]);
    assert!(
        led.contains("pin: r[0].p1") && led.contains("pin: r[1].p1"),
        "{led}"
    );
}

#[test]
fn an_index_that_names_no_element_is_unresolved() {
    for (from, to) in [
        ("r[1].p1", "r[2].p1"),
        ("r[1].p1", "r.p1"),
        ("u2.vss", "u2[0].vss"),
    ] {
        assert_eq!(codes(&indexed().replace(from, to)), ["R20201"], "{to}");
    }
}

#[test]
fn a_name_is_declared_once_indexed_or_not() {
    let text = indexed().replace("part r[2]: res;", "part r[2]: res;\n    part r: res;");
    match compile(&text) {
        Err(Failure::NotBuilt { what, .. }) => assert!(what.contains("declared twice"), "{what}"),
        other => panic!("{other:?}"),
    }
}
