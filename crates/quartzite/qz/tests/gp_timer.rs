//! A PWM claim on a general-purpose timer (quartzite 5.1a, 16.1; ticket ~AHRM83T) built from source and
//! run on the emulator. The facts are the g4 fixtures with the timer blocks and the clock gates of
//! `conformance/quartzite/_fixtures/gp_timer/` laid over them. Chip data there is not verified
//! against a datasheet.

use quartzite_emu::Emu;
use quartzite_front::File;
use quartzite_lir::{AccessClass, LirTrace, ScriptWorld, Symbol, TraceEnd, TraceEvent};
use quartzite_mc::thumb;
use quartzite_native::native_thumb;
use qz::{Built, ProgramFailure, ProgramInput, build_program};

const G4: &str = "conformance/quartzite/_fixtures/g4";
const GP: &str = "conformance/quartzite/_fixtures/gp_timer";
const BASELINE: &str = "conformance/quartzite/_toolchain/src/baseline/baseline.qz";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const TIM2: u64 = 0x4000_0000;
const TIM3: u64 = 0x4000_0400;
const APB1ENR1: u64 = 0x4002_1058;

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn read(rel: &str) -> String {
    let p = repo_root().join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The g4 facet with a PWM list and a gate on `tim2` (32-bit, edge only) and `tim3` (16-bit, center).
fn facet() -> String {
    read(&format!("{G4}/stm32g474.qzf"))
        .lines()
        .map(|l| {
            if l.starts_with("peripheral tim2:") {
                "peripheral tim2: TIM_GP32 @ 0x4000_0000 { time_source: [counter(width: 32), period_irq, compare(4)]; pwm: [channels(4)]; gate: rcc.APB1ENR1.TIM2EN; kernel: timer; }".to_owned()
            } else if l.starts_with("peripheral tim3:") {
                "peripheral tim3: TIM_GP16 @ 0x4000_0400 { time_source: [counter(width: 16), period_irq]; pwm: [channels(4), center]; gate: rcc.APB1ENR1.TIM3EN; kernel: timer; }".to_owned()
            } else {
                l.to_owned()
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
            "rcc_g4.qzp" | "tim_gp16.qzp" | "tim_gp32.qzp" => read(&format!("{GP}/{n}")),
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

/// The first value stored to `addr` in the reset run.
fn stored(s: &[(u64, u64)], addr: u64) -> Option<u64> {
    s.iter().find(|x| x.0 == addr).map(|x| x.1)
}

#[test]
fn a_gp16_edge_take_writes_the_gate_the_rate_and_the_start() {
    let plain = build("").unwrap_or_else(|f| panic!("{f:?}"));
    let b = build("let t = board.tim3.claim(at: 20kHz +/- 1%, count: .edge);")
        .unwrap_or_else(|f| panic!("{f:?}"));
    assert!(
        b.taken.iter().any(|(r, ..)| r.as_str() == "tim3"),
        "{:?}",
        b.taken
    );
    let (before, after) = (stores(&plain), stores(&b));
    let gates = |s: &[(u64, u64)]| s.iter().filter(|x| x.0 == APB1ENR1).count();
    assert_eq!(gates(&after), gates(&before) + 1, "{after:x?}");
    let arr = stored(&after, TIM3 + 0x2C).expect("ARR is written");
    assert!(arr > 0 && arr < 0x1_0000, "{arr:x}");
    assert!(
        stored(&after, TIM3 + 0x28).is_some(),
        "PSC is written: {after:x?}"
    );
    assert!(
        after.iter().any(|x| x.0 == TIM3 && x.1 & 1 == 1),
        "CEN: {after:x?}"
    );
}

#[test]
fn a_gp32_take_reaches_a_rate_with_a_reload_a_16_bit_counter_cannot_hold() {
    let b = build("let t = board.tim2.claim(at: 100Hz +/- 1%, count: .edge);")
        .unwrap_or_else(|f| panic!("{f:?}"));
    let after = stores(&b);
    assert_eq!(
        stored(&after, TIM2 + 0x28),
        Some(0),
        "no prescaler: {after:x?}"
    );
    let arr = stored(&after, TIM2 + 0x2C).expect("ARR is written");
    assert!(arr > 0xffff, "a 32-bit reload: {arr:x}");
}

#[test]
fn a_gp_take_states_what_the_timer_does_not_have() {
    for (take, what) in [
        (
            "board.tim3.claim(at: 20kHz +/- 1%, count: .edge, break: .outputs_disabled)",
            "break input",
        ),
        (
            "board.tim3.claim(at: 20kHz +/- 1%, count: .edge, repeat: 2)",
            "repetition counter",
        ),
        (
            "board.tim2.claim(at: 20kHz +/- 1%, count: .center)",
            "center-aligned count",
        ),
        // One update per period needs a repetition counter holding 1; the block has none.
        (
            "board.tim3.claim(at: 20kHz +/- 1%, count: .center)",
            "repetition counter holding 1",
        ),
    ] {
        let f = build(&format!("let t = {take};")).expect_err("refused");
        let text = format!("{f:?}");
        assert!(
            text.contains("family: 70, seq: 9") && text.contains(what),
            "{take}: {text}"
        );
    }
}
