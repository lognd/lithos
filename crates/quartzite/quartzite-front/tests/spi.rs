//! The SPI master take (quartzite 19.1, ticket ~HZSHR1W): `board.spiN.take()` enables the
//! peripheral clock and yields the `Spi<Clocked>` handle. What is built is that and nothing else:
//! every argument is refused with the argument named, a take of a peripheral the part facet does
//! not declare (or declares without a `gate:`) is `Q07009`, a second take is `Q43001`. The bus
//! parameters are written on `.part(..)` (19.1, `Q07208`) and are not built. The facts are the g4
//! fixtures with the spi fixtures laid over them; chip data there is not verified against a datasheet.

mod common;

use std::fmt::Write as _;

use quartzite_front::{
    Board, FactDb, File, FrontFailure, Items, LetValue, SpiTake, bind_board, check_program,
    compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;

const G4: &str = "conformance/quartzite/_fixtures/g4";
const SPI: &str = "conformance/quartzite/_fixtures/spi";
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

/// The g4 facet with `spi1` (gated) and `spi2` (no `gate:`) rows.
fn facet(gated: bool) -> String {
    let mut text = String::from_utf8(read(&format!("{G4}/stm32g474.qzf"))).expect("ASCII");
    let gate = if gated {
        "gate: rcc.APB2ENR.SPI1EN; "
    } else {
        ""
    };
    let _ = write!(
        text,
        "\nperipheral spi1: SPI_V2 @ 0x4001_3000 {{ {gate}}}\nperipheral spi3: SPI_V2 @ 0x4000_3C00 {{ }}\n"
    );
    text
}

fn facts_with(gated: bool) -> FactDb {
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(repo(G4))
        .expect("the g4 fixtures")
        .map(|e| {
            let n = e
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned();
            let bytes = match n.as_str() {
                "stm32g474.qzf" => facet(gated).into_bytes(),
                "rcc_g4.qzp" => read(&format!("{SPI}/{n}")),
                _ => read(&format!("{G4}/{n}")),
            };
            (format!("{G4}/{n}"), bytes)
        })
        .collect();
    files.push((
        format!("{G4}/spi_v2.qzp"),
        read(&format!("{SPI}/spi_v2.qzp")),
    ));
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
    let facts = facts_with(true);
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
fn a_spi_take_is_the_clocked_handle_of_the_peripheral() {
    let items = program("let bus = board.spi1.take();\n").expect("accepted");
    let take = items
        .lets
        .iter()
        .find_map(|l| match &l.value {
            LetValue::Spi(t) => Some(t.clone()),
            _ => None,
        })
        .expect("a spi take");
    assert_eq!(
        take,
        SpiTake {
            peripheral: Symbol::new("spi1")
        }
    );
}

#[test]
fn every_spi_take_argument_is_refused_by_name() {
    for arg in [
        "speed: 8MHz",
        "sck: 8MHz",
        "bit_order: .msb_first",
        "cs: board.pa4",
    ] {
        let name = arg.split(':').next().expect("a name");
        let text = refused(&format!("let bus = board.spi1.take({arg});\n"));
        assert!(
            text.contains("UnsupportedAt") && text.contains(name) && text.contains("spi1"),
            "{arg}: {text}"
        );
    }
}

#[test]
fn a_take_of_an_undeclared_spi_is_q07009_naming_it() {
    let text = refused("let bus = board.spi2.take();\n");
    assert!(
        text.contains("Q07009") && text.contains("spi2") && !text.contains("5.1a"),
        "{text}"
    );
}

#[test]
fn a_spi_without_a_gate_in_the_facts_is_q07009_naming_the_gate() {
    let text = refused("let bus = board.spi3.take();\n");
    assert!(
        text.contains("Q07009") && text.contains("spi3") && text.contains("gate"),
        "{text}"
    );
}

#[test]
fn a_second_take_of_a_spi_is_q43001() {
    let text = refused("let a = board.spi1.take();\nlet b = board.spi1.take();\n");
    assert!(text.contains("Q43001") && text.contains("spi1"), "{text}");
}

#[test]
fn a_spi_handed_to_a_task_is_refused_naming_the_type() {
    // Every use of the handle (`.part(..)`, transfers) is not built: a task that takes it is refused.
    let text = refused(
        "let bus = board.spi1.take();\ntask talk(b: Spi<Clocked>) { }\nrun talk(bus) every 1s budget 20us;\n",
    );
    assert!(
        text.contains("UnsupportedAt") && text.contains("Spi"),
        "{text}"
    );
}
