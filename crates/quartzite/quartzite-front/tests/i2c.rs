//! The I2C master claim (quartzite 19.1, tickets ~TC5ZHYY and ~CSTMY1B, N14-L471 and its follow-up
//! row): the speed becomes the `TIMINGR` word by a lookup in the chip-data `timingr` table, never a
//! solver. Each row states a (kernel clock, speed) pair, the word, and the rise time, fall time and
//! filter settings it was computed for; the claim checks them against the board's `i2c_bus` edge
//! times and the mode limit (`Q03517`). A pair no row states, and a board that states no edge time,
//! refuse (`Q07009`). All table values are fixtures, not verified against RM0440. The facts are the
//! g4 fixtures with `_fixtures/i2c/` and the serial clock gates laid over them.

mod common;

use quartzite_front::{
    Board, FactDb, File, FrontFailure, I2cTake, Items, LetValue, bind_board, check_program,
    compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, Value, parse};
use regolith_diag::Symbol;

const G4: &str = "conformance/quartzite/_fixtures/g4";
const I2C: &str = "conformance/quartzite/_fixtures/i2c";
const SERIAL: &str = "conformance/quartzite/_fixtures/serial";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const BLINKY: &str = "examples/blinky/blinky/blinky.qz";

/// The bus a good board states: faster edges than every fixture row assumes at 400 kHz and below.
const BUS: &str = "{ i2c1: { fall: 80ns, rise: 250ns } }";

