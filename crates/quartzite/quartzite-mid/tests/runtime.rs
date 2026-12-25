//! Rows 92 to 94 of the slice 2 plan (plan section 7 M): the generated units of
//! quartzite 29.5.5 and the boot plan, run in the reference interpreter (29.5.1 LI6, LI8, LI9).
//! Package WP-M3.
//!
//! The input is stated as values, as stage 3 and the G474 fixture set give them for Blinky
//! (`conformance/quartzite/_fixtures/g4/*.qzp`, `stm32g474.qzf`, `examples/blinky/blinky/blinky.qz`).
//! The fact compiler, the board binding and the context graph are other packages' (WP-F0, WP-F1,
//! WP-M1); `lower` over the real files is the from-source rows of WP-Q. `GPIO_V2.mode_output` is the
//! fixture's read-modify-write and `RCC_G4.enable` its field-parameter write (IC-QZ bump ~QN4FGE8).
//! `tests/units.rs` includes this file for the fixture.

#![allow(dead_code)] // the fixture half is shared with tests/units.rs
#![allow(clippy::missing_panics_doc, clippy::doc_markdown)] // test helpers panic on a broken fixture

use std::collections::BTreeMap;

use quartzite_front::{
    Access, CacheFact, FieldFact, FieldRef, IdleMode, Init, PeripheralFact, PinFact, PinRole,
    PwmPin, RegisterFact, ResetCauseFact, SeqRef, SeqTarget, SeqValue, TimeCap, UnusedMode,
    VectorFact, WatchdogStart,
};
use quartzite_lir::{
    AccessClass, AddressMap, Block, BlockLine, BoundKind, BoundRow, DataKind, Extent, ForeignCall,
    Init as LirInit, Instr, InterpRun, InterpWorld, LirData, LirFn, LirMemory, LirSpace, LirTrace,
    LirUnit, LirValue, Op, Place, RamMode, ScriptWorld, SpanPos, SpanRow, Symbol, Target,
    Terminator, TraceEnd, TraceEvent, VerifiedBuild, interpret_in, parse_unit, verify_all,
};
use quartzite_mid::rt::{
    AdcArm, AdcIn, BudgetIn, ClockIn, CountIn, IdentityIn, PwmChannelIn, PwmIn, Ratio, RevisionIn,
    RootIn, RtFacts, RtInput, RtOut, RtSeq, RtStep, RunIn, StrapIn, TickIn, UsartIn,
};
use quartzite_mid::{BootPlan, Context, ContextKind, Release, Taken};

/// A symbol.
pub fn sym(s: &str) -> Symbol {
    Symbol::new(s)
}

fn fref(p: &str, r: &str, f: Option<&str>) -> FieldRef {
    FieldRef {
        peripheral: sym(p),
        reg: sym(r),
        field: f.map(sym),
    }
}

fn r(n: u128, d: u128) -> Ratio {
    Ratio::new(n, d).expect("non-zero denominator")
}

/// The facts of the G474 fixture set that the generated units read.
#[derive(Default)]
pub struct Facts {
    periph: BTreeMap<Symbol, PeripheralFact>,
    regs: BTreeMap<(Symbol, Symbol), RegisterFact>,
    seqs: BTreeMap<(Symbol, Symbol), RtSeq>,
    vectors: BTreeMap<Symbol, VectorFact>,
    caches: BTreeMap<Symbol, CacheFact>,
}

impl RtFacts for Facts {
    fn peripheral(&self, name: &Symbol) -> Option<&PeripheralFact> {
        self.periph.get(name)
    }
    fn register(&self, block: &Symbol, reg: &Symbol) -> Option<&RegisterFact> {
        self.regs.get(&(block.clone(), reg.clone()))
    }
    fn sequence(&self, block: &Symbol, name: &Symbol) -> Option<RtSeq> {
        self.seqs.get(&(block.clone(), name.clone())).cloned()
    }
    fn vector(&self, source: &Symbol) -> Option<&VectorFact> {
        self.vectors.get(source)
    }
    fn vector_words(&self) -> u32 {
        105
    }
    /// `level { bits: 8, top: 0 }` and `priority_bits: 4`: level k is `k << 4`.
    fn level_value(&self, level: u32) -> Option<u64> {
        (level < 16).then(|| u64::from(level) << 4)
    }
    fn cache(&self, name: &Symbol) -> Option<&CacheFact> {
        self.caches.get(name)
    }
}

impl Facts {
    fn p(&mut self, name: &str, block: &str, base: u64, f: impl FnOnce(&mut PeripheralFact)) {
        let mut p = PeripheralFact {
            name: sym(name),
            block: sym(block),
            space: sym("data"),
            base,
            extent: (base, base + 0x400),
            time_source: Vec::new(),
            vector: None,
            vectors: Vec::new(),
            pwm: Vec::new(),
            gate: None,
            kernel: None,
            start: None,
        };
        f(&mut p);
        self.periph.insert(sym(name), p);
    }

    /// A register with a braced layout: `(name, lo, bits, access)`.
    fn reg(&mut self, block: &str, name: &str, offset: u64, fields: &[(&str, u8, u8, Access)]) {
        self.regs.insert(
            (sym(block), sym(name)),
            RegisterFact {
                block: sym(block),
                name: sym(name),
                offset,
                bits: 32,
                access: None,
                fields: fields
                    .iter()
                    .map(|&(n, lo, bits, access)| FieldFact {
                        name: sym(n),
                        lo,
                        bits,
                        access,
                    })
                    .collect(),
                reset: None,
            },
        );
    }

    fn whole(&mut self, block: &str, name: &str, offset: u64, access: Access) {
        self.regs.insert(
            (sym(block), sym(name)),
            RegisterFact {
                block: sym(block),
                name: sym(name),
                offset,
                bits: 32,
                access: Some(access),
                fields: Vec::new(),
                reset: None,
            },
        );
    }

    fn seq(&mut self, block: &str, name: &str, params: &[&str], steps: Vec<RtStep>) {
        self.seqs.insert(
            (sym(block), sym(name)),
            RtSeq {
                params: params.iter().map(|p| sym(p)).collect(),
                steps,
                settle: None,
            },
        );
    }
}

fn t(param: u32, reg: &str, field: Option<&str>) -> SeqTarget {
    SeqTarget {
        param,
        reg: sym(reg),
        field: field.map(sym),
    }
}

fn w(param: u32, reg: &str, field: Option<&str>, value: SeqValue) -> RtStep {
    RtStep::Write {
        target: t(param, reg, field),
        value,
    }
}

fn int(n: u64) -> SeqValue {
    SeqValue::Int(n)
}

fn yes() -> SeqValue {
    SeqValue::Bool(true)
}

fn no() -> SeqValue {
    SeqValue::Bool(false)
}

fn par(i: u32) -> SeqValue {
    SeqValue::Param(i)
}

/// The `stm32g474.qzf` peripheral rows and the cache sequences, as the generated units read them.
fn g474_parts(f: &mut Facts) {
    use Access::Ro;
    // stm32g474.qzf
    for (name, base, gate) in [
        ("tim6", 0x4000_1000, "TIM6EN"),
        ("tim7", 0x4000_1400, "TIM7EN"),
    ] {
        f.p(name, "TIM_BASIC", base, |p| {
            p.time_source = vec![TimeCap::Counter { width: 16 }, TimeCap::PeriodIrq];
            p.vector = Some(sym(name));
            p.gate = Some(fref("rcc", "APB1ENR1", Some(gate)));
            p.kernel = Some(sym("timer"));
        });
    }
    f.p("iwdg", "IWDG_V1", 0x4000_3000, |p| {
        p.start = Some(WatchdogStart::Software);
        p.kernel = Some(sym("lsi"));
    });
    f.p("rcc", "RCC_G4", 0x4002_1000, |_| {});
    f.p("flash_if", "FLASH_G4", 0x4002_2000, |p| {
        p.gate = Some(fref("rcc", "AHB1ENR", Some("FLASHEN")));
    });
    f.p("gpioa", "GPIO_V2", 0x4800_0000, |p| {
        p.gate = Some(fref("rcc", "AHB2ENR", Some("GPIOAEN")));
    });
    f.p("gpioc", "GPIO_V2", 0x4800_0800, |p| {
        p.gate = Some(fref("rcc", "AHB2ENR", Some("GPIOCEN")));
    });
    f.p("dbgmcu", "DBGMCU_G4", 0xE004_2000, |_| {});
    f.reg(
        "DBGMCU_G4",
        "IDCODE",
        0x00,
        &[("DEV_ID", 0, 12, Ro), ("REV_ID", 16, 16, Ro)],
    );
    f.whole("GPIO_V2", "IDR", 0x10, Ro);
    for (name, seq) in [("art_i", "art_i_on"), ("art_d", "art_d_on")] {
        f.caches.insert(
            sym(name),
            CacheFact {
                name: sym(name),
                on: SeqRef {
                    peripheral: sym("flash_if"),
                    sequence: sym(seq),
                },
            },
        );
    }
}

