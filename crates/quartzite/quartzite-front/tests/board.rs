//! Rows 81 and 82 of the slice 2 plan (package WP-F1): the board carry is accepted before stage 1,
//! and `board.led` binds to its pin, polarity and safe level (quartzite 16.1, 5.1; cuprite 7.12,
//! N14-Q247). Fixtures: `conformance/quartzite/_fixtures/g4/` and the sealed `sensor_board` rev b
//! carry.

use quartzite_front::{
    Board, FactDb, File, FrontDefect, FrontFailure, PinFact, PinRole, UnusedMode, bind_board,
    compile_facts,
};
use regolith_carry::{Carry, KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;
use regolith_num::Exact;

const G4: &str = "conformance/quartzite/_fixtures/g4";
const BOARD: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";

fn repo(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(rel)
}

fn facts() -> FactDb {
    let mut names: Vec<String> = std::fs::read_dir(repo(G4))
        .expect("the g4 fixtures")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .into_string()
                .expect("ASCII")
        })
        .collect();
    names.sort();
    let files: Vec<(String, Vec<u8>)> = names
        .into_iter()
        .map(|n| {
            let path = format!("{G4}/{n}");
            let bytes = std::fs::read(repo(&path)).expect("a fact file");
            (path, bytes)
        })
        .collect();
    let refs: Vec<File<'_>> = files
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    compile_facts(&refs).expect("the g4 facts compile")
}

fn carry() -> Carry {
    let bytes = std::fs::read(repo(BOARD)).expect("the fixture carry");
    parse(&bytes, KindRegistry::builtin(), &[PROFILE_V1]).expect("the fixture carry is accepted")
}

fn bind(c: &Carry) -> Result<Board, FrontFailure> {
    bind_board(&Symbol::new("board"), c, &facts())
}

fn user_codes(f: FrontFailure) -> Vec<String> {
    match f {
        FrontFailure::User(ds) => ds.iter().map(|d| d.code().to_string()).collect(),
        FrontFailure::Defect(d) => panic!("a defect, not a user diagnostic: {d:?}"),
    }
}

#[test]
fn a_carry_that_fails_acceptance_is_refused_with_its_kernel_code() {
    // The file path: `regolith-carry` refuses the bytes before any stage 1 work.
    let text = std::fs::read_to_string(repo(BOARD)).expect("the fixture carry");
    let bad = text.replacen("status: ok", "status: bogus", 1);
    let e = parse(bad.as_bytes(), KindRegistry::builtin(), &[PROFILE_V1]).expect_err("refused");
    assert_eq!(e.code().to_string(), "R00811");
    // The in-memory path: a carry built or changed in memory is refused by `bind_board` with
    // the same kernel code, before stage 1 reads a source.
    let mut c = carry();
    c.header_mut().set("status", "bogus");
    assert_eq!(user_codes(bind(&c).expect_err("refused")), ["R00811"]);
    let mut c = carry();
    c.header_mut().set("kind", "NoSuchKind@1");
    assert_eq!(user_codes(bind(&c).expect_err("refused")), ["R00803"]);
}

#[test]
fn board_led_binds_to_its_pin_polarity_and_safe_level() {
    let b = bind(&carry()).expect("bound");
    assert_eq!(b.alias().as_str(), "board");
    assert_eq!(b.mcu().as_str(), "u2");
    assert_eq!(b.mcu_identity().as_str(), "lib.st.stm32g474ceu6");
    assert_eq!(
        b.pin(&Symbol::new("led")),
        Some(&PinFact {
            net: Symbol::new("led"),
            pin: Symbol::new("pa5"),
            port: Symbol::new("gpioa"),
            bit: 5,
            role: PinRole::GpioOut,
            active_high: true,
            safe_high: Some(false),
        })
    );
    assert_eq!(b.pin(&Symbol::new("no_such_net")), None);
    assert_eq!(b.unused(), Some(UnusedMode::Analog));
    assert!(!b.has_identity());
    assert_eq!(
        b.sysclk_hz().expect("one run clock"),
        Some(Exact::from_int(170_000_000))
    );
}

#[test]
fn a_net_of_an_unbuilt_kind_is_refused_only_where_it_is_named() {
    let text = std::fs::read_to_string(repo(BOARD)).expect("the fixture carry");
    let mut c = carry();
    let nets = text
        .lines()
        .find_map(|l| l.strip_prefix("nets: "))
        .expect("a nets line")
        .replace("gpio.out", "gpio.in");
    let v = regolith_carry::Value::parse(&nets).expect("a value");
    let mut values = c.values().expect("values").clone();
    values.insert("nets", v);
    c.set_section(regolith_carry::SectionName::Values, Some(values));
    c.seal();
    let b = bind(&c).expect("binds");
    let led = Symbol::new("led");
    assert!(b.pin(&led).is_none());
    let why = b.unbuilt(&led).expect("a reason");
    assert!(why.contains("gpio.in"), "{why}");
}

