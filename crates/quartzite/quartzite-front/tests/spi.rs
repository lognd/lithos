//! The SPI master claim (quartzite 19.1, tickets ~HZSHR1W and ~AQ7RZCQ): `board.spiN.claim()` enables
//! the peripheral clock and yields the `Spi[Clocked]` handle; `claim(sck: .., max: ..)` also gives the
//! bus its divisor. The divisor is the least entry of the block's `divide` table with
//! `kernel / d <= sck` (never nearest, exact arithmetic); `sck:` above the part's `max:` is refused
//! first (`Q03512`), no such divisor is `Q07009`, a missing `sck:` is `Q07208`. Every other argument
//! is refused with its name, a claim of a peripheral the part facet does not declare (or declares
//! without a `gate:`) is `Q07009`, a second claim is `Q43001`. The facts are the g4 fixtures with the
//! spi fixtures laid over them; chip data there is not verified against a datasheet.

mod common;

use quartzite_front::{
    Board, FactDb, File, FrontFailure, Items, LetValue, SpiBus, SpiTake, bind_board, check_program,
    compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;
use regolith_num::Exact;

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

/// The g4 facet with `spi1` (gated) and `spi3` (no `gate:`) rows.
fn facet(gated: bool, kernel: &str) -> String {
    let text = String::from_utf8(read(&format!("{G4}/stm32g474.qzf"))).expect("ASCII");
    let text = text.replace("timer: 170MHz,", &format!("timer: 170MHz, spi: {kernel},"));
    let gate = if gated {
        "gate: rcc.APB2ENR.SPI1EN; kernel: spi; "
    } else {
        ""
    };
    format!(
        "{text}\nperipheral spi1: SPI_V2 @ 0x4001_3000 {{ {gate}}}\nperipheral spi3: SPI_V2 @ 0x4000_3C00 {{ }}\n"
    )
}

fn facts_with(gated: bool, kernel: &str, block: impl Fn(String) -> String) -> FactDb {
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(repo(G4))
        .expect("the g4 fixtures")
        .map(|e| {
            let n = e
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned();
            let bytes = match n.as_str() {
                "stm32g474.qzf" => facet(gated, kernel).into_bytes(),
                "rcc_g4.qzp" => read(&format!("{SPI}/{n}")),
                _ => read(&format!("{G4}/{n}")),
            };
            (format!("{G4}/{n}"), bytes)
        })
        .collect();
    files.push((
        format!("{G4}/spi_v2.qzp"),
        block(String::from_utf8(read(&format!("{SPI}/spi_v2.qzp"))).expect("ASCII")).into_bytes(),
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

fn run(lets: &str, kernel: &str, block: impl Fn(String) -> String) -> Result<Items, FrontFailure> {
    let src = format!(
        "{}\n{lets}",
        String::from_utf8(read(BLINKY)).expect("ASCII")
    );
    let facts = facts_with(true, kernel, block);
    let files = [File {
        path: BLINKY,
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board(&facts), &facts).map(|c| c.items)
}

fn program(lets: &str) -> Result<Items, FrontFailure> {
    run(lets, "170MHz", |t| t)
}

fn refused(lets: &str) -> String {
    text_of(program(lets))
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

#[test]
fn a_spi_take_is_the_clocked_handle_of_the_peripheral() {
    let items = program("let bus = board.spi1.claim();\n").expect("accepted");
    let take = items
        .lets
        .iter()
        .find_map(|l| match &l.value {
            LetValue::Spi(t) => Some(t.clone()),
            _ => None,
        })
        .expect("a spi claim");
    assert_eq!(
        take,
        SpiTake {
            peripheral: Symbol::new("spi1"),
            bus: None,
        }
    );
}

#[test]
fn every_spi_take_argument_is_refused_by_name() {
    for arg in ["speed: 8MHz", "bit_order: .msb_first", "cs: board.pa4"] {
        let name = arg.split(':').next().expect("a name");
        let text = refused(&format!("let bus = board.spi1.claim({arg});\n"));
        assert!(
            text.contains("UnsupportedAt") && text.contains(name) && text.contains("spi1"),
            "{arg}: {text}"
        );
    }
}

#[test]
fn a_take_of_an_undeclared_spi_is_q07009_naming_it() {
    let text = refused("let bus = board.spi2.claim();\n");
    assert!(
        text.contains("Q07009") && text.contains("spi2") && !text.contains("5.1a"),
        "{text}"
    );
}

#[test]
fn a_spi_without_a_gate_in_the_facts_is_q07009_naming_the_gate() {
    let text = refused("let bus = board.spi3.claim();\n");
    assert!(
        text.contains("Q07009") && text.contains("spi3") && text.contains("gate"),
        "{text}"
    );
}

#[test]
fn a_second_take_of_a_spi_is_q43001() {
    let text = refused("let a = board.spi1.claim();\nlet b = board.spi1.claim();\n");
    assert!(text.contains("Q43001") && text.contains("spi1"), "{text}");
}

#[test]
fn a_spi_handed_to_a_task_is_refused_naming_the_type() {
    // Every use of the handle (`.part(..)`, transfers) is not built: a task that takes it is refused.
    let text = refused(
        "let bus = board.spi1.claim();\ntask talk(b: Spi[Clocked]) { }\nrun talk(bus) every 1s budget 20us;\n",
    );
    assert!(
        text.contains("UnsupportedAt") && text.contains("Spi"),
        "{text}"
    );
}

// ---- the bus claim: sck, max, the divisor (ticket ~AQ7RZCQ) -------------------------------------

fn bus_of(items: &Items) -> SpiBus {
    match items.lets.iter().map(|l| &l.value).find_map(|v| match v {
        LetValue::Spi(t) => Some(t),
        _ => None,
    }) {
        Some(SpiTake { bus: Some(b), .. }) => b.clone(),
        v => panic!("{v:?}"),
    }
}

fn hz(n: i64) -> Exact {
    Exact::from_int(n)
}

#[test]
fn a_bus_take_rounds_the_divisor_up_and_states_requested_and_achieved() {
    let items = program("let bus = board.spi1.claim(sck: 8MHz, max: 10MHz);\n")
        .unwrap_or_else(|e| panic!("{e:?}"));
    let b = bus_of(&items);
    // 170 MHz / 16 = 10.625 MHz is above 8 MHz; / 32 = 5.3125 MHz is the least divider that fits.
    assert_eq!((b.div, b.field), (32, 4));
    assert_eq!(b.requested, hz(8_000_000));
    assert_eq!(b.achieved_hi, Exact::ratio(5_312_500, 1).expect("ratio"));
    assert_eq!(b.achieved_lo, b.achieved_hi);
    assert_eq!(b.max, hz(10_000_000));
    // the reconfigure cost is the number of steps of `spi_cfg` in the block
    assert_eq!(b.cfg_steps, 3);
}

#[test]
fn a_clock_exactly_on_a_divider_is_kept() {
    // 170 MHz / 8 = 21.25 MHz exactly.
    let on = bus_of(
        &run(
            "let bus = board.spi1.claim(sck: 21.25MHz, max: 25MHz);\n",
            "170MHz",
            |t| t,
        )
        .unwrap_or_else(|e| panic!("{e:?}")),
    );
    assert_eq!(on.div, 8);
}

#[test]
fn one_hertz_under_a_divider_takes_the_next() {
    let under = bus_of(
        &run(
            "let bus = board.spi1.claim(sck: 21249999Hz, max: 25MHz);\n",
            "170MHz",
            |t| t,
        )
        .unwrap_or_else(|e| panic!("{e:?}")),
    );
    assert_eq!(under.div, 16);
}

#[test]
fn the_divisor_is_the_least_that_fits_over_every_kernel_and_request() {
    // An independent brute force in integers: the least listed divider d with kernel <= sck * d.
    let by = [2_i64, 4, 8, 16, 32, 64, 128, 256];
    for kernel in [170_000_000_i64, 85_000_000, 48_000_000, 1_000_000] {
        for sck in [
            1_i64,
            1_000,
            664_062,
            664_063,
            664_064,
            1_000_000,
            3_000_000,
            8_000_000,
            10_000_000,
            21_250_000,
            21_250_001,
            42_499_999,
            42_500_000,
            85_000_000,
            170_000_000,
        ] {
            let expect = by.iter().position(|d| kernel <= sck * d);
            let r = run(
                &format!("let bus = board.spi1.claim(sck: {sck}Hz, max: 200MHz);\n"),
                &format!("{kernel}Hz"),
                |t| t,
            );
            match (expect, r) {
                (Some(i), Ok(items)) => {
                    let b = bus_of(&items);
                    assert_eq!(
                        (b.field, b.div),
                        (i as u64, by[i].cast_unsigned()),
                        "{kernel} {sck}"
                    );
                    // never faster than asked, and the next smaller divider would be
                    assert!(b.achieved_hi <= b.requested, "{kernel} {sck}");
                    if i > 0 {
                        assert!(kernel > sck * by[i - 1], "{kernel} {sck}");
                    }
                }
                (None, Err(_)) => {}
                (e, r) => panic!("{kernel} {sck}: expected {e:?}, got {:?}", r.map(|_| ())),
            }
        }
    }
}

#[test]
fn a_kernel_band_is_judged_at_its_fast_end() {
    // 150 to 170 MHz: / 32 gives 4.6875 to 5.3125 MHz; 5 MHz would pass the slow end and not the fast.
    let b = bus_of(
        &run(
            "let bus = board.spi1.claim(sck: 5MHz, max: 10MHz);\n",
            "150MHz..=170MHz",
            |t| t,
        )
        .unwrap_or_else(|e| panic!("{e:?}")),
    );
    assert_eq!(b.div, 64);
    assert_eq!(b.achieved_hi, Exact::ratio(2_656_250, 1).expect("ratio"));
    assert_eq!(b.achieved_lo, Exact::ratio(2_343_750, 1).expect("ratio"));
}

#[test]
fn sck_above_the_part_max_is_refused_before_rounding_q03512() {
    let text = refused("let bus = board.spi1.claim(sck: 12MHz, max: 10MHz);\n");
    assert!(
        text.contains("Q03512") && text.contains("spi1") && text.contains("max"),
        "{text}"
    );
    // equal is the limit and is accepted
    assert!(program("let bus = board.spi1.claim(sck: 10MHz, max: 10MHz);\n").is_ok());
}

#[test]
fn no_divider_at_or_below_the_request_is_q07009_naming_the_slowest() {
    // 170 MHz / 256 = 664.0625 kHz is the slowest clock this block gives.
    let text = refused("let bus = board.spi1.claim(sck: 600kHz, max: 10MHz);\n");
    assert!(
        text.contains("Q07009") && text.contains("664062.5") && text.contains("spi1"),
        "{text}"
    );
}

#[test]
fn a_take_without_sck_is_q07208_and_without_max_is_q07009() {
    let text = refused("let bus = board.spi1.claim(max: 10MHz);\n");
    assert!(text.contains("Q07208") && text.contains("sck"), "{text}");
    let text = refused("let bus = board.spi1.claim(sck: 8MHz);\n");
    assert!(text.contains("Q07009") && text.contains("max"), "{text}");
}

#[test]
fn a_bus_argument_written_twice_or_not_a_frequency_is_refused() {
    for lets in [
        "let bus = board.spi1.claim(sck: 8MHz, sck: 4MHz, max: 10MHz);\n",
        "let bus = board.spi1.claim(sck: 8MHz, max: 10MHz, max: 12MHz);\n",
        "let bus = board.spi1.claim(sck: 8ms, max: 10MHz);\n",
        "let bus = board.spi1.claim(sck: 8.5Hz, max: 10MHz);\n",
        "let bus = board.spi1.claim(sck: 8MHz, max: 10MHz, bit_order: .msb_first);\n",
    ] {
        let text = refused(lets);
        assert!(
            !text.is_empty() && !text.contains("accepted"),
            "{lets}: {text}"
        );
    }
}

#[test]
fn a_block_without_the_sequences_or_the_divide_table_is_q07009() {
    type Edit = fn(String) -> String;
    let cases: [(&str, Edit); 3] = [
        ("start_spi", |t| {
            t.lines()
                .filter(|l| !l.starts_with("sequence start_spi"))
                .collect::<Vec<_>>()
                .join("\n")
        }),
        ("spi_cfg", |t| {
            t.lines()
                .filter(|l| !l.starts_with("sequence spi_cfg"))
                .collect::<Vec<_>>()
                .join("\n")
        }),
        ("divide", |t| {
            t.lines()
                .filter(|l| !l.starts_with("divide"))
                .collect::<Vec<_>>()
                .join("\n")
        }),
    ];
    for (what, cut) in cases {
        let text = text_of(run(
            "let bus = board.spi1.claim(sck: 8MHz, max: 10MHz);\n",
            "170MHz",
            cut,
        ));
        assert!(
            text.contains("Q07009") && text.contains(what),
            "{what}: {text}"
        );
    }
}