fn repo(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(rel)
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(repo(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The g4 facet with the `i2c1` clock gate and kernel, and the `i2c` kernel clock in the solved entry.
fn facet(kernel: &str) -> String {
    let text = read(&format!("{G4}/stm32g474.qzf"));
    let text = text.replace("timer: 170MHz,", &format!("timer: 170MHz, i2c: {kernel},"));
    text.lines()
        .map(|l| {
            if l.starts_with("peripheral i2c1:") {
                "peripheral i2c1: I2C_V2 @ 0x4000_5400 { gate: rcc.APB1ENR1.I2C1EN; kernel: i2c; }"
                    .to_owned()
            } else {
                l.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn facts_with(kernel: &str, block: impl Fn(String) -> String) -> FactDb {
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(repo(G4))
        .expect("the g4 fixtures")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .map(|n| {
            let text = match n.as_str() {
                "stm32g474.qzf" => facet(kernel),
                "i2c_v2.qzp" => block(read(&format!("{I2C}/{n}"))),
                "rcc_g4.qzp" => read(&format!("{SERIAL}/{n}")),
                _ => read(&format!("{G4}/{n}")),
            };
            (format!("{G4}/{n}"), text.into_bytes())
        })
        .collect();
    files.sort();
    let refs: Vec<File<'_>> = files
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    compile_facts(&refs).expect("the i2c facts compile")
}

fn board(facts: &FactDb, bus: Option<&str>) -> Board {
    let text = read(CARRY);
    let carry = parse(text.as_bytes(), KindRegistry::builtin(), &[PROFILE_V1]).expect("accepted");
    let mut carry = common::with_pwm(carry, &text);
    if let Some(bus) = bus {
        let mut values = carry.values().expect("values").clone();
        values.insert("i2c_bus", Value::parse(bus).expect("the bus"));
        carry.set_section(regolith_carry::SectionName::Values, Some(values));
        carry.seal();
    }
    bind_board(&Symbol::new("board"), &carry, facts).expect("bound")
}

fn run(
    lets: &str,
    kernel: &str,
    bus: Option<&str>,
    block: impl Fn(String) -> String,
) -> Result<Items, FrontFailure> {
    let src = format!("{}\n{lets}", read(BLINKY));
    let facts = facts_with(kernel, block);
    let files = [File {
        path: BLINKY,
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board(&facts, bus), &facts).map(|c| c.items)
}

fn program(lets: &str) -> Result<Items, FrontFailure> {
    run(lets, "170MHz", Some(BUS), |t| t)
}

fn text_of(r: Result<Items, FrontFailure>) -> String {
    match r {
        Err(FrontFailure::User(ds)) => ds
            .iter()
            .map(|d| format!("{} {:?}", d.code(), d))
            .collect::<Vec<_>>()
            .join("\n"),
        Err(FrontFailure::Defect(d)) => format!("{d:?}"),
        Ok(_) => panic!("accepted"),
    }
}

fn refused(lets: &str) -> String {
    text_of(program(lets))
}

fn i2c(items: &Items) -> I2cTake {
    match items
        .lets
        .iter()
        .map(|l| &l.value)
        .find(|v| matches!(v, LetValue::I2c(_)))
    {
        Some(LetValue::I2c(t)) => t.clone(),
        v => panic!("{v:?}"),
    }
}

#[test]
fn a_listed_pair_gives_the_row_word_and_its_assumptions() {
    let t = i2c(&program("let bus = board.i2c1.claim(speed: 400kHz);\n")
        .unwrap_or_else(|e| panic!("{e:?}")));
    assert_eq!(
        (t.speed_hz, t.kernel_hz, t.timingr, t.row.as_str()),
        (400_000, 170_000_000, 0x2000_0400, "fm_400k")
    );
    assert_eq!((t.anfoff, t.dnf), (false, 0));
    // the row's assumed edge times, not the board's
    assert_eq!(
        t.rise,
        regolith_num::Exact::ratio(300, 1_000_000_000).unwrap()
    );
    assert_eq!(
        t.fall,
        regolith_num::Exact::ratio(100, 1_000_000_000).unwrap()
    );
}

#[test]
fn each_listed_speed_gives_its_own_word() {
    for (speed, word, bus) in [
        ("100kHz", 0x1000_0100, BUS),
        ("1MHz", 0x3000_1000, "{ i2c1: { fall: 80ns, rise: 100ns } }"),
    ] {
        let items = run(
            &format!("let bus = board.i2c1.claim(speed: {speed});\n"),
            "170MHz",
            Some(bus),
            |t| t,
        )
        .unwrap_or_else(|e| panic!("{speed}: {e:?}"));
        assert_eq!(i2c(&items).timingr, word, "{speed}");
    }
}

#[test]
fn an_i2c_take_without_speed_is_q07207() {
    let text = refused("let bus = board.i2c1.claim();\n");
    assert!(text.contains("Q07207") && text.contains("i2c1"), "{text}");
}

#[test]
fn a_speed_the_table_lacks_is_q07009_listing_the_rows() {
    let text = refused("let bus = board.i2c1.claim(speed: 350kHz);\n");
    assert!(
        text.contains("Q07009") && text.contains("350000") && text.contains("timingr"),
        "{text}"
    );
    assert!(
        text.contains("400000") && !text.contains("UnsupportedAt"),
        "{text}"
    );
}

#[test]
fn a_kernel_clock_the_table_lacks_is_q07009() {
    let text = text_of(run(
        "let bus = board.i2c1.claim(speed: 400kHz);\n",
        "160MHz",
        Some(BUS),
        |t| t,
    ));
    assert!(
        text.contains("Q07009") && text.contains("160000000"),
        "{text}"
    );
}

#[test]
fn a_kernel_clock_band_is_refused_not_averaged() {
    let text = text_of(run(
        "let bus = board.i2c1.claim(speed: 400kHz);\n",
        "169MHz..=171MHz",
        Some(BUS),
        |t| t,
    ));
    assert!(
        text.contains("UnsupportedAt") && text.contains("band"),
        "{text}"
    );
}

#[test]
fn a_block_with_no_table_is_q07009() {
    let text = text_of(run(
        "let bus = board.i2c1.claim(speed: 400kHz);\n",
        "170MHz",
        Some(BUS),
        |t| {
            t.lines()
                .filter(|l| {
                    !l.trim_start().starts_with("fm_400k")
                        && !l.trim_start().starts_with("sm_100k")
                        && !l.trim_start().starts_with("fmp_1m")
                })
                .collect::<Vec<_>>()
                .join("\n")
        },
    ));
    assert!(text.contains("Q07009") && text.contains("none"), "{text}");
}

#[test]
fn a_block_with_no_start_i2c_is_q07009() {
    let text = text_of(run(
        "let bus = board.i2c1.claim(speed: 400kHz);\n",
        "170MHz",
        Some(BUS),
        |t| {
            t.lines()
                .filter(|l| !l.starts_with("sequence start_i2c"))
                .collect::<Vec<_>>()
                .join("\n")
        },
    ));
    assert!(
        text.contains("Q07009") && text.contains("start_i2c"),
        "{text}"
    );
}

#[test]
fn a_board_with_no_bus_edge_times_is_q07009_naming_the_field() {
    let text = text_of(run(
        "let bus = board.i2c1.claim(speed: 400kHz);\n",
        "170MHz",
        None,
        |t| t,
    ));
    assert!(
        text.contains("Q07009") && text.contains("i2c_bus.i2c1"),
        "{text}"
    );
}

#[test]
fn an_unstated_rise_or_fall_is_q07009_naming_it() {
    for (bus, field) in [
        ("{ i2c1: { fall: 80ns } }", "i2c_bus.i2c1.rise"),
        ("{ i2c1: { rise: 250ns } }", "i2c_bus.i2c1.fall"),
    ] {
        let text = text_of(run(
            "let bus = board.i2c1.claim(speed: 400kHz);\n",
            "170MHz",
            Some(bus),
            |t| t,
        ));
        assert!(
            text.contains("Q07009") && text.contains(field),
            "{field}: {text}"
        );
    }
}

#[test]
fn a_rise_above_the_row_is_q03517() {
    // The 400 kHz row assumes 300 ns; 301 ns is above it.
    let text = text_of(run(
        "let bus = board.i2c1.claim(speed: 400kHz);\n",
        "170MHz",
        Some("{ i2c1: { fall: 80ns, rise: 301ns } }"),
        |t| t,
    ));
    assert!(
        text.contains("Q03517") && text.contains("rise") && text.contains("301"),
        "{text}"
    );
}

#[test]
fn a_fall_above_the_row_is_q03517() {
    let text = text_of(run(
        "let bus = board.i2c1.claim(speed: 400kHz);\n",
        "170MHz",
        Some("{ i2c1: { fall: 101ns, rise: 250ns } }"),
        |t| t,
    ));
    assert!(
        text.contains("Q03517") && text.contains("fall") && text.contains("101"),
        "{text}"
    );
}

#[test]
fn a_rise_above_the_mode_limit_is_q03517_even_when_the_row_allows_it() {
    // A row that assumes 500 ns at 400 kHz would let 400 ns through; the Fm limit is 300 ns.
    let text = text_of(run(
        "let bus = board.i2c1.claim(speed: 400kHz);\n",
        "170MHz",
        Some("{ i2c1: { fall: 80ns, rise: 400ns } }"),
        |t| t.replace("rise: 300ns, fall: 100ns", "rise: 500ns, fall: 100ns"),
    ));
    assert!(
        text.contains("Q03517") && text.contains("mode limit"),
        "{text}"
    );
}

#[test]
fn an_edge_time_equal_to_the_row_is_accepted() {
    let items = run(
        "let bus = board.i2c1.claim(speed: 400kHz);\n",
        "170MHz",
        Some("{ i2c1: { fall: 100ns, rise: 300ns } }"),
        |t| t,
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(i2c(&items).timingr, 0x2000_0400);
}

#[test]
fn a_row_with_an_unstated_assumption_is_a_defect() {
    // A row states every key; none defaults (fail closed).
    let facts = std::panic::catch_unwind(|| {
        facts_with("170MHz", |t| t.replace(", rise: 300ns, fall: 100ns", ""))
    });
    assert!(facts.is_err(), "a row without rise and fall compiled");
}

#[test]
fn a_malformed_board_bus_time_is_unsupported() {
    let facts = facts_with("170MHz", |t| t);
    let text = read(CARRY);
    let carry = parse(text.as_bytes(), KindRegistry::builtin(), &[PROFILE_V1]).expect("accepted");
    let mut carry = common::with_pwm(carry, &text);
    let mut values = carry.values().expect("values").clone();
    values.insert(
        "i2c_bus",
        Value::parse("{ i2c1: { fall: 80ns, rise: fast } }").unwrap(),
    );
    carry.set_section(regolith_carry::SectionName::Values, Some(values));
    carry.seal();
    let e = bind_board(&Symbol::new("board"), &carry, &facts).expect_err("refused");
    assert!(format!("{e:?}").contains("i2c_bus.i2c1.rise"), "{e:?}");
}

#[test]
fn a_second_take_of_the_bus_is_q43001() {
    let text = refused(
        "let a = board.i2c1.claim(speed: 400kHz);\nlet b = board.i2c1.claim(speed: 400kHz);\n",
    );
    assert!(text.contains("Q43001"), "{text}");
}

#[test]
fn every_other_i2c_argument_is_refused_by_name() {
    let text = refused("let bus = board.i2c1.claim(speed: 400kHz, sda: board.pa9);\n");
    assert!(
        text.contains("UnsupportedAt") && text.contains("sda"),
        "{text}"
    );
}

#[test]
fn a_take_of_an_undeclared_peripheral_is_q07009_naming_it() {
    for name in ["usart2", "i2c2"] {
        let text = refused(&format!(
            "let p = board.{name}.claim(baud: 9600, frame: .8n1, tx_queue: 8, speed: 400kHz);\n"
        ));
        assert!(
            text.contains("Q07009") && text.contains(name) && !text.contains("5.1a"),
            "{text}"
        );
    }
}

#[test]
fn a_take_of_a_name_no_peripheral_family_owns_is_still_the_generic_refusal() {
    let text = refused("let p = board.can9.claim(speed: 1MHz);\n");
    assert!(text.contains("5.1a"), "{text}");
}
