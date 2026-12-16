//! The I2C master take (quartzite 19.1, ticket ~TC5ZHYY): a take without `speed:` is `Q07207`; every
//! other form is refused with the form named, because the spec does not define how a speed becomes
//! the I2C timing register (an open gap, not guessed here). A take of a peripheral the part facet
//! does not declare is `Q07009`, not the generic "not built" text.

mod common;

use quartzite_front::{
    Board, FactDb, File, FrontFailure, Items, bind_board, check_program, compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;

const G4: &str = "conformance/quartzite/_fixtures/g4";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const BLINKY: &str = "examples/blinky/blinky/blinky.qz";

fn repo(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(rel)
}

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(repo(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn facts() -> FactDb {
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(repo(G4))
        .expect("the g4 fixtures")
        .map(|e| {
            let n = e
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned();
            (format!("{G4}/{n}"), read(&format!("{G4}/{n}")))
        })
        .collect();
    files.sort();
    let refs: Vec<File<'_>> = files
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    compile_facts(&refs).expect("the g4 facts compile")
}

fn board(facts: &FactDb) -> Board {
    let text = String::from_utf8(read(CARRY)).expect("ASCII");
    let carry = parse(text.as_bytes(), KindRegistry::builtin(), &[PROFILE_V1]).expect("accepted");
    let carry = common::with_pwm(carry, &text);
    bind_board(&Symbol::new("board"), &carry, facts).expect("bound")
}

fn program(lets: &str) -> Result<Items, FrontFailure> {
    let src = format!(
        "{}\n{lets}",
        String::from_utf8(read(BLINKY)).expect("ASCII")
    );
    let facts = facts();
    let files = [File {
        path: BLINKY,
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board(&facts), &facts).map(|c| c.items)
}

fn refused(lets: &str) -> String {
    match program(lets) {
        Err(FrontFailure::User(ds)) => ds
            .iter()
            .map(|d| format!("{} {:?}", d.code(), d))
            .collect::<Vec<_>>()
            .join("\n"),
        Err(FrontFailure::Defect(d)) => format!("{d:?}"),
        Ok(_) => panic!("accepted"),
    }
}

#[test]
fn an_i2c_take_without_speed_is_q07207() {
    let text = refused("let bus = board.i2c1.take();\n");
    assert!(text.contains("Q07207") && text.contains("i2c1"), "{text}");
}

#[test]
fn an_i2c_take_with_speed_is_refused_naming_the_missing_timing_rule() {
    let text = refused("let bus = board.i2c1.take(speed: 400kHz);\n");
    assert!(
        text.contains("UnsupportedAt") && !text.contains("Q07207"),
        "{text}"
    );
    assert!(
        text.contains("i2c1") && text.contains("speed") && text.contains("timing"),
        "{text}"
    );
    assert!(!text.contains("5.1a"), "{text}");
}

#[test]
fn every_other_i2c_argument_is_refused_by_name() {
    let text = refused("let bus = board.i2c1.take(speed: 400kHz, sda: board.pa9);\n");
    assert!(
        text.contains("UnsupportedAt") && text.contains("sda"),
        "{text}"
    );
}

#[test]
fn a_take_of_an_undeclared_peripheral_is_q07009_naming_it() {
    for name in ["usart2", "i2c2"] {
        let text = refused(&format!(
            "let p = board.{name}.take(baud: 9600, frame: .8n1, tx_queue: 8, speed: 400kHz);\n"
        ));
        assert!(
            text.contains("Q07009") && text.contains(name) && !text.contains("5.1a"),
            "{text}"
        );
    }
}

#[test]
fn a_take_of_a_name_no_peripheral_family_owns_is_still_the_generic_refusal() {
    let text = refused("let p = board.spi9.take(speed: 1MHz);\n");
    assert!(text.contains("5.1a"), "{text}");
}
