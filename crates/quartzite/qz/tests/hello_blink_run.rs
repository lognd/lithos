//! The `hello_blink` template run on the quartzite emulator: reset, then the tick and dispatch entries
//! the firmware's `runtime` block names. The only thing asserted is a trace of register stores.
//!
//! What this is: the image built from `examples/hello_blink`, executed by `Emu` (Thumb) over a
//! `ScriptWorld` (loads return scripted words), against the fixture part of the example's own
//! `pkgs/`. The emulator models no peripheral: a store changes nothing and a load reads the script.
//! So this is a scripted-world store trace, an estimate, not a board and not a timing result. The
//! netlist is formed here from the example's board and facet packages, as `examples.rs::netlist_of`
//! does; no netlist is committed. Modelled on `source.rs`
//! `blinky_drives_the_led_once_per_500_ticks_and_touches_nothing_outside_its_ledger`.

#![allow(clippy::doc_markdown)] // `LIR@1` and register names in prose

use std::path::{Path, PathBuf};

use cuprite_board::compile_board;
use cuprite_front::Source;
use quartzite_corpus as corpus;
use quartzite_emu::Emu;
use quartzite_front::{File, bind_board, compile_facts};
use quartzite_lir::{AccessClass, LirTrace, ScriptWorld, Symbol, TraceEvent};
use quartzite_mc::thumb;
use quartzite_native::native_thumb;
use qz::{ProgramInput, build_program};
use regolith_carry::{KindRegistry, PROFILE_V1};

fn example() -> PathBuf {
    corpus::repo_root().join("examples/hello_blink")
}