/// The G474 fixture set, as far as the generated units read it.
#[allow(clippy::too_many_lines)] // one fact file after another
pub fn g474() -> Facts {
    use Access::{Ro, Rw, W0c, W1s, Wo};
    let mut f = Facts::default();
    // cortex_m4.qzp, scb.qzp, nvic.qzp
    f.p("scb", "SCB", 0xE000_ED00, |_| {});
    f.p("nvic", "NVIC", 0xE000_E100, |_| {});
    f.reg(
        "SCB",
        "ICSR",
        0x04,
        &[
            ("VECTACTIVE", 0, 9, Ro),
            ("PENDSVCLR", 27, 1, W1s),
            ("PENDSVSET", 28, 1, W1s),
        ],
    );
    f.whole("SCB", "VTOR", 0x08, Rw);
    f.reg(
        "SCB",
        "SHPR3",
        0x20,
        &[("PRI_14", 16, 8, Rw), ("PRI_15", 24, 8, Rw)],
    );
    f.seq(
        "SCB",
        "pend_pendsv",
        &["s"],
        vec![w(0, "ICSR", Some("PENDSVSET"), yes())],
    );
    f.reg(
        "NVIC",
        "ISER1",
        0x004,
        &[("SETENA_54", 22, 1, W1s), ("SETENA_55", 23, 1, W1s)],
    );
    f.reg(
        "NVIC",
        "IPR13",
        0x334,
        &[
            ("PRI_52", 0, 8, Rw),
            ("PRI_53", 8, 8, Rw),
            ("PRI_54", 16, 8, Rw),
            ("PRI_55", 24, 8, Rw),
        ],
    );
    f.vectors.insert(
        sym("pendsv"),
        VectorFact {
            source: sym("pendsv"),
            word: 14,
            level: Some(fref("scb", "SHPR3", Some("PRI_14"))),
            enable: None,
            pend: Some(SeqRef {
                peripheral: sym("scb"),
                sequence: sym("pend_pendsv"),
            }),
        },
    );
    for (src, word, pri, ena) in [
        ("tim6", 70, "PRI_54", "SETENA_54"),
        ("tim7", 71, "PRI_55", "SETENA_55"),
    ] {
        f.vectors.insert(
            sym(src),
            VectorFact {
                source: sym(src),
                word,
                level: Some(fref("nvic", "IPR13", Some(pri))),
                enable: Some(fref("nvic", "ISER1", Some(ena))),
                pend: None,
            },
        );
    }
    g474_parts(&mut f);
    // tim_basic.qzp
    f.reg(
        "TIM_BASIC",
        "CR1",
        0x00,
        &[
            ("CEN", 0, 1, Rw),
            ("UDIS", 1, 1, Rw),
            ("URS", 2, 1, Rw),
            ("OPM", 3, 1, Rw),
            ("ARPE", 7, 1, Rw),
        ],
    );
    f.reg("TIM_BASIC", "DIER", 0x0C, &[("UIE", 0, 1, Rw)]);
    f.reg("TIM_BASIC", "SR", 0x10, &[("UIF", 0, 1, W0c)]);
    f.reg("TIM_BASIC", "EGR", 0x14, &[("UG", 0, 1, Wo)]);
    f.whole("TIM_BASIC", "CNT", 0x24, Rw);
    f.whole("TIM_BASIC", "PSC", 0x28, Rw);
    f.whole("TIM_BASIC", "ARR", 0x2C, Rw);
    f.seq(
        "TIM_BASIC",
        "start_periodic",
        &["t", "psc", "arr"],
        vec![
            w(0, "PSC", None, par(1)),
            w(0, "ARR", None, par(2)),
            w(0, "DIER", Some("UIE"), yes()),
            w(0, "CR1", Some("CEN"), yes()),
        ],
    );
    f.seq(
        "TIM_BASIC",
        "clear_update",
        &["t"],
        vec![w(0, "SR", Some("UIF"), no())],
    );
    f.seq(
        "TIM_BASIC",
        "arm",
        &["t", "counts"],
        vec![
            w(0, "CR1", Some("CEN"), no()),
            w(0, "CNT", None, int(0)),
            w(0, "ARR", None, par(1)),
            w(0, "SR", Some("UIF"), no()),
            w(0, "DIER", Some("UIE"), yes()),
            w(0, "CR1", Some("OPM"), yes()),
            w(0, "CR1", Some("CEN"), yes()),
        ],
    );
    f.seq(
        "TIM_BASIC",
        "disarm",
        &["t"],
        vec![
            w(0, "CR1", Some("CEN"), no()),
            w(0, "DIER", Some("UIE"), no()),
            w(0, "SR", Some("UIF"), no()),
        ],
    );
    // iwdg_v1.qzp
    f.reg("IWDG_V1", "KR", 0x00, &[("KEY", 0, 16, Wo)]);
    f.reg("IWDG_V1", "PR", 0x04, &[("PR", 0, 3, Rw)]);
    f.reg("IWDG_V1", "RLR", 0x08, &[("RL", 0, 12, Rw)]);
    f.seq(
        "IWDG_V1",
        "start",
        &["w", "prescaler", "reload"],
        vec![
            w(0, "KR", Some("KEY"), int(0xCCCC)),
            w(0, "KR", Some("KEY"), int(0x5555)),
            w(0, "PR", Some("PR"), par(1)),
            w(0, "RLR", Some("RL"), par(2)),
            w(0, "KR", Some("KEY"), int(0xAAAA)),
        ],
    );
    f.seq(
        "IWDG_V1",
        "kick",
        &["w"],
        vec![w(0, "KR", Some("KEY"), int(0xAAAA))],
    );
    // gpio_v2.qzp
    f.whole("GPIO_V2", "MODER", 0x00, Rw);
    f.whole("GPIO_V2", "BSRR", 0x18, Wo);
    let one_shl = |by: SeqValue| SeqValue::Shl(Box::new(int(1)), Box::new(by));
    let add = |a: SeqValue, b: SeqValue| SeqValue::Add(Box::new(a), Box::new(b));
    f.seq(
        "GPIO_V2",
        "set",
        &["p", "bit"],
        vec![w(0, "BSRR", None, one_shl(par(1)))],
    );
    f.seq(
        "GPIO_V2",
        "clear",
        &["p", "bit"],
        vec![w(0, "BSRR", None, one_shl(add(par(1), int(16))))],
    );
    f.seq(
        "GPIO_V2",
        "mode_output",
        &["p", "bit"],
        // p.MODER = (p.MODER & ~(0b11 << (2 * bit))) | (0b01 << (2 * bit));
        vec![w(0, "MODER", None, {
            let b = Box::new;
            let moder = SeqTarget {
                param: 0,
                reg: Symbol::new("MODER"),
                field: None,
            };
            let at = |k: u64| SeqValue::Shl(b(int(k)), b(SeqValue::Mul(b(int(2)), b(par(1)))));
            SeqValue::Or(
                b(SeqValue::And(
                    b(SeqValue::Read(moder)),
                    b(SeqValue::Not(b(at(0b11)))),
                )),
                b(at(0b01)),
            )
        })],
    );
    let at = |k: u64| {
        let b = Box::new;
        SeqValue::Shl(b(int(k)), b(SeqValue::Mul(b(int(2)), b(par(1)))))
    };
    let moder = || {
        SeqValue::Read(SeqTarget {
            param: 0,
            reg: Symbol::new("MODER"),
            field: None,
        })
    };
    f.seq(
        "GPIO_V2",
        "mode_input",
        &["p", "bit"],
        vec![w(
            0,
            "MODER",
            None,
            SeqValue::And(
                Box::new(moder()),
                Box::new(SeqValue::Not(Box::new(at(0b11)))),
            ),
        )],
    );
    f.seq(
        "GPIO_V2",
        "mode_analog",
        &["p", "bit"],
        vec![w(
            0,
            "MODER",
            None,
            SeqValue::Or(Box::new(moder()), Box::new(at(0b11))),
        )],
    );
    // rcc_g4.qzp
    f.reg(
        "RCC_G4",
        "CR",
        0x00,
        &[
            ("HSION", 8, 1, Rw),
            ("HSIRDY", 10, 1, Ro),
            ("PLLON", 24, 1, Rw),
            ("PLLRDY", 25, 1, Ro),
        ],
    );
    f.reg(
        "RCC_G4",
        "CFGR",
        0x08,
        &[("SW", 0, 2, Rw), ("SWS", 2, 2, Ro), ("HPRE", 4, 4, Rw)],
    );
    f.seq(
        "RCC_G4",
        "ahb_div2",
        &["r"],
        vec![w(0, "CFGR", Some("HPRE"), int(8))],
    );
    f.seq(
        "RCC_G4",
        "ahb_div1",
        &["r"],
        vec![w(0, "CFGR", Some("HPRE"), int(0))],
    );
    f.reg(
        "RCC_G4",
        "PLLCFGR",
        0x0C,
        &[
            ("PLLSRC", 0, 2, Rw),
            ("PLLM", 4, 4, Rw),
            ("PLLN", 8, 7, Rw),
            ("PLLREN", 24, 1, Rw),
            ("PLLR", 25, 2, Rw),
        ],
    );
    f.seq(
        "RCC_G4",
        "enable",
        &["r", "field"],
        vec![RtStep::WriteParam {
            param: 1,
            value: SeqValue::Bool(true),
        }],
    );
    f.reg("RCC_G4", "AHB1ENR", 0x48, &[("FLASHEN", 8, 1, Rw)]);
    f.reg(
        "RCC_G4",
        "AHB2ENR",
        0x4C,
        &[("GPIOAEN", 0, 1, Rw), ("GPIOCEN", 2, 1, Rw)],
    );
    f.reg(
        "RCC_G4",
        "APB1ENR1",
        0x58,
        &[
            ("TIM6EN", 4, 1, Rw),
            ("TIM7EN", 5, 1, Rw),
            ("PWREN", 28, 1, Rw),
        ],
    );
    f.reg(
        "RCC_G4",
        "CSR",
        0x94,
        &[
            ("LSION", 0, 1, Rw),
            ("LSIRDY", 1, 1, Ro),
            ("RMVF", 23, 1, Rw),
            ("BORRSTF", 27, 1, Ro),
        ],
    );
    f.seq(
        "RCC_G4",
        "sysclk_pll_170",
        &["r"],
        vec![
            w(0, "PLLCFGR", Some("PLLSRC"), int(2)),
            w(0, "PLLCFGR", Some("PLLM"), int(3)),
            w(0, "PLLCFGR", Some("PLLN"), int(85)),
            w(0, "PLLCFGR", Some("PLLR"), int(0)),
            w(0, "PLLCFGR", Some("PLLREN"), yes()),
            w(0, "CR", Some("PLLON"), yes()),
            RtStep::Await {
                target: t(0, "CR", Some("PLLRDY")),
                equals: yes(),
                within_s: r(2, 1000),
            },
            w(0, "CFGR", Some("SW"), int(3)),
            RtStep::Await {
                target: t(0, "CFGR", Some("SWS")),
                equals: int(3),
                within_s: r(1, 1000),
            },
        ],
    );
    f.seqs
        .get_mut(&(sym("RCC_G4"), sym("sysclk_pll_170")))
        .expect("stated above")
        .settle = Some(170);
    // pwr_g4.qzp
    f.p("pwr", "PWR_G4", 0x4000_7000, |p| {
        p.gate = Some(fref("rcc", "APB1ENR1", Some("PWREN")));
    });
    f.reg("PWR_G4", "CR5", 0x80, &[("R1MODE", 8, 1, Rw)]);
    f.seq(
        "PWR_G4",
        "boost_on",
        &["p"],
        vec![w(0, "CR5", Some("R1MODE"), no())],
    );
    // flash_g4.qzp
    f.reg(
        "FLASH_G4",
        "ACR",
        0x00,
        &[
            ("LATENCY", 0, 4, Rw),
            ("ICEN", 9, 1, Rw),
            ("DCEN", 10, 1, Rw),
        ],
    );
    f.seq(
        "FLASH_G4",
        "latency_4ws",
        &["f"],
        vec![
            w(0, "ACR", Some("LATENCY"), int(4)),
            RtStep::Await {
                target: t(0, "ACR", Some("LATENCY")),
                equals: int(4),
                within_s: r(1, 1000),
            },
        ],
    );
    f.seq(
        "FLASH_G4",
        "art_i_on",
        &["f"],
        vec![w(0, "ACR", Some("ICEN"), yes())],
    );
    f.seq(
        "FLASH_G4",
        "art_d_on",
        &["f"],
        vec![w(0, "ACR", Some("DCEN"), yes())],
    );
    f
}