#[test]
fn a_carry_for_another_part_is_q07009() {
    let text = std::fs::read_to_string(repo(BOARD)).expect("the fixture carry");
    let mut c = carry();
    let parts = text
        .lines()
        .find_map(|l| l.strip_prefix("parts: "))
        .expect("a parts line")
        .replace("stm32g474ceu6", "stm32g431cbu6");
    let v = regolith_carry::Value::parse(&parts).expect("a value");
    let mut values = c.values().expect("values").clone();
    values.insert("parts", v);
    c.set_section(regolith_carry::SectionName::Values, Some(values));
    c.seal();
    assert_eq!(user_codes(bind(&c).expect_err("absent")), ["Q07009"]);
}

#[test]
fn a_strap_identity_is_a_board_identity() {
    let mut c = carry();
    let v = regolith_carry::Value::parse("{ strap: { levels: [low], pins: [u2.pc13] } }")
        .expect("a value");
    let mut values = c.values().expect("values").clone();
    values.insert("identity", v);
    c.set_section(regolith_carry::SectionName::Values, Some(values));
    c.seal();
    assert!(bind(&c).expect("bound").has_identity());
}

#[test]
fn the_board_fact_base_resolves_its_use_line() {
    let b = bind(&carry()).expect("bound");
    let src = "use cuprite:sensor_board@b.board_netlist as board;\n";
    let q = Some(regolith_syntax::Product::Quartzite);
    let p = regolith_syntax::parse(src, q);
    let (ast, _) = regolith_syntax::lower(src, &p.cst, q, regolith_syntax::KeywordTable::builtin());
    let tir = regolith_tir::resolve_and_type(&ast, b.fact_base()).expect("resolved");
    assert_eq!(tir.uses().len(), 1);
    assert_eq!(tir.uses()[0].alias.as_str(), "board");
    assert_eq!(tir.uses()[0].carry, 0);
}

/// N14-Q256: a carry's MCU identity matches a facet only when the facet states that identity; a
/// sibling package whose name starts with the same family (`ret6` against the `ceu6` facet) is
/// `Q07009 hardware_absent`, not a file-name match.
#[test]
fn a_carry_identity_the_facet_does_not_state_is_q07009() {
    let text = std::fs::read_to_string(repo(BOARD)).expect("the fixture carry");
    let mut c = carry();
    let parts = text
        .lines()
        .find_map(|l| l.strip_prefix("parts: "))
        .expect("a parts line")
        .replace("stm32g474ceu6", "stm32g474ret6");
    let v = regolith_carry::Value::parse(&parts).expect("a value");
    let mut values = c.values().expect("values").clone();
    values.insert("parts", v);
    c.set_section(regolith_carry::SectionName::Values, Some(values));
    c.seal();
    assert_eq!(user_codes(bind(&c).expect_err("absent")), ["Q07009"]);
}

#[test]
fn a_pin_the_facts_do_not_state_is_refused_only_where_it_is_named() {
    let text = std::fs::read_to_string(repo(BOARD)).expect("the fixture carry");
    let mut c = carry();
    let nets = text
        .lines()
        .find_map(|l| l.strip_prefix("nets: "))
        .expect("a nets line")
        .replace("u2.pa5", "u2.pb7");
    let v = regolith_carry::Value::parse(&nets).expect("a value");
    let mut values = c.values().expect("values").clone();
    values.insert("nets", v);
    c.set_section(regolith_carry::SectionName::Values, Some(values));
    c.seal();
    let b = bind(&c).expect("binds");
    let led = Symbol::new("led");
    assert!(b.pin(&led).is_none());
    let codes: Vec<String> = b
        .refused(&led)
        .expect("a refusal")
        .iter()
        .map(|d| d.code().to_string())
        .collect();
    assert!(codes[0].starts_with("Q07009"), "{codes:?}");
}

/// Decision N14-Q284: the core clock is read from the MCU's rows in the `run` state, whatever
/// the board calls its modes.
#[test]
fn the_core_clock_is_that_of_the_run_state_rows() {
    let modes = |rows: &str| {
        let mut c = carry();
        let v = regolith_carry::Value::parse(rows).expect("a value");
        let mut values = c.values().expect("values").clone();
        values.insert("power_modes", v);
        c.set_section(regolith_carry::SectionName::Values, Some(values));
        c.seal();
        bind(&c).expect("binds").sysclk_hz()
    };
    let one = modes(
        "{ brake: { u2: { state: run, sysclk: 170MHz } }, \
           doze: { u2: { state: stop, sysclk: 16MHz } }, \
           drive: { u2: { state: run, sysclk: 170MHz } } }",
    );
    assert_eq!(one.expect("one"), Some(Exact::from_int(170_000_000)));
    let none = modes("{ drive: { u2: { state: run } } }");
    assert_eq!(none.expect("none"), None);
    let two = modes(
        "{ drive: { u2: { state: run, sysclk: 170MHz } }, \
           slow: { u2: { state: run, sysclk: 16MHz } } }",
    );
    assert!(matches!(
        two,
        Err(FrontFailure::Defect(FrontDefect::Unsupported(_)))
    ));
}