fn read(p: &Path) -> Vec<u8> {
    std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

// frob:accept SYS013 because="the test forms the netlist with cuprite-board as the board compiler does and hands it to qz as bytes; qz carries no library edge to cuprite outside tests; drop when the carry flow is declared"
/// The `BoardNetlist@1` text the cuprite compiler forms from the example's board over its packages.
fn netlist() -> Vec<u8> {
    let ws = example();
    let mut texts: Vec<(String, String)> = Vec::new();
    for e in std::fs::read_dir(ws.join("pkgs")).expect("pkgs") {
        let p = e.expect("an entry").path();
        let facets = p.join("facets.cupp");
        if facets.is_file() {
            let name = p
                .file_name()
                .expect("a name")
                .to_string_lossy()
                .into_owned();
            texts.push((name, String::from_utf8(read(&facets)).expect("UTF-8")));
        }
    }
    texts.sort();
    let packages: Vec<(&str, Source<'_>)> = texts
        .iter()
        .map(|(n, text)| (n.as_str(), Source { path: n, text }))
        .collect();
    let board = String::from_utf8(read(&ws.join("board/blink_board.cup"))).expect("UTF-8");
    let source = Source {
        path: "board/blink_board.cup",
        text: &board,
    };
    let c = compile_board(source, &packages).expect("the board compiles");
    regolith_carry::print(&c.carry)
}

/// The example's fact files: architecture, part, then one block file per peripheral row of the part
/// file in row order (the order `qz` hands them over, N14-Q263), those the example vendors.
fn fact_paths() -> Vec<PathBuf> {
    let pkgs = example().join("pkgs");
    let arm = |f: &str| pkgs.join("lib.arm").join(f);
    let st = |f: &str| pkgs.join("lib.st").join(f);
    let mut v = vec![
        arm("cortex_m4.qzp"),
        arm("scb.qzp"),
        arm("nvic.qzp"),
        st("stm32g474.qzf"),
    ];
    for b in [
        "tim_adv",
        "tim_gp32",
        "tim_gp16",
        "tim_basic",
        "iwdg_v1",
        "i2c_v2",
        "pwr_g4",
        "usart_v2",
        "rcc_g4",
        "flash_g4",
        "gpio_v2",
        "dbgmcu_g4",
        "adc_v2",
    ] {
        v.push(st(&format!("{b}.qzp")));
    }
    v
}

fn mmio_stores(t: &LirTrace) -> Vec<(u64, u64)> {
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

fn files(v: &[(String, Vec<u8>)]) -> Vec<File<'_>> {
    v.iter().map(|(p, b)| File { path: p, bytes: b }).collect()
}

fn world(script: &[u64], waits: u64) -> ScriptWorld {
    ScriptWorld::new(script.to_vec(), Vec::new()).with_waits(waits)
}

/// Reset, then twice 500 entries of the tick vector (tim6, word 70) and one entry of the dispatch
/// level (pendsv, word 14): the LED pin's `BSRR` store is the set (bit 5) at the first dispatch entry
/// and the clear (bit 21) at the second, and no other run stores into the LED's port; every access
/// lies in a taken extent.
#[test]
fn hello_blink_sets_then_clears_its_led_pin_on_alternate_dispatch_entries() {
    let sources = vec![(
        "blink/blink.qz".to_owned(),
        read(&example().join("blink/blink.qz")),
    )];
    let carries = vec![("board_netlist.lart".to_owned(), netlist())];
    let facts: Vec<(String, Vec<u8>)> = fact_paths()
        .iter()
        .map(|p| (p.display().to_string(), read(p)))
        .collect();
    let (sf, kf, ff) = (files(&sources), files(&carries), files(&facts));
    let program = Symbol::new("blink");
    let b = build_program(
        &ProgramInput {
            program: &program,
            sources: &sf,
            carries: &kf,
            facts: &ff,
        },
        &native_thumb(),
        thumb(),
    )
    .unwrap_or_else(|e| panic!("build_program failed: {e:?}"));

    // The LED pin and its port, from the facts and the netlist (not typed in).
    let facts_db = compile_facts(&ff).expect("the facts compile");
    let carry = regolith_carry::parse(&kf[0].bytes, KindRegistry::builtin(), &[PROFILE_V1])
        .expect("the carry is accepted");
    let board = bind_board(&Symbol::new("board"), &carry, &facts_db).expect("the board binds");
    let pin = board.pin(&Symbol::new("led")).expect("led").clone();
    let port = facts_db.peripheral(&pin.port).expect("the port row");
    let bsrr = port.base
        + facts_db
            .register(&port.block, &Symbol::new("BSRR"))
            .expect("BSRR")
            .offset;
    let bit = u32::from(pin.bit);

    let space = b
        .regions
        .regions
        .iter()
        .find(|r| r.name == b.regions.stack_region)
        .map(|r| r.space.clone())
        .expect("the stack region");
    let mut emu = Emu::new(&b.linked.image.elf, &b.linked.map)
        .expect("emu")
        .with_space(space);
    let alternate: Vec<u64> = (0..32).flat_map(|_| [0xffff_ffff, 0xffff_fff4]).collect();
    let mut runs: Vec<(Option<&str>, LirTrace)> = Vec::new();
    runs.push((
        None,
        emu.run_reset(&mut world(&alternate, 1), thumb())
            .expect("reset run"),
    ));
    for _ in 0..2 {
        for (vector, times, label) in [(70, 500, "tick"), (14, 1, "dispatch")] {
            let at = u64::from(emu.vector(vector));
            for _ in 0..times {
                let script = vec![0_u64; 16];
                let t = emu
                    .run_entry(at, &mut world(&script, 1), thumb())
                    .unwrap_or_else(|e| panic!("{label} entry: {e:?}"));
                runs.push((Some(label), t));
            }
        }
    }
    // runs: 0 reset, 1..=500 tick, 501 dispatch, 502..=1001 tick, 1002 dispatch.
    assert_eq!(runs.len(), 1003);

    let led: Vec<(usize, Vec<(u64, u64)>)> = runs
        .iter()
        .enumerate()
        .skip(1)
        .map(|(k, (_, t))| {
            let s = mmio_stores(t)
                .into_iter()
                .filter(|&(a, _)| (port.extent.0..port.extent.1).contains(&a))
                .collect::<Vec<_>>();
            (k, s)
        })
        .filter(|(_, s)| !s.is_empty())
        .collect();
    assert_eq!(
        led,
        vec![
            (501, vec![(bsrr, 1 << bit)]),
            (1002, vec![(bsrr, 1 << (bit + 16))])
        ],
        "the LED pin is set at the first dispatch entry and cleared at the second"
    );
    assert_eq!(bit, 5, "the board's LED is on pin 5 of its port");

    let in_taken = |a: u64| b.taken.iter().any(|&(_, lo, hi)| lo <= a && a < hi);
    for (k, (_, t)) in runs.iter().enumerate() {
        for ev in &t.events {
            if let TraceEvent::Access { addr, .. } = ev {
                assert!(
                    in_taken(*addr),
                    "run {k}: access at {addr:#010x} outside every taken extent"
                );
            }
        }
    }
}