fn ctx(name: &str, kind: ContextKind, level: Option<u32>, vector: Option<&str>) -> Context {
    Context {
        name: sym(name),
        kind,
        level,
        vector: vector.map(sym),
        dispatched_by: None,
        releases: Vec::new(),
    }
}

fn taken(resource: &str, demander: &str) -> Taken {
    Taken {
        resource: sym(resource),
        demander: sym(demander),
        extent: None,
    }
}

/// Blinky after stage 3, as 29.5.5 and G.0c give it.
#[allow(clippy::too_many_lines)] // one field after another
pub fn blinky() -> RtInput {
    let mut tick = ctx("rt.tick", ContextKind::Tick, Some(1), Some("tim6"));
    tick.releases = vec![Release {
        context: sym("ctx.blink"),
        every_ticks: 500,
    }];
    let mut blink = ctx("ctx.blink", ContextKind::Task, None, None);
    blink.dispatched_by = Some(sym("rt.dispatch.0"));
    let mhz170 = Ratio::int(170_000_000);
    RtInput {
        isa: sym("thumbv7em"),
        atomic_width: 32,
        vector_base: Some(fref("scb", "VTOR", None)),
        ram: (sym("data"), 32),
        init: vec![
            Init::Zero { kind: sym("bss") },
            Init::Copy {
                kind: sym("data"),
                from: sym("flash"),
            },
        ],
        idle: IdleMode::Wait,
        reset_cause: Some(ResetCauseFact {
            read: fref("rcc", "CSR", None),
            clear: Some(fref("rcc", "CSR", Some("RMVF"))),
            map: vec![(sym("BORRSTF"), sym("PowerOn"))],
        }),
        identity: None,
        caches: vec![sym("art_i"), sym("art_d")],
        clock: Some(ClockIn {
            apply: [
                ("rcc", "ahb_div2"),
                ("pwr", "boost_on"),
                ("flash_if", "latency_4ws"),
                ("rcc", "sysclk_pll_170"),
                ("rcc", "ahb_div1"),
            ]
            .iter()
            .map(|(p, q)| SeqRef {
                peripheral: sym(p),
                sequence: sym(q),
            })
            .collect(),
            sysclk_hz: mhz170,
        }),
        contexts: vec![
            ctx("boot", ContextKind::Boot, None, None),
            ctx("rt.expiry", ContextKind::Expiry, Some(0), Some("tim7")),
            tick,
            ctx(
                "rt.dispatch.0",
                ContextKind::Dispatch,
                Some(2),
                Some("pendsv"),
            ),
            blink,
            ctx("rt.panic", ContextKind::Panic, None, None),
        ],
        taken: vec![
            taken("tim6", "tick"),
            taken("pendsv", "dispatch"),
            taken("tim7", "budget_timer"),
            taken("gpioa", "ctx.blink"),
            taken("iwdg", "watchdog"),
        ],
        unused: Some(UnusedMode::Analog),
        pins: vec![PinFact {
            net: sym("led"),
            pin: sym("pa5"),
            port: sym("gpioa"),
            bit: 5,
            role: PinRole::GpioOut,
            active_high: true,
            safe_high: Some(false),
        }],
        pwm: Vec::new(),
        adc: Vec::new(),
        count: Vec::new(),
        usart: Vec::new(),
        i2c: Vec::new(),
        spi: Vec::new(),
        tick: Some(TickIn {
            timer: sym("tim6"),
            hz: Ratio::int(1000),
            kernel_hz: (mhz170, mhz170),
        }),
        budget: Some(BudgetIn {
            timer: sym("tim7"),
            kernel_hi_hz: mhz170,
        }),
        runs: vec![RunIn {
            context: sym("ctx.blink"),
            every_s: r(1, 2),
            deadline_s: r(1, 2),
            budget_s: r(20, 1_000_000),
        }],
        root: Some(RootIn {
            watchdog: sym("iwdg"),
            every_s: r(1, 4),
            leaves: vec![sym("blink")],
            kernel_hi_hz: Ratio::int(33_000),
            dividers: vec![4, 8, 16, 32, 64, 128, 256, 256],
        }),
    }
}

/// A stand-in for what `quartzite-rt::startup_unit` writes from the boot plan (no `init` loops, so
/// no linker-defined extent is needed): the vector table, `@reset` calling early and entry, then
/// the `wait` loop.
pub fn startup(plan: &BootPlan) -> LirUnit {
    let mut init = vec![LirInit::Addr {
        sym: sym("__lk.stack.hi"),
        offset: 0,
    }];
    init.extend(plan.vectors.iter().map(|v| match v {
        Some(h) => LirInit::Addr {
            sym: h.clone(),
            offset: 0,
        },
        None => LirInit::Bytes(vec![0; 4]),
    }));
    let call = |s: &Symbol| Instr {
        result: None,
        op: Op::Call {
            callee: s.clone(),
            args: Vec::new(),
        },
    };
    let mut b0 = Vec::new();
    if let Some(e) = &plan.early {
        b0.push(call(e));
    }
    b0.push(call(&plan.entry));
    let n0 = u32::try_from(b0.len()).unwrap();
    let reset = sym("reset");
    let mut spans: Vec<SpanRow> = (0..=n0)
        .map(|line| SpanRow {
            func: reset.clone(),
            at: BlockLine { block: 0, line },
            pos: SpanPos::Generated(sym("startup")),
        })
        .collect();
    spans.extend((0..2).map(|line| SpanRow {
        func: reset.clone(),
        at: BlockLine { block: 1, line },
        pos: SpanPos::Generated(sym("startup")),
    }));
    LirUnit {
        name: sym("startup"),
        context: sym("boot"),
        spaces: vec![LirSpace {
            name: plan.space.clone(),
            bits: 32,
            stack: true,
        }],
        data: vec![LirData {
            sym: sym("vectors"),
            space: plan.space.clone(),
            kind: DataKind::Rodata,
            place: Place::Default,
            vectors: true,
            align: 4,
            init,
        }],
        fns: vec![LirFn {
            sym: reset.clone(),
            params: Vec::new(),
            result: None,
            noreturn: true,
            place: None,
            slots: Vec::new(),
            blocks: vec![
                Block {
                    id: 0,
                    params: Vec::new(),
                    instrs: b0,
                    term: Terminator::Jump(Target {
                        block: 1,
                        args: Vec::new(),
                    }),
                },
                Block {
                    id: 1,
                    params: Vec::new(),
                    instrs: vec![Instr {
                        result: None,
                        op: Op::Wait,
                    }],
                    term: Terminator::Jump(Target {
                        block: 1,
                        args: Vec::new(),
                    }),
                },
            ],
        }],
        bounds: vec![BoundRow {
            func: reset,
            block: 1,
            bound: BoundKind::Unbounded,
        }],
        ranges: Vec::new(),
        windows: Vec::new(),
        spans,
    }
}

/// The address of the pin's `set` store, which the `ctx.blink` stand-in makes once per entry.
pub const BSRR: u64 = 0x4800_0018;

/// A stand-in for the `ctx.blink` unit of WP-M2: its entry stores `1 << 5` to GPIOA BSRR.
pub fn ctx_blink() -> LirUnit {
    parse_unit(
        b"lir 1\nunit ctx.blink context ctx.blink\nspace data bits 32\nfn @ctx.blink.entry() -> void {\nb0():\n    v0: i32 = iconst 1207959576\n    v1: i32 = iconst 32\n    store data mmio1 v0, v1\n    ret\n}\nspan @ctx.blink.entry b0.0 generated(entry)\nspan @ctx.blink.entry b0.1 generated(entry)\nspan @ctx.blink.entry b0.2 generated(entry)\nspan @ctx.blink.entry b0.3 generated(entry)\n",
    )
    .expect("the stand-in is canonical")
}

/// Every unit of the build in unit order: startup, `rt.boot`, the levels, `ctx.blink`, `rt.panic`.
pub fn build_units(out: &RtOut) -> Vec<LirUnit> {
    let mut u = vec![startup(&out.plan), out.boot.clone()];
    u.extend(out.levels.iter().cloned());
    u.push(ctx_blink());
    u.push(out.panic.clone());
    u
}

