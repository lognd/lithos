//! A serial port claim (quartzite 19.1, ticket ~WFBPH7Q) built from source and run on the emulator:
//! startup enables the port's clock, writes the divisor and the frame, enables the port, then moves
//! the pins to their alternate function. The facts are the g4 fixtures with the serial fixtures of
//! `conformance/quartzite/_fixtures/serial/` laid over them. Chip data there is not verified
//! against a datasheet.

use quartzite_emu::Emu;
use quartzite_front::File;
use quartzite_lir::{AccessClass, LirTrace, ScriptWorld, Symbol, TraceEnd, TraceEvent};
use quartzite_mc::thumb;
use quartzite_native::native_thumb;
use qz::{Built, ProgramFailure, ProgramInput, build_program};

const G4: &str = "conformance/quartzite/_fixtures/g4";
const SERIAL: &str = "conformance/quartzite/_fixtures/serial";
const BASELINE: &str = "conformance/quartzite/_toolchain/src/baseline/baseline.qz";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const USART1: u64 = 0x4001_3800;

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn read(rel: &str) -> String {
    let p = repo_root().join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The g4 facet with the USART rows, the pin alternate functions and the `uart` kernel clock.
fn facet() -> String {
    read(&format!("{G4}/stm32g474.qzf"))
        .replace(
            "pa9: { port: gpioa, bit: 9, af: { tim1.ch2: 6 } }",
            "pa9: { port: gpioa, bit: 9, af: { tim1.ch2: 6, usart1.tx: 7 } }",
        )
        .replace(
            "pa10: { port: gpioa, bit: 10, af: { tim1.ch3: 6 } }",
            "pa10: { port: gpioa, bit: 10, af: { tim1.ch3: 6, usart1.rx: 7 } }",
        )
        .replace("timer: 170MHz,", "timer: 170MHz, uart: 170MHz,")
        .lines()
        .map(|l| {
            if l.starts_with("peripheral usart1:") {
                "peripheral usart1: USART_V2 @ 0x4001_3800 { gate: rcc.APB2ENR.USART1EN; kernel: uart; }"
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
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
            "usart_v2.qzp" | "rcc_g4.qzp" => read(&format!("{SERIAL}/{n}")),
            _ => read(&format!("{G4}/{n}")),
        };
        out.push((format!("{G4}/{n}"), text.into_bytes()));
    }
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

/// The stores of the reset run on the emulator, as `(addr, value)`, and every access address.
fn reset_run(b: &Built) -> (Vec<(u64, u64)>, Vec<u64>) {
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
    let stores = t
        .events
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
        .collect();
    let all = t
        .events
        .iter()
        .filter_map(|e| match e {
            TraceEvent::Access { addr, .. } => Some(*addr),
            _ => None,
        })
        .collect();
    (stores, all)
}

const TAKE: &str = "let console = board.usart1.claim(baud: 115_200, frame: .8n1, tx_queue: 64, tx: board.pa9, rx: board.pa10);";

#[test]
fn a_serial_port_is_enabled_framed_and_given_its_pins_by_startup() {
    let b = build(TAKE).unwrap_or_else(|f| panic!("{f:?}"));
    assert!(
        b.ledger_line.contains("usart1") || b.taken.iter().any(|(r, ..)| r.as_str() == "usart1"),
        "the port is on the ledger: {:?}",
        b.taken
    );
    let (stores, accesses) = reset_run(&b);
    // The divisor: 170 MHz / 115_200 rounds to 1476 (-0.02%), held on 16 bits.
    let brr = stores
        .iter()
        .position(|s| *s == (USART1 + 0x0C, 1476))
        .unwrap_or_else(|| panic!("no BRR store in {stores:x?}"));
    // The gate (RCC APB2ENR is at 0x4002_1060) is set before the port is written.
    let gate = stores
        .iter()
        .position(|s| s.0 == 0x4002_1060)
        .unwrap_or_else(|| panic!("no APB2ENR store in {stores:x?}"));
    assert!(gate < brr, "{stores:x?}");
    // 8n1: CR2.STOP is written as 00 (all other bits read as ones in the scripted world).
    assert!(
        stores.contains(&(USART1 + 0x04, 0xffff_cfff)),
        "{stores:x?}"
    );
    // The port is enabled after its divisor, and the pins move to AF7 after that: GPIOA AFRH
    // (offset 0x24), the two pin writes of the sequence.
    let enable = stores
        .iter()
        .rposition(|s| s.0 == USART1)
        .expect("a CR1 store");
    let pins: Vec<usize> = (0..stores.len())
        .filter(|&i| stores[i].0 == 0x4800_0024)
        .collect();
    assert!(
        pins.len() >= 2 && brr < enable && enable < pins[0],
        "{stores:x?}"
    );
    assert!(
        accesses
            .iter()
            .any(|a| (USART1..USART1 + 0x400).contains(a))
    );
}

#[test]
fn a_serial_take_the_chip_data_cannot_satisfy_is_refused_before_any_image() {
    // 20 MHz at a 170 MHz kernel clock: no divisor reaches it within the 2% profile limit.
    let f = build(
        "let console = board.usart1.claim(baud: 20_000_000, frame: .8n1, tx_queue: 8, tx: board.pa9);",
    )
    .expect_err("an unreachable baud is refused");
    let ProgramFailure::User(ds) = f else {
        panic!("{f:?}")
    };
    assert_eq!(ds[0].code().to_string(), "Q06101", "{ds:?}");
}
