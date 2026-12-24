//! `BoardNetlist@1` from `.cup` source (cuprite 7.12).

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source, read_facets};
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
        "{ v3v3: { from: u9.o, members: [{ pin: u2.vdd }, { pin: u2.vdda }, { pin: u2.vref_p }, { pin: u2.vbat }] } }"
    );
    assert_eq!(
        field(&v, &["refs"]),
        "{ gnd: { kind: ground, members: [{ pin: u2.vss }, { pin: u2.ep }, { pin: r_ledpd.p2 }, { pin: d1.k }] } }"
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
    let moved = BOARD
        .replace("u2.vref_p, u2.vbat }", "u2.vref_p }")
        .replace("r_ledpd.p2, d1.k", "r_ledpd.p2, d1.k, u2.vbat");
    assert_ne!(h(BOARD), h(&moved));
    assert_eq!(h(BOARD), h(&BOARD.replace("170MHz", "16MHz")));
}

fn codes(text: &str) -> Vec<String> {
    codes_of(compile(text))
}

fn codes_of(out: Result<Compiled, Failure>) -> Vec<String> {
    match out {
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
            "part u9: generic.ferrite { z: 600ohm }",
            "generic.ferrite",
        ),
        (
            "    unused u2: analog;",
            "    rail q from [] { }",
            "empty `from` list",
        ),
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
    // the rail's source `u9.o` is no `power_out` pin and no port role: its count is not read
    assert_eq!(out.skipped, ["require", "testpoint", "rail_source"]);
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
    assert_eq!(codes(&text), ["C53126"]);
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
             unused { q[0].s, q[0].d, q[0].tab, q[1].s, q[1].d, q[1].tab }: nc;\n\
             unused { r_b.p2, r_b.p3, r_b.p4, r_b.p5, r_b.p6, r_b.p7, r_b.p8 }: nc;\n\
             unused { drv.o }: nc;\n\
             testpoint tp_gl: Probe { net: g_l, class: .pogo, side: .bottom }\n\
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
    assert_eq!(field(&v, &["roles", "brake", "brake_sink"]), "g_l");
    assert_eq!(field(&v, &["roles", "brake", "brake_bypass"]), "g_h");
}