/// Functions in flash from 0x0800_0101, data items in RAM from 0x2000_0000, in unit order.
pub fn address_map(units: &[LirUnit]) -> AddressMap {
    let mut symbols = BTreeMap::new();
    let (mut code, mut ram) = (0x0800_0101_u64, 0x2000_0000_u64);
    for u in units {
        for d in &u.data {
            if d.vectors {
                symbols.insert(d.sym.clone(), 0x0800_0000);
            } else {
                symbols.insert(d.sym.clone(), ram);
                ram += 4;
            }
        }
        for f in &u.fns {
            symbols.insert(f.sym.clone(), code);
            code += 0x100;
        }
    }
    symbols.insert(sym("__lk.stack.hi"), 0x2000_8000);
    AddressMap {
        symbols,
        stack: Extent {
            lo: 0x2000_7000,
            hi: 0x2000_8000,
            load: None,
        },
        extents: BTreeMap::new(),
    }
}

/// Blinky's generated units and boot plan.
pub fn generate() -> RtOut {
    quartzite_mid::rt::generate(&blinky(), &g474()).expect("Blinky's runtime generates")
}

/// The `mmio1` stores of a trace, as `(addr, value)`.
pub fn stores(t: &LirTrace) -> Vec<(u64, u64)> {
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

/// One entry run of `entry` on `mem` (LI9).
pub fn run(
    build: &VerifiedBuild<'_>,
    map: &AddressMap,
    mem: &mut LirMemory,
    entry: &str,
    world: &mut dyn InterpWorld,
) -> LirTrace {
    let entry = sym(entry);
    let r = InterpRun {
        build,
        entry: &entry,
        args: &[],
        map,
        ram: RamMode::Initialised,
        step_limit: 10_000_000,
    };
    interpret_in(&r, mem, world).expect("the run is well formed")
}

const ICSR: u64 = 0xE000_ED04;
const PENDSVSET: u64 = 1 << 28;
const IWDG_KR: u64 = 0x4000_3000;

/// The world of a reset run: every register reads as all ones, so each `await` on a flag holds at
/// its first read, except `FLASH_ACR`, which reads back the 4 wait states `latency_4ws` wrote. The
/// first `wait` ends the run (LI8).
struct ResetWorld {
    waits: u64,
}

impl InterpWorld for ResetWorld {
    fn load(&mut self, _space: &Symbol, addr: u64, _width: u8) -> Option<u64> {
        Some(if addr == 0x4002_2000 {
            0xffff_fff4
        } else {
            0xffff_ffff
        })
    }
    fn store(&mut self, _space: &Symbol, _addr: u64, _width: u8, _value: u64) {}
    fn foreign(&mut self, _sym: &Symbol, _args: &[LirValue]) -> Option<ForeignCall> {
        None
    }
    fn wait(&mut self) -> bool {
        self.waits += 1;
        false
    }
}

// ---- row 92 ----

#[test]
fn the_boot_plan_names_every_bound_vector_and_no_other() {
    let plan = generate().plan;
    assert_eq!(plan.arch, sym("thumbv7em"));
    assert_eq!(plan.space, sym("data"));
    assert_eq!(
        plan.vectors.len(),
        104,
        "vector_words 105, less the stack pointer word"
    );
    let bound: Vec<(usize, &str)> = plan
        .vectors
        .iter()
        .enumerate()
        .filter_map(|(i, v)| v.as_ref().map(|s| (i + 1, s.as_str())))
        .collect();
    assert_eq!(
        bound,
        [
            (1, "reset"),
            (2, "rt.panic.enter"),
            (3, "rt.panic.enter"),
            (14, "rt.dispatch.0.isr"),
            (70, "rt.tick.isr"),
            (71, "rt.expiry.isr"),
        ],
        "word, function: reset, the fail-closed NMI and HardFault traps (C6), the three bound vectors"
    );
    assert_eq!(plan.early, Some(sym("rt.boot.early")));
    assert_eq!(plan.entry, sym("rt.boot.entry"));
    assert_eq!(plan.init, blinky().init);
    assert_eq!(plan.idle, IdleMode::Wait);
}

// ---- row 93 ----

#[test]
fn the_early_phase_reads_no_uninitialised_ram() {
    let out = generate();
    let units = build_units(&out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Reset);
    // S1: the CSR read and the RMVF clear (a read-modify-write: two loads).
    let mut world = ScriptWorld::new(vec![0xffff_ffff; 2], Vec::new());
    let t = run(&build, &map, &mut mem, "rt.boot.early", &mut world);
    assert_eq!(t.end, TraceEnd::Ret(None), "{t:?}");
    assert_eq!(stores(&t), [(0x4002_1094, 0xffff_ffff)]);
    // The whole reset run, S1 to the idle `wait`, on RAM nothing initialised.
    let mut mem = LirMemory::new(&build, &map, RamMode::Reset);
    let mut world = ResetWorld { waits: 0 };
    let t = run(&build, &map, &mut mem, "reset", &mut world);
    assert_eq!(t.end, TraceEnd::Idle, "{t:?}");
    let s = stores(&t);
    assert!(
        s.contains(&(0xE000_ED08, 0x0800_0000)),
        "S2: VTOR is the table's address"
    );
    assert!(s.contains(&(0x4000_1028, 3)), "start_periodic: PSC 3");
    assert!(
        s.contains(&(0x4000_102C, 42_499)),
        "start_periodic: ARR 42499"
    );
    assert!(
        s.contains(&(0x4000_3008, 0xffff_f000 + 2063)),
        "start: RL 2063 kept bits"
    );
    assert!(
        s.contains(&(0x4800_0018, 1 << 21)),
        "led to its safe level before its mode"
    );
    let led_safe = s.iter().position(|x| x == &(0x4800_0018, 1 << 21)).unwrap();
    let led_mode = s.iter().position(|x| x.0 == 0x4800_0000).unwrap();
    assert!(led_safe < led_mode);
    // mode_output on pa5: MODER[11:10] = 0b01, the other bits kept (the world reads ones).
    assert_eq!(s[led_mode].1, 0xffff_f7ff, "MODER read-modify-write");
    // S3 (N14-Q253): PWREN before the boost mode, FLASHEN once, HPRE /2 first and /1 last.
    let at = |x: (u64, u64)| s.iter().position(|y| *y == x).expect("store present");
    let pwren = at((0x4002_1058, 0xffff_ffff));
    let boost = at((0x4000_7080, 0xffff_feff));
    assert!(pwren < boost);
    assert_eq!(
        s.iter().filter(|x| x.0 == 0x4002_1048).count(),
        1,
        "FLASHEN once"
    );
    let hpre: Vec<u64> = s
        .iter()
        .filter(|x| x.0 == 0x4002_1008)
        .map(|x| x.1)
        .collect();
    assert_eq!(hpre.first(), Some(&0xffff_ff8f), "HPRE 8 first");
    assert_eq!(hpre.last(), Some(&0xffff_ff0f), "HPRE 0 last");
}

// ---- row 94 ----

#[test]
fn five_hundred_tick_entries_release_blink_once() {
    let out = generate();
    let units = build_units(&out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Initialised);
    let mut kicks = Vec::new();
    for n in 1..=1000_u32 {
        let mut world = ScriptWorld::new(Vec::new(), Vec::new());
        let t = run(&build, &map, &mut mem, "rt.tick.isr", &mut world);
        assert_eq!(t.end, TraceEnd::Ret(None), "entry {n}: {t:?}");
        let s = stores(&t);
        assert_eq!(
            s[0],
            (0x4000_1010, 0xffff_fffe),
            "clear_update first (UIF is w0c)"
        );
        let pends = s.iter().filter(|x| **x == (ICSR, PENDSVSET)).count();
        assert_eq!(pends, usize::from(n % 500 == 0), "entry {n}");
        if s.contains(&(IWDG_KR, 0xAAAA)) {
            kicks.push(n);
        }
    }
    assert_eq!(
        kicks,
        [250, 500, 750, 1000],
        "every d / T_tick entries, watched task young enough"
    );
}

#[test]
fn a_dispatch_entry_serves_each_release_once_and_stamps_the_leaf() {
    let out = generate();
    let units = build_units(&out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Initialised);
    let tick = |mem: &mut LirMemory| {
        let mut world = ScriptWorld::new(Vec::new(), Vec::new());
        run(&build, &map, mem, "rt.tick.isr", &mut world)
    };
    let dispatch = |mem: &mut LirMemory| {
        let mut world = ScriptWorld::new(vec![0; 16], Vec::new());
        run(&build, &map, mem, "rt.dispatch.0.isr", &mut world)
    };
    let blinks = |t: &LirTrace| stores(t).iter().filter(|x| x.0 == BSRR).count();
    assert_eq!(blinks(&dispatch(&mut mem)), 0, "nothing released yet");
    for _ in 0..500 {
        tick(&mut mem);
    }
    let t = dispatch(&mut mem);
    assert_eq!(t.end, TraceEnd::Ret(None));
    assert_eq!(blinks(&t), 1);
    assert!(
        stores(&t).contains(&(0x4000_142C, 3400)),
        "arm: 20us at 170 MHz"
    );
    assert_eq!(blinks(&dispatch(&mut mem)), 0, "served");
    // Two releases before one entry: both served in it (DISPATCH_CAP 2).
    for _ in 0..1000 {
        tick(&mut mem);
    }
    assert_eq!(blinks(&dispatch(&mut mem)), 2);
    // Kicks stop once the watched task's stamp is older than its bound of 1000 ticks.
    let mut last_kick = 0;
    for n in 1..=2000_u32 {
        if stores(&tick(&mut mem)).contains(&(IWDG_KR, 0xAAAA)) {
            last_kick = n;
        }
    }
    assert_eq!(
        last_kick, 1000,
        "the stamp was taken at tick 1500; no kick after tick 2500"
    );
}

#[test]
fn a_kick_period_that_is_no_whole_number_of_ticks_is_unsupported() {
    let mut input = blinky();
    input.root.as_mut().unwrap().every_s = r(2505, 10_000);
    let e = quartzite_mid::rt::generate(&input, &g474()).unwrap_err();
    assert!(
        matches!(&e, quartzite_mid::MidFailure::Defect(quartzite_mid::MidDefect::Unsupported(s)) if s.contains("kick period")),
        "{e:?}"
    );
}

#[test]
fn a_part_with_a_narrow_atomic_width_is_unsupported() {
    let mut input = blinky();
    input.atomic_width = 16;
    let e = quartzite_mid::rt::generate(&input, &g474()).unwrap_err();
    assert!(
        matches!(&e, quartzite_mid::MidFailure::Defect(quartzite_mid::MidDefect::Unsupported(s)) if s.contains("atomic_width")),
        "{e:?}"
    );
}

// ---- PWM claims (5.1a, N14-Q289) ----

const TIM1: u64 = 0x4001_2C00;

/// Blinky with one centre-aligned timer claim with `break:` and one complementary channel, and the
/// sequences such a claim calls.
fn pwm_build() -> RtOut {
    use Access::{Rw, Wo};
    let mut f = g474();
    f.p("tim1", "TIM_ADV", TIM1, |_| {});
    for (name, offset) in [("CR1", 0x00), ("ARR", 0x2C), ("RCR", 0x30), ("CCR1", 0x34)] {
        f.whole("TIM_ADV", name, offset, Rw);
    }
    f.reg("TIM_ADV", "EGR", 0x14, &[("BG", 7, 1, Wo)]);
    f.reg(
        "TIM_ADV",
        "BDTR",
        0x44,
        &[("DTG", 0, 8, Rw), ("MOE", 15, 1, Rw)],
    );
    let one = |reg: &str, field: Option<&str>, v: SeqValue| vec![w(0, reg, field, v)];
    f.seq("TIM_ADV", "center", &["t"], one("CR1", None, int(0x20)));
    f.seq("TIM_ADV", "repeat", &["t", "rcr"], one("RCR", None, par(1)));
    f.seq(
        "TIM_ADV",
        "channel1_pair",
        &["t", "cmp"],
        one("CCR1", None, par(1)),
    );
    f.seq(
        "TIM_ADV",
        "start",
        &["t", "psc", "arr"],
        vec![w(0, "ARR", None, par(2)), w(0, "CR1", None, int(0x21))],
    );
    f.seq(
        "TIM_ADV",
        "outputs_on",
        &["t"],
        one("BDTR", Some("MOE"), yes()),
    );
    f.seq(
        "TIM_ADV",
        "break_off",
        &["t"],
        one("EGR", Some("BG"), yes()),
    );
    // AFRH of port B, standing in for the whole `mode_af_high`.
    f.p("gpiob", "GPIO_V2", 0x4800_0400, |_| {});
    f.seq(
        "GPIO_V2",
        "mode_af_high",
        &["p", "bit", "af"],
        one("BSRR", None, par(2)),
    );
    let mut input = blinky();
    let pin = |bit| PwmPin {
        net: sym("n"),
        port: sym("gpiob"),
        bit,
        af: 6,
    };
    input.pwm = vec![PwmIn {
        timer: sym("tim1"),
        center: true,
        brk: true,
        psc: 0,
        arr: 4250,
        rcr: 1,
        dead: Some((fref("tim1", "BDTR", Some("DTG")), 17)),
        channels: vec![PwmChannelIn {
            channel: 1,
            compare: 7,
            out: pin(13),
            out_n: Some(pin(14)),
        }],
    }];
    quartzite_mid::rt::generate(&input, &f).expect("the runtime generates")
}

#[test]
fn a_pwm_take_starts_its_timer_before_its_pins_and_the_panic_path_breaks_first() {
    let out = pwm_build();
    let units = build_units(&out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Reset);
    let t = run(
        &build,
        &map,
        &mut mem,
        "reset",
        &mut ResetWorld { waits: 0 },
    );
    assert_eq!(t.end, TraceEnd::Idle, "{t:?}");
    let s = stores(&t);
    let at = |addr: u64| {
        s.iter()
            .position(|x| x.0 == addr)
            .unwrap_or_else(|| panic!("no store to {addr:#x}"))
    };
    // center, repeat, dead time, channel, start, outputs on, pins.
    let order = [
        at(TIM1),
        at(TIM1 + 0x30),
        at(TIM1 + 0x44),
        at(TIM1 + 0x34),
        at(TIM1 + 0x2C),
        s.iter()
            .rposition(|x| x.0 == TIM1 + 0x44)
            .expect("the outputs on"),
        at(0x4800_0418),
    ];
    assert!(order.is_sorted(), "{order:?}");
    // The world reads ones: only the dead-time byte changes.
    assert_eq!(s[order[2]].1, 0xffff_ff11);
    assert_eq!(s[order[3]].1, 7);
    assert_eq!(
        s.iter().filter(|x| x.0 == 0x4800_0418).count(),
        2,
        "both pins of the pair"
    );
    let t = run(
        &build,
        &map,
        &mut mem,
        "rt.panic.enter",
        &mut ResetWorld { waits: 0 },
    );
    assert_eq!(
        stores(&t).first(),
        Some(&(TIM1 + 0x14, 1 << 7)),
        "break generation is the first store"
    );
}

// ---- encoder counts (12.1) ----

const TIM3: u64 = 0x4000_0400;

/// Blinky with one encoder count on tim3 and the sequences such a count calls.
fn count_build() -> RtOut {
    use Access::Rw;
    let mut f = g474();
    f.p("tim3", "TIM_GP16", TIM3, |_| {});
    f.whole("TIM_GP16", "CR1", 0x00, Rw);
    f.whole("TIM_GP16", "ARR", 0x2C, Rw);
    f.seq(
        "TIM_GP16",
        "start_count",
        &["t", "arr"],
        vec![w(0, "ARR", None, par(1)), w(0, "CR1", None, int(1))],
    );
    // AFRL of port B, standing in for the whole `mode_af`.
    f.p("gpiob", "GPIO_V2", 0x4800_0400, |_| {});
    f.seq(
        "GPIO_V2",
        "mode_af",
        &["p", "bit", "af"],
        vec![w(0, "BSRR", None, par(2))],
    );
    let mut input = blinky();
    let pin = |bit, af| PwmPin {
        net: sym("n"),
        port: sym("gpiob"),
        bit,
        af,
    };
    input.count = vec![CountIn {
        timer: sym("tim3"),
        reload: 4095,
        pins: vec![pin(4, 2), pin(5, 2)],
    }];
    quartzite_mid::rt::generate(&input, &f).expect("the runtime generates")
}

#[test]
fn an_encoder_count_sets_the_reload_and_starts_before_its_pins_change_function() {
    let out = count_build();
    let units = build_units(&out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Reset);
    let t = run(
        &build,
        &map,
        &mut mem,
        "reset",
        &mut ResetWorld { waits: 0 },
    );
    assert_eq!(t.end, TraceEnd::Idle, "{t:?}");
    let s = stores(&t);
    let reload = s
        .iter()
        .position(|x| *x == (TIM3 + 0x2C, 4095))
        .expect("the reload is per_rev - 1");
    let start = s
        .iter()
        .position(|x| x.0 == TIM3)
        .expect("the counter is started");
    let pins: Vec<usize> = (0..s.len()).filter(|&i| s[i].0 == 0x4800_0418).collect();
    assert_eq!(pins.len(), 2, "one write per pin: {s:?}");
    assert!(reload < start && start < pins[0], "{s:?}");
}

// ---- serial port claims (19.1) ----

const USART1: u64 = 0x4001_3800;

/// Blinky with one serial port on usart1 (`.8e2`, divisor 1700) and the sequence it calls.
fn usart_build(parity: quartzite_front::UartParity, data_bits: u8, stop_bits: u8) -> RtOut {
    use Access::Rw;
    let mut f = g474();
    f.p("usart1", "USART_V2", USART1, |_| {});
    f.reg(
        "USART_V2",
        "CR1",
        0x00,
        &[
            ("UE", 0, 1, Rw),
            ("RE", 2, 1, Rw),
            ("TE", 3, 1, Rw),
            ("PS", 9, 1, Rw),
            ("PCE", 10, 1, Rw),
            ("M0", 12, 1, Rw),
            ("M1", 28, 1, Rw),
        ],
    );
    f.reg("USART_V2", "CR2", 0x04, &[("STOP", 12, 2, Rw)]);
    f.whole("USART_V2", "BRR", 0x0C, Rw);
    f.seq(
        "USART_V2",
        "start_uart",
        &["u", "brr", "m1", "m0", "pce", "ps", "stop"],
        vec![
            w(0, "BRR", None, par(1)),
            w(0, "CR2", Some("STOP"), par(6)),
            w(0, "CR1", Some("M1"), par(2)),
            w(0, "CR1", Some("M0"), par(3)),
            w(0, "CR1", Some("PCE"), par(4)),
            w(0, "CR1", Some("PS"), par(5)),
            w(0, "CR1", Some("TE"), yes()),
            w(0, "CR1", Some("RE"), yes()),
            w(0, "CR1", Some("UE"), yes()),
        ],
    );
    f.p("gpioa", "GPIO_V2", 0x4800_0000, |_| {});
    f.seq(
        "GPIO_V2",
        "mode_af",
        &["p", "bit", "af"],
        vec![w(0, "BSRR", None, par(2))],
    );
    let mut input = blinky();
    let pin = |bit| PwmPin {
        net: sym("n"),
        port: sym("gpioa"),
        bit,
        af: 7,
    };
    input.usart = vec![UsartIn {
        peripheral: sym("usart1"),
        brr: 1700,
        data_bits,
        parity,
        stop_bits,
        pins: vec![pin(2), pin(3)],
    }];
    quartzite_mid::rt::generate(&input, &f).expect("the runtime generates")
}

/// The stores startup makes, in order, to the registers of usart1.
fn usart_stores(out: &RtOut) -> Vec<(u64, u64)> {
    let units = build_units(out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Reset);
    let t = run(
        &build,
        &map,
        &mut mem,
        "reset",
        &mut ResetWorld { waits: 0 },
    );
    assert_eq!(t.end, TraceEnd::Idle, "{t:?}");
    stores(&t)
}

#[test]
fn a_serial_port_sets_its_divisor_and_frame_then_enables_before_its_pins_change_function() {
    use quartzite_front::UartParity::Even;
    let s = usart_stores(&usart_build(Even, 8, 2));
    let brr = s
        .iter()
        .position(|x| *x == (USART1 + 0x0C, 1700))
        .expect("brr");
    let cr1 = |s: &[(u64, u64)]| -> Vec<u64> {
        s.iter().filter(|x| x.0 == USART1).map(|x| x.1).collect()
    };
    let last = (0..s.len())
        .rfind(|&i| s[i].0 == USART1)
        .expect("cr1 is written");
    // Each read-modify-write reads all ones, so a store shows the one field it wrote going low.
    // 8 data bits and a parity bit are a 9-bit word: M1 low (0xefffffff), M0 stays high, PCE high,
    // PS low (0xfffffdff); TE, RE, UE then only set bits that are already high.
    assert_eq!(
        cr1(&s),
        [
            0xefff_ffff,
            0xffff_ffff,
            0xffff_ffff,
            0xffff_fdff,
            0xffff_ffff,
            0xffff_ffff,
            0xffff_ffff
        ]
    );
    let stop = s
        .iter()
        .position(|x| *x == (USART1 + 0x04, 0xffff_efff))
        .expect("two stop bits");
    let pins: Vec<usize> = (0..s.len()).filter(|&i| s[i] == (0x4800_0018, 7)).collect();
    assert_eq!(pins.len(), 2, "one write per pin: {s:x?}");
    assert!(brr < last && stop < last && last < pins[0], "{s:x?}");
}

#[test]
fn a_seven_bit_word_is_m1_and_an_odd_parity_frame_sets_ps() {
    use quartzite_front::UartParity::{None as No, Odd};
    let cr1 = |s: Vec<(u64, u64)>| -> Vec<u64> {
        s.iter().filter(|x| x.0 == USART1).map(|x| x.1).collect()
    };
    // 7 data bits and an odd parity bit are an 8-bit word: neither M bit; PCE and PS high.
    let odd = cr1(usart_stores(&usart_build(Odd, 7, 1)));
    assert_eq!(odd[..2], [0xefff_ffff, 0xffff_efff]);
    assert!(odd[2..].iter().all(|v| *v == 0xffff_ffff), "{odd:x?}");
    // 7 data bits without parity are a 7-bit word: M1 high, M0 low, PCE and PS low.
    let none = cr1(usart_stores(&usart_build(No, 7, 1)));
    assert_eq!(
        none[..4],
        [0xffff_ffff, 0xffff_efff, 0xffff_fbff, 0xffff_fdff]
    );
}

// ---- converter claims (5.1a rule 8) ----

const ADC1: u64 = 0x5000_0000;

/// Blinky with one converter claim, and the sequences such a claim calls.
fn adc_build() -> RtOut {
    adc_build_with(AdcArm::Triggered {
        start: vec![9, 1],
        at_timer: vec![(fref("tim1", "CR2", Some("MMS")), 2)],
    })
}

/// The same blinky with the converter armed as `arm` says.
fn adc_build_with(arm: AdcArm) -> RtOut {
    adc_build_in(arm, |_| {})
}

/// The same, with `edit` applied to the converter's input.
fn adc_build_in(arm: AdcArm, edit: impl FnOnce(&mut AdcIn)) -> RtOut {
    use Access::Rw;
    let mut f = g474();
    f.p("adc1", "ADC_V2", ADC1, |_| {});
    f.p("tim1", "TIM_ADV", TIM1, |_| {});
    f.reg(
        "ADC_V2",
        "CR",
        0x08,
        &[("ADEN", 0, 1, Rw), ("ADCAL", 31, 1, Rw)],
    );
    f.reg(
        "ADC_V2",
        "CFGR",
        0x0C,
        &[
            ("EXTSEL", 5, 5, Rw),
            ("EXTEN", 10, 2, Rw),
            ("CONT", 13, 1, Rw),
        ],
    );
    f.reg("ADC_V2", "SMPR1", 0x14, &[("SMP1", 3, 3, Rw)]);
    f.reg("TIM_ADV", "CR2", 0x04, &[("MMS", 4, 3, Rw)]);
    let one = |reg: &str, field: Option<&str>, v: SeqValue| vec![w(0, reg, field, v)];
    f.seq("ADC_V2", "bringup", &["a"], one("CR", Some("ADEN"), no()));
    f.seq(
        "ADC_V2",
        "calibrate",
        &["a"],
        one("CR", Some("ADCAL"), yes()),
    );
    f.seq(
        "ADC_V2",
        "start_triggered",
        &["a", "ext", "edge"],
        vec![
            w(0, "CFGR", Some("EXTSEL"), par(1)),
            w(0, "CFGR", Some("EXTEN"), par(2)),
        ],
    );
    f.seq(
        "ADC_V2",
        "start_continuous",
        &["a"],
        vec![
            w(0, "CFGR", Some("EXTEN"), int(0)),
            w(0, "CFGR", Some("CONT"), yes()),
        ],
    );
    f.reg(
        "ADC_V2",
        "SQR1",
        0x30,
        &[("L", 0, 4, Rw), ("SQ1", 6, 5, Rw), ("SQ2", 12, 5, Rw)],
    );
    let mut input = blinky();
    let mut adc = AdcIn {
        converter: sym("adc1"),
        sample: vec![(fref("adc1", "SMPR1", Some("SMP1")), 3)],
        sequence: Vec::new(),
        arm,
    };
    edit(&mut adc);
    input.adc = vec![adc];
    quartzite_mid::rt::generate(&input, &f).expect("the runtime generates")
}

#[test]
fn a_converter_take_is_brought_up_then_given_its_sample_time_and_route_then_armed() {
    let out = adc_build();
    let units = build_units(&out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Reset);
    let t = run(
        &build,
        &map,
        &mut mem,
        "reset",
        &mut ResetWorld { waits: 0 },
    );
    assert_eq!(t.end, TraceEnd::Idle, "{t:?}");
    let s = stores(&t);
    let at = |addr: u64| {
        s.iter()
            .position(|x| x.0 == addr)
            .unwrap_or_else(|| panic!("no store to {addr:#x}"))
    };
    // bring-up (ADEN), calibration (ADCAL, the same register), the sample time, the timer's
    // trigger output, then the route's selectors in one register.
    let cr = s.iter().position(|x| x.0 == ADC1 + 0x08).expect("bring-up");
    let order = [cr, at(ADC1 + 0x14), at(TIM1 + 0x04), at(ADC1 + 0x0C)];
    assert!(order.is_sorted(), "{order:?}");
    // The world reads ones: SMP1 (bits 3 to 5) holds code 3, MMS (bits 4 to 6) code 2.
    assert_eq!(s[order[1]].1 & 0x38, 3 << 3);
    assert_eq!(s[order[2]].1 & 0x70, 2 << 4);
    // EXTSEL 9 in bits 5 to 9, EXTEN 1 in bits 10 and 11.
    // (each field is its own store, and the world reads ones for the rest.)
    let route: Vec<u64> = s
        .iter()
        .filter(|x| x.0 == ADC1 + 0x0C)
        .map(|x| x.1)
        .collect();
    assert_eq!(route.len(), 2, "{route:?}");
    assert_eq!((route[0] >> 5) & 0x1f, 9);
    assert_eq!((route[1] >> 10) & 0x3, 1);
}

/// A free-running converter has no route: no timer output is written and no selector, and the
/// sequence that starts it sets the continuous mode (5.1a rule 8).
#[test]
fn a_continuous_converter_take_is_started_free_running_and_writes_no_route() {
    let out = adc_build_with(AdcArm::Continuous);
    let units = build_units(&out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Reset);
    let t = run(
        &build,
        &map,
        &mut mem,
        "reset",
        &mut ResetWorld { waits: 0 },
    );
    assert_eq!(t.end, TraceEnd::Idle, "{t:?}");
    let s = stores(&t);
    assert!(
        s.iter().all(|x| x.0 != TIM1 + 0x04),
        "no timer trigger output: {s:?}"
    );
    let cfgr: Vec<u64> = s
        .iter()
        .filter(|x| x.0 == ADC1 + 0x0C)
        .map(|x| x.1)
        .collect();
    assert_eq!(cfgr.len(), 2, "EXTEN, then CONT: {cfgr:?}");
    assert_eq!((cfgr[0] >> 10) & 0x3, 0, "no hardware trigger");
    assert_eq!((cfgr[1] >> 13) & 1, 1, "continuous");
    let smpr = s.iter().position(|x| x.0 == ADC1 + 0x14).expect("sample");
    let first_cfgr = s.iter().position(|x| x.0 == ADC1 + 0x0C).expect("start");
    assert!(smpr < first_cfgr, "the sample time before the start");
}

/// The channels a claim reads are the converter's regular sequence: its length less one, then the
/// channel of each place, all before the converter starts; each channel has its own sample-time
/// field (5.1a rule 8).
#[test]
fn a_converter_take_programs_its_channel_sequence_before_it_starts() {
    let out = adc_build_in(AdcArm::Continuous, |a| {
        a.sample = vec![(fref("adc1", "SMPR1", Some("SMP1")), 3)];
        a.sequence = vec![
            (fref("adc1", "SQR1", Some("SQ1")), 1),
            (fref("adc1", "SQR1", Some("SQ2")), 2),
            (fref("adc1", "SQR1", Some("L")), 1),
        ];
    });
    let units = build_units(&out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Reset);
    let t = run(
        &build,
        &map,
        &mut mem,
        "reset",
        &mut ResetWorld { waits: 0 },
    );
    let s = stores(&t);
    let sqr: Vec<usize> = s
        .iter()
        .enumerate()
        .filter(|(_, x)| x.0 == ADC1 + 0x30)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(sqr.len(), 3, "SQ1, SQ2 and L: {s:?}");
    let start = s.iter().position(|x| x.0 == ADC1 + 0x0C).expect("start");
    assert!(sqr.iter().all(|i| *i < start), "before the start: {s:?}");
}

// ---- event runs (quartzite 22.2, ticket ~4JFPNC2) ----

/// Blinky with `ctx.blink` released by the converter's end of sequence instead of the tick.
fn event_build() -> RtOut {
    use Access::W1c;
    let mut f = g474();
    f.p("adc1", "ADC_V2", ADC1, |_| {});
    f.reg("ADC_V2", "ISR", 0x00, &[("EOS", 3, 1, W1c)]);
    f.seq(
        "ADC_V2",
        "clear_eos",
        &["a"],
        vec![w(0, "ISR", Some("EOS"), yes())],
    );
    f.vectors.insert(
        sym("adc1_2"),
        VectorFact {
            source: sym("adc1_2"),
            word: 52,
            level: Some(fref("nvic", "IPR13", Some("PRI_52"))),
            enable: None,
            pend: None,
        },
    );
    let mut input = blinky();
    for c in &mut input.contexts {
        if c.kind == ContextKind::Tick {
            c.releases.clear();
        }
    }
    let mut eos = ctx("rt.adc1.eos", ContextKind::Event, Some(2), Some("adc1_2"));
    eos.releases = vec![Release {
        context: sym("ctx.blink"),
        every_ticks: 1,
    }];
    let at = input
        .contexts
        .iter()
        .position(|c| c.kind == ContextKind::Dispatch)
        .expect("a dispatch level");
    input.contexts.insert(at, eos);
    quartzite_mid::rt::generate(&input, &f).expect("the event runtime generates")
}

#[test]
fn an_event_entry_clears_its_flag_and_releases_the_task_to_its_dispatch_level() {
    let out = event_build();
    let names: Vec<&str> = out.levels.iter().map(|u| u.name.as_str()).collect();
    assert!(names.contains(&"rt.adc1.eos"), "{names:?}");
    let units = build_units(&out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Initialised);
    let blinks = |t: &LirTrace| stores(t).iter().filter(|x| x.0 == BSRR).count();
    // Ticks release nothing: the run is the event's.
    let mut world = ScriptWorld::new(Vec::new(), Vec::new());
    let t = run(&build, &map, &mut mem, "rt.tick.isr", &mut world);
    assert!(!stores(&t).contains(&(ICSR, PENDSVSET)), "{t:?}");
    for n in 1..=3 {
        let mut world = ScriptWorld::new(Vec::new(), Vec::new());
        let t = run(&build, &map, &mut mem, "rt.adc1.eos.isr", &mut world);
        assert_eq!(t.end, TraceEnd::Ret(None), "entry {n}: {t:?}");
        let s = stores(&t);
        assert!(
            s.contains(&(ADC1, 1 << 3)),
            "clear_eos writes ISR.EOS: {s:?}"
        );
        assert!(s.contains(&(ICSR, PENDSVSET)), "pends dispatch: {s:?}");
        let mut world = ScriptWorld::new(vec![0; 16], Vec::new());
        let t = run(&build, &map, &mut mem, "rt.dispatch.0.isr", &mut world);
        assert_eq!(blinks(&t), 1, "entry {n}: one release, one run");
    }
}

// ---- startup identity (quartzite 16.2) ----

fn with_identity() -> RtInput {
    let mut input = blinky();
    input.identity = Some(IdentityIn {
        revision: Some(RevisionIn {
            read: fref("dbgmcu", "IDCODE", Some("REV_ID")),
            accepted: vec![0x1000, 0x1001],
        }),
        strap: Some(StrapIn {
            pins: vec![(sym("gpioc"), 13), (sym("gpioc"), 14)],
            levels: vec![false, false],
            settle_s: r(1, 1_000_000),
        }),
    });
    input
}

fn early_of(input: &RtInput) -> RtOut {
    quartzite_mid::rt::generate(input, &g474()).expect("the runtime generates")
}

/// A world answering each load by address: IDCODE, GPIOC IDR, else ones.
struct Strapped {
    rev: u64,
    idr: u64,
}

impl InterpWorld for Strapped {
    fn load(&mut self, _space: &Symbol, addr: u64, _width: u8) -> Option<u64> {
        Some(match addr {
            0xE004_2000 => self.rev << 16,
            0x4800_0810 => self.idr,
            0x4002_2000 => 0xffff_fff4,
            _ => 0xffff_ffff,
        })
    }
    fn store(&mut self, _space: &Symbol, _addr: u64, _width: u8, _value: u64) {}
    fn foreign(&mut self, _sym: &Symbol, _args: &[LirValue]) -> Option<ForeignCall> {
        None
    }
    fn wait(&mut self) -> bool {
        false
    }
}

/// The units of an identity build: the real startup unit (no `init` steps), `rt.boot` and the rest.
fn identity_units(out: &RtOut) -> Vec<LirUnit> {
    let spec = quartzite_rt::StartupSpec {
        arch: out.plan.arch.clone(),
        space: out.plan.space.clone(),
        vectors: out.plan.vectors.clone(),
        early: out.plan.early.clone(),
        park: out.plan.park.clone(),
        init: Vec::new(),
        entry: out.plan.entry.clone(),
        idle: quartzite_rt::Idle::Wait,
    };
    let mut u = build_units(out);
    u[0] = quartzite_rt::startup_unit(&spec);
    u
}

/// A run of `entry` on the identity build against a part of revision `rev` and strap level `idr`.
fn identity_run(entry: &str, rev: u64, idr: u64) -> (TraceEnd, Vec<(u64, u64)>) {
    identity_run_of(&with_identity(), entry, rev, idr)
}

/// `identity_run` over `input`.
fn identity_run_of(
    input: &RtInput,
    entry: &str,
    rev: u64,
    idr: u64,
) -> (TraceEnd, Vec<(u64, u64)>) {
    let out = early_of(input);
    let units = identity_units(&out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Reset);
    let mut world = Strapped { rev, idr };
    let entry = sym(entry);
    let r = InterpRun {
        build: &build,
        entry: &entry,
        args: &[],
        map: &map,
        ram: RamMode::Initialised,
        step_limit: 20_000,
    };
    let t = interpret_in(&r, &mut mem, &mut world).expect("the run is well formed");
    let s = stores(&t);
    (t.end, s)
}

#[test]
fn a_matching_identity_returns_with_the_strap_pins_back_in_analog() {
    let (end, s) = identity_run("rt.boot.early", 0x1001, 0);
    assert!(matches!(end, TraceEnd::Ret(Some(_))), "{end:?}");
    let moder: Vec<u64> = s
        .iter()
        .filter(|x| x.0 == 0x4800_0800)
        .map(|x| x.1)
        .collect();
    assert_eq!(moder.len(), 4, "two pins to input, two back: {s:?}");
    assert_eq!(
        moder[2] & 0xf000_0000,
        0xf000_0000,
        "pc14 and pc13 analog again"
    );
}

#[test]
fn a_revision_outside_the_set_parks() {
    let (end, _) = identity_run("reset", 0x3000, 0);
    assert_eq!(end, TraceEnd::StepLimit, "the park loop never returns");
}

#[test]
fn a_wrong_strap_parks_after_the_pins_went_back_to_analog() {
    let (end, s) = identity_run("reset", 0x1000, 1 << 13);
    assert_eq!(end, TraceEnd::StepLimit, "the park loop never returns");
    let last = s.iter().rev().find(|x| x.0 == 0x4800_0800).unwrap();
    assert_eq!(
        last.1 & 0x3c00_0000,
        0x3c00_0000,
        "pins analog before the park: {s:?}"
    );
}

/// `revision_id: unreadable(..)` (N14-L465): no revision is read, so any revision value passes and
/// the strap alone decides.
#[test]
fn a_board_only_identity_reads_the_strap_and_no_revision() {
    let mut input = with_identity();
    input.identity.as_mut().expect("an identity").revision = None;
    let (end, _) = identity_run_of(&input, "rt.boot.early", 0x3000, 0);
    assert!(matches!(end, TraceEnd::Ret(Some(_))), "{end:?}");
    let (end, _) = identity_run_of(&input, "reset", 0x1000, 1 << 13);
    assert_eq!(end, TraceEnd::StepLimit, "a wrong strap parks");
}

#[test]
fn an_identity_with_no_solved_clock_cannot_count_the_settle() {
    let mut input = with_identity();
    input.clock = None;
    let e = quartzite_mid::rt::generate(&input, &g474()).unwrap_err();
    assert!(
        matches!(&e, quartzite_mid::MidFailure::Defect(quartzite_mid::MidDefect::Unsupported(s)) if s.contains("input_settle")),
        "{e:?}"
    );
}

#[test]
fn a_matching_identity_lets_reset_run_to_idle() {
    let (end, _) = identity_run("reset", 0x1000, 0);
    assert_eq!(end, TraceEnd::Idle);
}

const I2C1: u64 = 0x4000_5400;

/// Blinky with one I2C master on i2c1 and the sequence it calls (a fixture word; ticket ~CSTMY1B).
fn i2c_build(word: u32, anfoff: bool, dnf: u8) -> RtOut {
    use Access::Rw;
    use quartzite_mid::rt::I2cIn;
    let mut f = g474();
    f.p("i2c1", "I2C_V2", I2C1, |_| {});
    f.reg(
        "I2C_V2",
        "CR1",
        0x00,
        &[("PE", 0, 1, Rw), ("DNF", 8, 4, Rw), ("ANFOFF", 12, 1, Rw)],
    );
    f.whole("I2C_V2", "TIMINGR", 0x10, Rw);
    f.seq(
        "I2C_V2",
        "start_i2c",
        &["i", "timingr", "anfoff", "dnf"],
        vec![
            w(0, "CR1", Some("PE"), no()),
            w(0, "TIMINGR", None, par(1)),
            w(0, "CR1", Some("ANFOFF"), par(2)),
            w(0, "CR1", Some("DNF"), par(3)),
            w(0, "CR1", Some("PE"), yes()),
        ],
    );
    let mut input = blinky();
    input.i2c = vec![I2cIn {
        peripheral: sym("i2c1"),
        timingr: word,
        anfoff,
        dnf,
    }];
    quartzite_mid::rt::generate(&input, &f).expect("the runtime generates")
}

#[test]
fn an_i2c_master_writes_the_row_word_between_disable_and_enable() {
    let out = i2c_build(0x2000_0400, false, 0);
    let units = build_units(&out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Reset);
    let t = run(
        &build,
        &map,
        &mut mem,
        "reset",
        &mut ResetWorld { waits: 0 },
    );
    assert_eq!(t.end, TraceEnd::Idle, "{t:?}");
    let s = stores(&t);
    let timing: Vec<usize> = (0..s.len())
        .filter(|&i| s[i] == (I2C1 + 0x10, 0x2000_0400))
        .collect();
    assert_eq!(timing.len(), 1, "the word is written once: {s:x?}");
    let cr1: Vec<usize> = (0..s.len()).filter(|&i| s[i].0 == I2C1).collect();
    // PE low, ANFOFF, DNF, PE high: five stores to CR1 around the one TIMINGR store.
    assert_eq!(cr1.len(), 4, "{s:x?}");
    assert!(
        cr1[0] < timing[0] && timing[0] < cr1[1] && cr1[3] > timing[0],
        "{s:x?}"
    );
    // The first CR1 store clears PE (all ones read back, bit 0 low); the last sets it.
    assert_eq!(s[cr1[0]].1, 0xffff_fffe, "{s:x?}");
}

const SPI1: u64 = 0x4001_3000;

/// Blinky with one SPI master on spi1 and its two sequences (fixture rows; ticket ~AQ7RZCQ).
fn spi_build(div: u64) -> RtOut {
    use Access::Rw;
    use quartzite_mid::rt::SpiIn;
    let mut f = g474();
    f.p("spi1", "SPI_V2", SPI1, |_| {});
    f.reg(
        "SPI_V2",
        "CR1",
        0x00,
        &[("MSTR", 2, 1, Rw), ("BR", 3, 3, Rw), ("SPE", 6, 1, Rw)],
    );
    f.seq(
        "SPI_V2",
        "start_spi",
        &["s"],
        vec![
            w(0, "CR1", Some("SPE"), no()),
            w(0, "CR1", Some("MSTR"), yes()),
        ],
    );
    f.seq(
        "SPI_V2",
        "spi_cfg",
        &["s", "div"],
        vec![
            w(0, "CR1", Some("SPE"), no()),
            w(0, "CR1", Some("BR"), par(1)),
            w(0, "CR1", Some("SPE"), yes()),
        ],
    );
    let mut input = blinky();
    input.spi = vec![SpiIn {
        peripheral: sym("spi1"),
        div,
    }];
    quartzite_mid::rt::generate(&input, &f).expect("the runtime generates")
}

#[test]
fn a_spi_master_is_started_then_configured_with_the_divisor_field_and_enabled_last() {
    let out = spi_build(4);
    let units = build_units(&out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Reset);
    let t = run(
        &build,
        &map,
        &mut mem,
        "reset",
        &mut ResetWorld { waits: 0 },
    );
    assert_eq!(t.end, TraceEnd::Idle, "{t:?}");
    let s: Vec<u64> = stores(&t)
        .into_iter()
        .filter(|x| x.0 == SPI1)
        .map(|x| x.1)
        .collect();
    // SPE low, MSTR high, SPE low, BR = 4, SPE high: all ones read back, so the words are exact.
    assert_eq!(
        s,
        vec![
            0xffff_ffbf,
            0xffff_ffff,
            0xffff_ffbf,
            0xffff_ffe7,
            0xffff_ffff
        ],
        "{s:x?}"
    );
}

// ---- a write of one field keeps the flags beside it (quartzite 17.1, ticket ~SPC12QV) ----

/// The stores and the loads of one register, as `(stores, loads)`, from a reset run whose
/// `start_spi` writes `steps` on `spi1`, a block with flag registers (all ones read back).
fn flag_run(steps: Vec<RtStep>) -> (Vec<(u64, u64)>, Vec<u64>) {
    use Access::{Rw, W0c, W1c, Wo};
    use quartzite_mid::rt::SpiIn;
    let mut f = g474();
    f.p("spi1", "SPI_V2", SPI1, |_| {});
    f.reg(
        "SPI_V2",
        "CR1",
        0x00,
        &[("MSTR", 2, 1, Rw), ("BR", 3, 3, Rw), ("SPE", 6, 1, Rw)],
    );
    f.reg(
        "SPI_V2",
        "ISR",
        0x10,
        &[("EOS", 3, 1, W1c), ("JEOS", 6, 1, W1c)],
    );
    f.reg(
        "SPI_V2",
        "SR0",
        0x14,
        &[("UIF", 0, 1, W0c), ("CC1IF", 1, 1, W0c)],
    );
    f.reg(
        "SPI_V2",
        "SR1",
        0x18,
        &[("UIF", 0, 1, W0c), ("CC1IF", 1, 1, W1c)],
    );
    f.reg(
        "SPI_V2",
        "CC",
        0x1c,
        &[("EN", 0, 1, Rw), ("TIF", 1, 1, W1c), ("OVR", 2, 1, W0c)],
    );
    f.reg(
        "SPI_V2",
        "KR",
        0x20,
        &[("KEY", 0, 8, Wo), ("BUSY", 8, 1, W1c)],
    );
    f.seq("SPI_V2", "start_spi", &["s"], steps);
    f.seq("SPI_V2", "spi_cfg", &["s", "div"], Vec::new());
    let mut input = blinky();
    input.spi = vec![SpiIn {
        peripheral: sym("spi1"),
        div: 4,
    }];
    let out = quartzite_mid::rt::generate(&input, &f).expect("the runtime generates");
    let units = build_units(&out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Reset);
    let t = run(
        &build,
        &map,
        &mut mem,
        "reset",
        &mut ResetWorld { waits: 0 },
    );
    let loads = t
        .events
        .iter()
        .filter_map(|e| match e {
            TraceEvent::Access {
                store: false, addr, ..
            } => Some(*addr),
            _ => None,
        })
        .collect();
    (
        stores(&t)
            .into_iter()
            .filter(|x| (SPI1..SPI1 + 0x100).contains(&x.0))
            .collect(),
        loads,
    )
}

#[test]
fn a_w1c_flag_is_written_alone() {
    let (s, l) = flag_run(vec![w(0, "ISR", Some("JEOS"), yes())]);
    assert_eq!(s, vec![(SPI1 + 0x10, 0x40)], "{s:x?}");
    assert!(
        !l.contains(&(SPI1 + 0x10)),
        "a flag register is not read: {l:x?}"
    );
}

#[test]
fn a_w0c_flag_is_written_with_ones_everywhere_else() {
    let (s, _) = flag_run(vec![w(0, "SR0", Some("UIF"), no())]);
    assert_eq!(s, vec![(SPI1 + 0x14, 0xffff_fffe)], "{s:x?}");
}

#[test]
fn a_w1c_sibling_of_a_w0c_flag_is_written_zero() {
    let (s, _) = flag_run(vec![w(0, "SR1", Some("UIF"), no())]);
    assert_eq!(s, vec![(SPI1 + 0x18, 0xffff_fffc)], "{s:x?}");
}

#[test]
fn a_field_write_keeps_the_flags_beside_it() {
    // rw field beside flags: read back, its own bit set, w1c at 0, w0c at 1, reserved kept.
    let (s, l) = flag_run(vec![w(0, "CC", Some("EN"), yes())]);
    assert_eq!(s, vec![(SPI1 + 0x1c, 0xffff_fffd)], "{s:x?}");
    assert!(l.contains(&(SPI1 + 0x1c)), "the rw field is read: {l:x?}");
}

#[test]
fn a_register_with_a_wo_field_is_not_read_before_the_store() {
    let (s, l) = flag_run(vec![w(0, "KR", Some("KEY"), int(0x5a))]);
    assert_eq!(s, vec![(SPI1 + 0x20, 0x5a)], "{s:x?}");
    assert!(
        !l.contains(&(SPI1 + 0x20)),
        "a wo register is not read: {l:x?}"
    );
}

// ---- clock gates (17.1, 20.0) ----

#[test]
fn a_gate_is_read_back_before_the_block_is_used() {
    // The gate registers of the fixture: RCC AHB1ENR, AHB2ENR, APB1ENR1.
    let gates = [0x4002_1048_u64, 0x4002_104C, 0x4002_1058];
    let out = generate();
    let units = build_units(&out);
    let map = address_map(&units);
    let build = verify_all(&units, &[]).expect("the build verifies");
    let mut mem = LirMemory::new(&build, &map, RamMode::Reset);
    let t = run(
        &build,
        &map,
        &mut mem,
        "reset",
        &mut ResetWorld { waits: 0 },
    );
    assert_eq!(t.end, TraceEnd::Idle, "{t:?}");
    let acc: Vec<(bool, u64)> = t
        .events
        .iter()
        .filter_map(|e| match e {
            TraceEvent::Access { store, addr, .. } => Some((*store, *addr)),
            _ => None,
        })
        .collect();
    let mut seen = 0;
    for (i, (store, addr)) in acc.iter().enumerate() {
        if *store && gates.contains(addr) {
            seen += 1;
            assert_eq!(
                acc.get(i + 1),
                Some(&(false, *addr)),
                "the store of the gate at {addr:#x} is followed by its read back: {acc:x?}"
            );
        }
    }
    assert!(seen >= 2, "the build sets gates: {acc:x?}");
}
