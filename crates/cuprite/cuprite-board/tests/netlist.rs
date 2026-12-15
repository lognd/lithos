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
            "lib.example",
            include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.example/facets.cupp"),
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

/// [`BOARD`] with a connector, a port, a brake chopper, a strap identity and a power mode
/// with arguments.
fn esc_shaped() -> String {
    BOARD
        .replace(
            "board sensor_board rev b {",
            "use lib.fx.vin_hdr as hdr;\nuse lib.example.fet_40v_2m5 as fet;\n\
             board sensor_board rev b {\n\
             part q[2]: fet;\n\
             part r_b: res;\n\
             part drv: vsrc;\n\
             connector j1: hdr { side: .bottom }\n\
             connector j2: hdr { side: .bottom }\n\
             port vin: Power.dc.in on j2 {\n\
                 v_oc: 18Vdc..=30Vdc source \"spec 4.1\",\n\
                 surge: { level: 33Vdc, duration: 1ms } source \"bench\",\n\
                 pins { vin: 1, gnd: 2 },\n\
             }\n\
             inst brake = std.chopper(r: r_b, high: q[0], low: q[1], driver: drv) source \"x\";\n\
             rail vr from vin.vin { r_b.p1 }\n\
             net g_h: push_pull { q[0].g, j1.1 }\n\
             net g_l: push_pull { q[1].g }\n\
             net id0: strap { u2.pc13, j1.2 }\n\
             identity: strap(u2.pc13, levels: [low]);\n\
             power_mode drive(f_pwm: 20kHz, align: .center) brake { u2: run(sysclk: 170MHz) }",
        )
        .replace("u2.vss,", "u2.vss, vin.gnd,")
}

#[test]
fn a_port_member_is_the_connector_position_it_binds() {
    let v = values(&print(&compile(&esc_shaped()).expect("compiles").carry));
    assert!(field(&v, &["rails", "vr", "from"]).contains("j2.1"));
    assert!(field(&v, &["refs", "gnd", "members"]).contains("j2.2"));
    assert_eq!(field(&v, &["parts", "j1", "class"]), "connector");
    assert_eq!(field(&v, &["ports", "vin", "connector"]), "j2");
    assert_eq!(field(&v, &["ports", "vin", "proto"]), "Power.dc.in");
    let v_oc = field(&v, &["ports", "vin", "fields", "v_oc"]);
    assert!(
        v_oc.contains("18Vdc..=30Vdc") && v_oc.contains("spec 4.1"),
        "{v_oc}"
    );
    assert!(field(&v, &["ports", "vin", "fields", "surge"]).contains("duration: 1ms"));
}

#[test]
fn a_chopper_derives_its_gate_net_roles() {
    let v = values(&print(&compile(&esc_shaped()).expect("compiles").carry));
    assert_eq!(field(&v, &["roles", "brake.brake_sink"]), "g_l");
    assert_eq!(field(&v, &["roles", "brake.brake_bypass"]), "g_h");
}

#[test]
fn a_strap_identity_and_mode_arguments_are_carried() {
    let v = values(&print(&compile(&esc_shaped()).expect("compiles").carry));
    let identity = field(&v, &["identity", "strap"]);
    assert!(
        identity.contains("u2.pc13") && identity.contains("low"),
        "{identity}"
    );
    assert_eq!(field(&v, &["mode_args", "drive", "f_pwm"]), "20kHz");
    assert_eq!(field(&v, &["mode_args", "drive", "align"]), "center");
    assert!(field(&v, &["power_modes", "brake"]).contains("170MHz"));
}

#[test]
fn a_wrong_port_instance_or_identity_is_refused() {
    for (from, to, code) in [
        ("from vin.vin", "from vin.nope", "R20201"),
        ("gnd: 2 },", "gnd: 7 },", "R20201"),
        ("Power.dc.in on j2", "Power.dc.in on j9", "R20201"),
        ("driver: drv)", "driver: nothing)", "C53108"),
        ("low: q[1], ", "", "C53108"),
        ("strap(u2.pc13,", "strap(u2.pz9,", "R20201"),
    ] {
        assert_eq!(codes(&esc_shaped().replace(from, to)), [code], "{to}");
    }
}