#[test]
fn gate_and_pwm_roles_follow_the_driver_through_a_series_resistor() {
    let text = esc_shaped()
        .replace("part drv: vsrc;", "part drv: hb;\n             part r_g: rg;")
        .replace("unused { drv.o }: nc;", "unused { drv.vcc, drv.gnd }: nc;")
        .replace(
            "use lib.fx.vin_hdr as hdr;",
            "use lib.fx.vin_hdr as hdr;\nuse lib.example.gate_driver_hb_60v as hb;\nuse lib.example.r_10k_0603_0p1pct as rg;",
        )
        .replace("net g_h: push_pull { q[0].g, j1.1 }", "net g_h: push_pull { drv.out_h, r_g.p1 }\n             net g_hg: push_pull { r_g.p2, q[0].g, j1.1 }")
        .replace(
            "net g_l: push_pull { q[1].g }",
            "net g_l: push_pull { drv.out_l, q[1].g }\n             net p_h: push_pull { u2.pa8, drv.in_h }\n             net p_l: push_pull { u2.pa9, drv.in_l }",
        );
    let v = values(&print(&compile(&text).expect("compiles").carry));
    let roles = |role| field(&v, &["roles", "brake", role]);
    assert_eq!(roles("gate_hi[0]"), "[g_h, g_hg]");
    assert_eq!(roles("gate_lo[0]"), "[g_l]");
    assert_eq!(roles("pwm_hi[0]"), "p_h");
    assert_eq!(roles("pwm_lo[0]"), "p_l");
    assert_eq!(roles("brake_bypass"), "g_hg");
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

/// An instance of a std pattern gives every parameter once (decision N14-M245).
#[test]
fn a_std_instance_with_an_unknown_or_repeated_parameter_is_refused() {
    for (to, why) in [
        ("driver: drv, bogus: drv)", "unknown"),
        ("driver: drv, driver: drv)", "twice"),
    ] {
        assert_eq!(
            codes(&esc_shaped().replace("driver: drv)", to)),
            ["C53108"],
            "{why}"
        );
    }
}

/// A pin written twice in one net counts once; in two nets it is refused (decision N14-M244).
#[test]
fn a_pin_stands_in_one_net() {
    let twice = BOARD.replace("r_led.p1, r_ledpd.p1", "r_led.p1, r_led.p1, r_ledpd.p1");
    assert!(compile(&twice).is_ok());
    let two = BOARD.replace(
        "net led_a: analog { r_led.p2,",
        "net led_a: analog { r_led.p1, r_led.p2,",
    );
    assert_eq!(codes(&two), ["C53146"]);
}

/// A name is used once in a scope; the same name in two modules is fine (decisions N14-M243).
#[test]
fn a_name_is_used_once_in_a_scope() {
    for (from, to) in [
        ("net led_a:", "net led:"),
        ("rail v3v3 from", "rail d1 from"),
        ("ref gnd: ground", "ref u2: ground"),
    ] {
        assert_eq!(codes(&BOARD.replace(from, to)), ["C53126"], "{to}");
    }
}

/// Two modules may use the same name; one module may not use a name twice.
#[test]
fn a_name_is_used_once_in_a_module_scope() {
    let module = "module m_a() {\n  part r1: generic.resistor { r: 1kohm, size: 0402 }\n}\n\
                  module m_b() {\n  part r1: generic.resistor { r: 1kohm, size: 0402 }\n}\n";
    let two = BOARD.replace("board sensor_board", &format!("{module}board sensor_board"));
    assert!(compile(&two).is_ok());
}

/// A name used twice inside one module is refused.
#[test]
fn a_name_is_used_once_inside_a_module() {
    let module = "module m_a() {\n  part r1: generic.resistor { r: 1kohm, size: 0402 }\n}\n\
                  module m_b() {\n  part r1: generic.resistor { r: 1kohm, size: 0402 }\n}\n";
    let dup = module.replace(
        "module m_b() {\n  part r1",
        "module m_b() {\n  part r2: generic.resistor { r: 1kohm, size: 0402 }\n  part r2",
    );
    let bad = BOARD.replace("board sensor_board", &format!("{dup}board sensor_board"));
    assert_eq!(codes(&bad), ["C53126"]);
}

/// A module that places itself, directly or through others, is refused whether or not a board
/// places it (decision N14-M246).
#[test]
fn a_module_that_places_itself_is_refused() {
    let own = "module m_a() {\n  inst x = m_a();\n}\n";
    let ring = "module m_a() {\n  inst x = m_b();\n}\nmodule m_b() {\n  inst y = m_a();\n}\n";
    let chain = "module m_a() {\n  inst x = m_b();\n}\nmodule m_b() {\n}\n";
    for (text, ok) in [(own, false), (ring, false), (chain, true)] {
        let board = BOARD.replace("board sensor_board", &format!("{text}board sensor_board"));
        assert_eq!(compile(&board).is_ok(), ok, "{text}");
        if !ok {
            assert_eq!(codes(&board), ["C53131"], "{text}");
        }
    }
}

/// The board of `examples/blinky`, against the facet packages that workspace vendors.
fn blinky(edit: impl Fn(&str) -> String) -> Result<Compiled, Failure> {
    let pk = [
        (
            "lib.st",
            include_str!("../../../../examples/blinky/pkgs/lib.st/facets.cupp"),
        ),
        (
            "lib.ti",
            include_str!("../../../../examples/blinky/pkgs/lib.ti/facets.cupp"),
        ),
        (
            "lib.bosch",
            include_str!("../../../../examples/blinky/pkgs/lib.bosch/facets.cupp"),
        ),
        (
            "lib.jst",
            include_str!("../../../../examples/blinky/pkgs/lib.jst/facets.cupp"),
        ),
        (
            "lib.tag_connect",
            include_str!("../../../../examples/blinky/pkgs/lib.tag_connect/facets.cupp"),
        ),
        (
            "lib.generic",
            include_str!("../../../../examples/blinky/pkgs/lib.generic/facets.cupp"),
        ),
    ];
    let facets: Vec<(&str, Source<'_>)> = pk
        .iter()
        .map(|(name, text)| (*name, Source { path: name, text }))
        .collect();
    let text = edit(include_str!(
        "../../../../examples/blinky/board/sensor_board.cup"
    ));
    let board = Source {
        path: "board/sensor_board.cup",
        text: &text,
    };
    compile_board(board, &facets)
}

fn blinky_values(from: &str, to: &str) -> Vec<(String, Value)> {
    let out = blinky(|t| {
        assert!(t.contains(from), "{from}");
        t.replace(from, to)
    });
    values(&print(&out.expect("compiles").carry))
}

/// Every leaf under `want`, as `(path, text)`.
fn leaves(prefix: &str, want: &Value, out: &mut Vec<(String, String)>) {
    match want.as_map() {
        Some(m) => {
            for (k, v) in m {
                leaves(&format!("{prefix}/{k}"), v, out);
            }
        }
        None => out.push((prefix.to_owned(), want.print())),
    }
}

/// The fixture is a subset of the netlist: every leaf it states is ours, but for the two
/// fields its notes call fixture hashes.
#[test]
fn the_blinky_board_netlist_holds_every_fact_of_the_authored_fixture() {
    let out = blinky(str::to_owned).expect("compiles");
    let ours = values(&print(&out.carry));
    let mut want = Vec::new();
    for (k, v) in values(FIXTURE) {
        if !["h_phys", "source"].contains(&k.as_str()) {
            leaves(&k, &v, &mut want);
        }
    }
    want.retain(|(path, _)| !path.ends_with("/facet_hash"));
    assert!(want.len() > 8, "{want:?}");
    for (path, text) in want {
        let path: Vec<&str> = path.split('/').collect();
        assert_eq!(field(&ours, &path), text, "{path:?}");
    }
    for row in ["assumed", "correlated", "leak_allowed", "parasitic"] {
        assert!(
            out.skipped.iter().any(|s| s == row),
            "{row}: {:?}",
            out.skipped
        );
    }
}

#[test]
fn an_unpicked_generic_part_is_a_row_of_its_spec() {
    let v = blinky_values("board sensor_board", "board sensor_board");
    let parts = field(&v, &["parts"]);
    assert_eq!(parts.matches("identity: generic.").count(), 17, "{parts}");
    assert_eq!(field(&v, &["parts", "r_sda", "class"]), "resistor");
    assert_eq!(field(&v, &["parts", "r_sda", "facet_hash"]), "none");
    assert_eq!(
        field(&v, &["parts", "r_sda", "identity"]),
        "generic.resistor"
    );
    assert_eq!(
        field(&v, &["parts", "r_sda", "spec"]),
        "{ r: \"2.2kohm +/- 1% ~ norm(3sigma)\", size: \"0402\" }"
    );
    assert_eq!(field(&v, &["parts", "l1", "class"]), "inductor");
    assert_eq!(field(&v, &["parts", "c_in", "class"]), "capacitor");
}

#[test]
fn h_phys_reads_the_nominal_of_a_generic_part_and_nothing_else_of_its_value() {
    let h = |from: &str, to: &str| field(&blinky_values(from, to), &["h_phys"]);
    let base = h("board sensor_board", "board sensor_board");
    let sda = "r_sda: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }";
    let as_is = |r: &str, size: &str| format!("r_sda: generic.resistor {{ r: {r}, size: {size} }}");
    assert_eq!(base, h(sda, &as_is("2200ohm +/- 5%", "0402")));
    assert_ne!(
        base,
        h(sda, &as_is("2.3kohm +/- 1% ~ norm(3sigma)", "0402"))
    );
    assert_ne!(
        base,
        h(sda, &as_is("2.2kohm +/- 1% ~ norm(3sigma)", "0603"))
    );
    assert_ne!(base, h(sda, &as_is(">= 2.2kohm", "0402")));
    assert_eq!(
        h(sda, &as_is(">= 2.2kohm", "0402")),
        h(sda, &as_is("2kohm..=3kohm", "0402"))
    );
    let cap = "c: 4.7uF.tol(-20%, +10%) ~ uniform";
    assert_eq!(base, h(cap, "c: 4700nF.tol(-20%, +10%) ~ uniform"));
}

#[test]
fn a_generic_part_has_its_class_pins_only() {
    let wrong = |from: &str, to: &str| codes_of(blinky(|t| t.replace(from, to)));
    assert_eq!(wrong("r_sda.p2", "r_sda.a"), ["R20201"]);
    assert_eq!(wrong("l1.p2 }", "l1.p3 }"), ["R20201"]);
    assert_eq!(
        wrong(
            "r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }\n    part r_scl",
            "r: 2.2nF }\n    part r_scl"
        ),
        ["R25301"]
    );
}

#[test]
fn a_connector_variant_takes_a_count_the_family_has() {
    let j3 = "connector j3: jst_ph.receptacle(3)";
    let v = blinky_values(j3, j3);
    assert_eq!(
        field(&v, &["parts", "j3", "identity"]),
        "lib.jst.ph.receptacle(3)"
    );
    let wrong = |to: &str| codes_of(blinky(|t| t.replace(j3, to)));
    assert_eq!(wrong("connector j3: jst_ph.receptacle(99)"), ["C51301"]);
    assert_eq!(wrong("connector j3: jst_ph.header(3)"), ["R20201"]);
    // Position 3 is a net member, so two positions do not hold it.
    assert_eq!(wrong("connector j3: jst_ph.receptacle(2)"), ["R20201"]);
}

#[test]
fn a_bond_joins_two_declared_references() {
    let v = blinky_values("board sensor_board", "board sensor_board");
    assert_eq!(
        field(&v, &["refs", "chassis"]),
        "{ kind: chassis, members: [] }"
    );
    assert_eq!(field(&v, &["bonds"]), "[{ a: gnd, at: mh1, b: chassis }]");
    let wrong = |to: &str| codes_of(blinky(|t| t.replace("bond gnd -> chassis at mh1;", to)));
    assert_eq!(wrong("bond gnd -> earth at mh1;"), ["R20201"]);
    assert_eq!(wrong("bond gnd -> chassis at mh9;"), ["R20201"]);
    let h = |to: &str| {
        field(
            &blinky_values("bond gnd -> chassis at mh1;", to),
            &["h_phys"],
        )
    };
    assert_ne!(h("bond gnd -> chassis at mh1;"), h(""));
}

#[test]
fn a_strap_boot_mode_names_a_strap_net() {
    let row = "boot u2 { mode: register(nSWBOOT0, nBOOT0, reset: 0b01) -> .flash";
    let v = blinky_values(row, "boot u2 { mode: strap(imu_addr) -> .flash");
    assert_eq!(
        field(&v, &["boot", "u2"]),
        "{ debug: swd, mode: flash, reset: u2.nrst }"
    );
    for net in ["sda1", "no_such"] {
        let to = format!("boot u2 {{ mode: strap(imu_addr, {net}) -> .flash");
        assert_eq!(
            codes_of(blinky(|t| t.replace(row, &to))),
            ["R20201"],
            "{net}"
        );
    }
}

#[test]
fn a_bus_expands_to_one_net_per_proto_signal() {
    let src = include_str!(
        "../../../../conformance/cuprite/C53113_bus_role_unpaired/accept/src/board.cup"
    );
    let head = "use lib.fx.fx_i2c_ctl_pu;\nuse lib.fx.fx_i2c_tgt;\n";
    let v = values(&print(
        &compile(&format!("{head}{src}")).expect("compiles").carry,
    ));
    assert_eq!(
        field(&v, &["nets"]),
        "{ i2c_main.scl: { members: [{ pin: m.scl }, { pin: s.scl }], type: open_drain }, \
         i2c_main.sda: { members: [{ pin: m.sda }, { pin: s.sda }], type: open_drain } }"
    );
}

#[test]
fn a_pin_in_two_member_lists_names_both_lists_and_both_lines() {
    let text = BOARD.replace(
        "{ u2.vdd, u2.vdda, u2.vref_p, u2.vbat }",
        "{ u2.vdd, u2.vdda, u2.vref_p, u2.vbat, d1.k }",
    );
    let Err(Failure::User(ds)) = compile(&text) else {
        panic!("a pin on a ground and a rail must be refused");
    };
    let [d] = ds.as_slice() else {
        panic!("{} diagnostics", ds.len());
    };
    assert_eq!(d.code().to_string(), "C53146");
    let what = format!("{d:?}");
    assert!(what.contains("d1.k"), "{what}");
    assert!(what.contains("gnd") && what.contains("v3v3"), "{what}");
}

#[test]
fn edge_arbitrated_by_and_source_clauses_compile_and_are_named() {
    let text = BOARD
        .replace(
            "net led: push_pull {",
            "net led: push_pull edge 10ns..=50ns arbitrated_by u9 {",
        )
        .replace(
            "net led_a: analog { r_led.p2, d1.a }",
            "net led_a: analog { r_led.p2, d1.a } source \"fixture\"",
        )
        .replace(
            "rail v3v3 from u9.o { u2.vdd, u2.vdda, u2.vref_p, u2.vbat };",
            "rail v3v3 from u9.o arbitrated_by u9 { u2.vdd, u2.vdda, u2.vref_p, u2.vbat } source \"fixture\";",
        );
    let out = compile(&text).expect("the forms of 7.3a compile");
    for what in ["arbitrated_by", "edge"] {
        assert!(
            out.skipped.iter().any(|s| s == what),
            "{what}: {:?}",
            out.skipped
        );
    }
    // N14-L922: a `source` locator states no claim and is not named.
    assert!(
        !out.skipped.iter().any(|s| s == "source"),
        "{:?}",
        out.skipped
    );
}

#[test]
fn the_built_in_gpio_rows_are_every_signal_pins() {
    for f in ["gpio.in_pu", "gpio.in_pd", "gpio.any", "gpio.in"] {
        let text = BOARD.replace("u2.pa5 as gpio.out", &format!("u2.pa5 as {f}"));
        compile(&text).unwrap_or_else(|e| panic!("{f}: {e:?}"));
    }
    let text = BOARD.replace("u2.pa5 as gpio.out", "u2.pa5 as gpio.nope");
    assert!(matches!(compile(&text), Err(Failure::User { .. })));
}

/// [`BOARD`] with `row` added before its `unused u2` line.
fn with_row(row: &str) -> String {
    BOARD.replace(
        "    unused u2: analog;",
        &format!("    {row}\n    unused u2: analog;"),
    )
}

#[test]
fn a_require_row_naming_something_undeclared_is_refused_at_the_name() {
    for row in [
        "require part_temp q9: <= 85degC ref .pad;",
        "require budget: nowhere.i_load <= 1mA over power_mode;",
        "require progress clamp: on t_gone within 300ns proved_by quartzite:x.y;",
        "require progress clamp: on led within 300ns when t_gone > 3V proved_by quartzite:x.y;",
    ] {
        assert_eq!(codes(&with_row(row)), ["R20201"], "{row}");
    }
}

#[test]
fn a_require_row_naming_declared_things_is_not_refused() {
    for row in [
        "require part_temp u2: <= 85degC ref .pad;",
        "require budget: v3v3.i_load <= 1mA over power_mode;",
        "require progress clamp: on led within 300ns proved_by quartzite:x.y;",
        "require budget: yield(v3v3.i_load, interval: 3sigma) <= 1mA;",
    ] {
        compile(&with_row(row)).unwrap_or_else(|e| panic!("{row}: {e:?}"));
    }
}

#[test]
fn a_two_word_require_head_that_is_no_row_kind_is_refused_and_names_the_word() {
    let Err(Failure::User(ds)) = compile(&with_row("require thermal u2: <= 85degC;")) else {
        panic!("expected a refusal");
    };
    assert_eq!(ds.len(), 1);
    assert_eq!(ds[0].code().to_string(), "R10201");
    assert!(format!("{:?}", ds[0]).contains("`thermal` is no row kind"));
    // A one-word head is a named claim and stays legal.
    compile(&with_row("require thermal: u2.temp <= 85degC;")).expect("named claim");
}

#[test]
fn a_facet_class_outside_the_list_is_refused() {
    let facet = "facet f {\n  mpn: \"X\", maker: \"m\", class: widget, package: \"P\"\n}\n";
    let bad = read_facets(Source {
        path: "x.cupp",
        text: facet,
    });
    assert!(matches!(bad, Err(Failure::User(_))), "{bad:?}");
}

/// C53110 fills its `<lo>..=<hi>` example, so the rendered message reads as text.
#[test]
fn board_declaration_missing_renders_a_filled_example() {
    let Err(Failure::User(ds)) = compile(&BOARD.replace("    derating: none;\n", "")) else {
        panic!("expected a user refusal");
    };
    let reg = regolith_diag::Registry::builtin();
    let j = regolith_diag::render_json(&ds[0], reg).expect("registered");
    let m = j["message"].as_str().expect("message");
    assert!(m.contains("-40 degC..=85 degC"), "{m}");
    assert!(!m.contains("<lo>") && !m.contains("<hi>"), "{m}");
}
