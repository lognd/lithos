//! A spi master claim (quartzite 19.1, tickets ~HZSHR1W and ~AQ7RZCQ) built from source and run on the
//! emulator: a claim with no argument enables the peripheral clock and writes nothing else of the
//! peripheral; `claim(sck: .., max: ..)` also runs `start_spi` and `spi_cfg` with the divisor. The facts are the
//! g4 fixtures with the spi fixtures of `conformance/quartzite/_fixtures/spi/` laid over them. Chip
//! data there is not verified against a datasheet.

use quartzite_emu::Emu;
use quartzite_front::File;
use quartzite_lir::{AccessClass, LirTrace, ScriptWorld, Symbol, TraceEnd, TraceEvent};
use quartzite_mc::thumb;
use quartzite_native::native_thumb;
use qz::{Built, ProgramFailure, ProgramInput, build_program};

const G4: &str = "conformance/quartzite/_fixtures/g4";
const SPI: &str = "conformance/quartzite/_fixtures/spi";
const BASELINE: &str = "conformance/quartzite/_toolchain/src/baseline/baseline.qz";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const SPI1: u64 = 0x4001_3000;
const APB2ENR: u64 = 0x4002_1060;

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn read(rel: &str) -> String {
    let p = repo_root().join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The g4 facet with a gated `spi1` row.
fn facet() -> String {
    format!(
        "{}\nperipheral spi1: SPI_V2 @ 0x4001_3000 {{ gate: rcc.APB2ENR.SPI1EN; kernel: spi; }}\n",
        read(&format!("{G4}/stm32g474.qzf"))
            .replace("timer: 170MHz,", "timer: 170MHz, spi: 170MHz,")
    )
}

fn facts() -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for n in std::fs::read_dir(repo_root().join(G4))
        .expect("g4")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
    {
        let text = match n.as_str() {
            "stm32g474.qzf" => facet(),
            "rcc_g4.qzp" => read(&format!("{SPI}/{n}")),
            _ => read(&format!("{G4}/{n}")),
        };
        out.push((format!("{G4}/{n}"), text.into_bytes()));
    }
    out.push((
        format!("{G4}/spi_v2.qzp"),
        read(&format!("{SPI}/spi_v2.qzp")).into_bytes(),
    ));
    out.sort();
    out
}

fn build(take: &str) -> Result<Built, ProgramFailure> {
    let src = format!("{}\n{take}\n", read(BASELINE)).into_bytes();
    let carry = read(CARRY).into_bytes();
    let facts = facts();
    let s = [File {
        path: BASELINE,
        bytes: &src,
    }];
    let k = [File {
        path: CARRY,
        bytes: &carry,
    }];
    let f: Vec<File<'_>> = facts
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    build_program(
        &ProgramInput {
            program: &Symbol::new("baseline"),
            sources: &s,
            carries: &k,
            facts: &f,
        },
        &native_thumb(),
        thumb(),
    )
}

/// The stores of the reset run on the emulator, as `(addr, value)`.
fn stores(b: &Built) -> Vec<(u64, u64)> {
    let space = b
        .regions
        .regions
        .iter()
        .find(|r| r.name == b.regions.stack_region)
        .map(|r| r.space.clone())
        .expect("the stack region");
    let mut emu = Emu::new(&b.linked.image.elf, &b.linked.map)
        .expect("the image loads")
        .with_space(space);
    let script = [0xffff_ffff_u64, 0xffff_fff4].repeat(32);
    let mut world = ScriptWorld::new(script, Vec::new()).with_waits(1);
    let t: LirTrace = emu.run_reset(&mut world, thumb()).expect("the reset run");
    assert_eq!(t.end, TraceEnd::Idle);
    t.events
        .iter()
        .filter_map(|e| match e {
            TraceEvent::Access {
                class: AccessClass::Mmio1,
                store: true,
                addr,
                value,
                ..
            } => Some((*addr, *value)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_spi_take_sets_its_clock_gate_in_startup_and_writes_nothing_else() {
    let plain = build("").unwrap_or_else(|f| panic!("{f:?}"));
    let b = build("let bus = board.spi1.claim();").unwrap_or_else(|f| panic!("{f:?}"));
    assert!(
        b.taken.iter().any(|(r, ..)| r.as_str() == "spi1"),
        "the peripheral is on the ledger: {:?}",
        b.taken
    );
    assert!(
        b.ledger_line.contains("spi spi1: clock gate only"),
        "{}",
        b.ledger_line
    );
    let (before, after) = (stores(&plain), stores(&b));
    // The gate (RCC APB2ENR) is written once more than without the claim, and no store reaches the
    // peripheral itself.
    let gates = |s: &[(u64, u64)]| s.iter().filter(|x| x.0 == APB2ENR).count();
    assert_eq!(gates(&after), gates(&before) + 1, "{after:x?}");
    assert!(
        !after.iter().any(|x| (SPI1..SPI1 + 0x400).contains(&x.0)),
        "{after:x?}"
    );
}

#[test]
fn a_spi_take_with_a_bus_parameter_is_refused_before_any_image() {
    let f = build("let bus = board.spi1.claim(bit_order: .msb_first);").expect_err("refused");
    let text = format!("{f:?}");
    assert!(
        text.contains("UnsupportedAt") && text.contains("bit_order"),
        "{text}"
    );
}

/// The stores of the reset run that reach `SPI1`, as `(offset, value)`, in order.
fn spi_stores(b: &Built) -> Vec<(u64, u64)> {
    stores(b)
        .into_iter()
        .filter(|x| (SPI1..SPI1 + 0x400).contains(&x.0))
        .map(|(a, v)| (a - SPI1, v))
        .collect()
}

#[test]
fn a_bus_take_runs_start_spi_then_spi_cfg_with_the_rounded_up_divisor() {
    let b = build("let bus = board.spi1.claim(sck: 8MHz, max: 10MHz);")
        .unwrap_or_else(|f| panic!("{f:?}"));
    // 170 MHz / 32 = 5.3125 MHz is the least divider at or below 8 MHz: BR = 4. Five stores to CR1:
    // `start_spi` (SPE low, MSTR high), then `spi_cfg` (SPE low, BR, SPE high). The emulated reads
    // are scripted, so a store is checked by the field it writes, not by the whole word.
    let s = spi_stores(&b);
    assert!(s.iter().all(|x| x.0 == 0) && s.len() == 5, "{s:x?}");
    assert_eq!(s[0].1 & 0x40, 0, "start_spi clears SPE first: {s:x?}");
    assert_eq!(s[1].1 & 0x04, 0x04, "MSTR: {s:x?}");
    assert_eq!(s[2].1 & 0x40, 0, "spi_cfg clears SPE: {s:x?}");
    assert_eq!((s[3].1 >> 3) & 7, 4, "BR is the divider 32: {s:x?}");
    assert_eq!(s[4].1 & 0x40, 0x40, "SPE is set last: {s:x?}");
    assert!(
        b.ledger_line.contains("sck requested 8000000 Hz")
            && b.ledger_line.contains("divider 32")
            && b.ledger_line.contains("achieved 5312500 Hz")
            && b.ledger_line.contains("reconfigure cost"),
        "{}",
        b.ledger_line
    );
}

#[test]
fn each_refusal_of_the_bus_take_stops_the_build() {
    for (lets, code) in [
        (
            "let bus = board.spi1.claim(sck: 12MHz, max: 10MHz);",
            "Q03512",
        ),
        (
            "let bus = board.spi1.claim(sck: 600kHz, max: 10MHz);",
            "Q07009",
        ),
        ("let bus = board.spi1.claim(max: 10MHz);", "Q07208"),
        ("let bus = board.spi1.claim(sck: 8MHz);", "Q07009"),
    ] {
        let f = build(lets).expect_err("refused");
        let text = match &f {
            ProgramFailure::User(ds) => ds
                .iter()
                .map(|d| d.code().to_string())
                .collect::<Vec<_>>()
                .join(" "),
            other => format!("{other:?}"),
        };
        assert!(text.contains(code), "{lets}: {text}");
    }
}
