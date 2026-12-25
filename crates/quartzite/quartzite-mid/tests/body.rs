//! Rows 90 and 91 of the slice 2 plan (plan section 7 M): a task body to
//! `LIR@1` (quartzite 29.5.5 `ctx.<name>`; 29.5.1 LI9, LV7). Package WP-M2.
//!
//! The facts are stated as values, as the G474 fixture set writes them
//! (`conformance/quartzite/_fixtures/g4/gpio_v2.qzp`, `stm32g474.qzf`: GPIOA at `0x4800_0000`, BSRR
//! at `0x18`, `set` is `p.BSRR = 1 << bit`, `clear` is `p.BSRR = 1 << (bit + 16)`), and the task is
//! Blinky's `blink` with the spans of `examples/blinky/blinky/blinky.qz` line 20. The fact compiler
//! and the item readers are other packages' (WP-F0, WP-F2).

use std::collections::BTreeMap;

use quartzite_front::{
    Access, Expr, Param, ParamTy, PeripheralFact, PinFact, PinRole, RegisterFact, SeqStep,
    SeqTarget, SeqValue, SequenceFact, State, Stmt, Task, Ty,
};
use quartzite_lir::{
    AccessClass, AddressMap, Extent, InterpRun, LirMemory, LirUnit, RamMode, ScriptWorld, SpanPos,
    Symbol, TraceEnd, TraceEvent, interpret_in, parse_unit, print_unit, verify_all,
};
use quartzite_mid::body::{
    BodyInput, OutputOps, PinWrite, PwmBind, body_symbol, entry_symbol, output_ops_from,
    state_symbol, task_unit,
};
use quartzite_mid::{MidDefect, MidFailure};
use regolith_diag::Span;

const PATH: &str = "examples/blinky/blinky/blinky.qz";

fn sym(s: &str) -> Symbol {
    Symbol::new(s)
}

fn span(col: u32, end_col: u32) -> Span {
    Span {
        file: PATH.to_owned(),
        line: 20,
        col,
        end_line: 20,
        end_col,
    }
}

/// `task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }`
fn blink() -> Task {
    Task {
        name: sym("blink"),
        params: vec![Param {
            name: sym("led"),
            ty: ParamTy::Output,
            span: span(12, 23),
        }],
        aggregates: Vec::new(),
        states: vec![State {
            name: sym("on"),
            ty: Ty::Bool,
            init: 0,
            span: span(27, 50),
        }],
        locals: Vec::new(),
        body: vec![
            Stmt::Assign {
                state: 0,
                value: Expr::Not(Box::new(Expr::State(0))),
                span: span(51, 63),
            },
            Stmt::PinSet {
                param: 0,
                value: Expr::State(0),
                span: span(64, 75),
            },
        ],
        span: span(1, 78),
    }
}

fn pin_seq(name: &str, value: SeqValue) -> SequenceFact {
    SequenceFact {
        block: sym("GPIO_V2"),
        name: sym(name),
        params: vec![sym("p"), sym("bit")],
        settle: None,
        steps: vec![SeqStep::Write {
            target: SeqTarget {
                param: 0,
                reg: sym("BSRR"),
                field: None,
            },
            value,
        }],
    }
}

fn shl(a: SeqValue, b: SeqValue) -> SeqValue {
    SeqValue::Shl(Box::new(a), Box::new(b))
}

/// The `led` net of `sensor_board` rev b on the G474 fixture facts, through `output_ops_from`.
fn led_ops(active_high: bool) -> OutputOps {
    let pin = PinFact {
        net: sym("led"),
        pin: sym("pa5"),
        port: sym("gpioa"),
        bit: 5,
        role: PinRole::GpioOut,
        active_high,
        safe_high: Some(false),
    };
    let port = PeripheralFact {
        name: sym("gpioa"),
        block: sym("GPIO_V2"),
        space: sym("data"),
        base: 0x4800_0000,
        extent: (0x4800_0000, 0x4800_001c),
        time_source: Vec::new(),
        vector: None,
        vectors: Vec::new(),
        pwm: Vec::new(),
        gate: None,
        kernel: None,
        start: None,
    };
    let set = pin_seq("set", shl(SeqValue::Int(1), SeqValue::Param(1)));
    let clear = pin_seq(
        "clear",
        shl(
            SeqValue::Int(1),
            SeqValue::Add(Box::new(SeqValue::Param(1)), Box::new(SeqValue::Int(16))),
        ),
    );
    let regs = [RegisterFact {
        block: sym("GPIO_V2"),
        name: sym("BSRR"),
        offset: 0x18,
        bits: 32,
        access: Some(Access::Wo),
        fields: Vec::new(),
        reset: None,
    }];
    output_ops_from(&pin, &port, &set, &clear, &regs).expect("the fixture's pin sequences lower")
}

fn blink_unit(outputs: &[OutputOps]) -> Result<LirUnit, MidFailure> {
    let unit = sym("ctx.blink");
    let task = blink();
    let space = sym("data");
    task_unit(&BodyInput {
        unit: &unit,
        task: &task,
        outputs,
        pwms: &[],
        sensors: &[],
        fns: &[],
        counts: &[],
        latest_binds: &[],
        consts: &[],
        space: (&space, 32),
        period_s: None,
    })
}

fn map() -> AddressMap {
    let u = sym("ctx.blink");
    let mut symbols = BTreeMap::new();
    symbols.insert(entry_symbol(&u), 0x0800_0101);
    symbols.insert(body_symbol(&u), 0x0800_0201);
    symbols.insert(state_symbol(&u, &sym("on")), 0x2000_0000);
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

/// The `mmio1` stores of one entry run of `@ctx.blink.entry`, which must end `ret`.
fn entry_stores(
    build: &quartzite_lir::VerifiedBuild<'_>,
    map: &AddressMap,
    mem: &mut LirMemory,
) -> Vec<(u64, u8, u64)> {
    let entry = entry_symbol(&sym("ctx.blink"));
    let run = InterpRun {
        build,
        entry: &entry,
        args: &[],
        map,
        ram: RamMode::Initialised,
        step_limit: 1000,
    };
    let mut world = ScriptWorld::new(Vec::new(), Vec::new());
    let t = interpret_in(&run, mem, &mut world).expect("the entry run runs");
    assert_eq!(t.end, TraceEnd::Ret(None), "trace: {t:?}");
    t.events
        .iter()
        .map(|e| match e {
            TraceEvent::Access {
                class: AccessClass::Mmio1,
                store: true,
                space,
                addr,
                width,
                value,
                ..
            } if space.as_str() == "data" => (*addr, *width, *value),
            other => panic!("an event other than an mmio1 store: {other:?}"),
        })
        .collect()
}

#[test]
fn two_releases_of_blink_store_on_then_off() {
    let units = [blink_unit(&[led_ops(true)]).expect("blink lowers")];
    let build = verify_all(&units, &[]).unwrap_or_else(|r| panic!("refused: {r:?}"));
    let map = map();
    let mut mem = LirMemory::new(&build, &map, RamMode::Initialised);
    // `on` starts false: the first release sets it and drives the pin on (BSRR = 1 << 5), the second
    // clears it and drives the pin off (BSRR = 1 << 21). The state is kept in memory between runs.
    assert_eq!(
        entry_stores(&build, &map, &mut mem),
        [(0x4800_0018, 32, 0x20)]
    );
    assert_eq!(
        entry_stores(&build, &map, &mut mem),
        [(0x4800_0018, 32, 0x20_0000)]
    );
    assert_eq!(
        entry_stores(&build, &map, &mut mem),
        [(0x4800_0018, 32, 0x20)]
    );

    // An `active_low` member swaps the two operations: on is the clear write.
    let low = [blink_unit(&[led_ops(false)]).expect("blink lowers")];
    let build = verify_all(&low, &[]).unwrap_or_else(|r| panic!("refused: {r:?}"));
    let mut mem = LirMemory::new(&build, &map, RamMode::Initialised);
    assert_eq!(
        entry_stores(&build, &map, &mut mem),
        [(0x4800_0018, 32, 0x20_0000)]
    );
    assert_eq!(
        entry_stores(&build, &map, &mut mem),
        [(0x4800_0018, 32, 0x20)]
    );
}

#[test]
fn every_body_instruction_has_a_source_span() {
    let u = blink_unit(&[led_ops(true)]).expect("blink lowers");
    assert_eq!(u.name.as_str(), "ctx.blink");
    assert_eq!(u.context.as_str(), "ctx.blink");
    let names: Vec<&str> = u.fns.iter().map(|f| f.sym.as_str()).collect();
    assert_eq!(names, ["ctx.blink.entry", "ctx.blink.body"]);
    assert_eq!(u.data.len(), 1);
    assert_eq!(u.data[0].sym.as_str(), "ctx.blink.state.on");

    // LV7 (and the rest of the per-unit rules) by the verifier, LV10 by a round trip of the text.
    assert!(
        quartzite_lir::verify_unit(&u).is_empty(),
        "{:?}",
        quartzite_lir::verify_unit(&u)
    );
    assert_eq!(parse_unit(&print_unit(&u)).expect("the text parses"), u);

    let body = &u.fns[1];
    let lines: usize = body.blocks.iter().map(|b| b.instrs.len() + 1).sum();
    let rows: Vec<_> = u.spans.iter().filter(|r| r.func == body.sym).collect();
    assert_eq!(rows.len(), lines, "one span row per body line");
    // Each row of the body is a position in the source on line 20: the statements' columns, then the
    // task item for the `ret`; none is `generated`.
    let cols: Vec<u32> = rows
        .iter()
        .map(|r| match &r.pos {
            SpanPos::Source { path, line, col } => {
                assert_eq!((path.as_str(), *line), (PATH, 20));
                *col
            }
            SpanPos::Generated(s) => panic!("a generated span in the body: {s}"),
        })
        .collect();
    assert_eq!(cols.last(), Some(&1));
    assert!(cols.contains(&51) && cols.contains(&64), "{cols:?}");
    let first_set = cols.iter().position(|c| *c == 64).expect("led.set");
    assert!(cols[..first_set].iter().all(|c| *c == 51), "{cols:?}");
    // The entry is generated.
    assert!(
        u.spans
            .iter()
            .filter(|r| r.func.as_str() == "ctx.blink.entry")
            .all(|r| matches!(r.pos, SpanPos::Generated(_)))
    );
}

#[test]
fn a_pin_outside_the_state_space_is_unsupported() {
    let mut o = led_ops(true);
    o.space = sym("io");
    match blink_unit(&[o]) {
        Err(MidFailure::Defect(MidDefect::Unsupported(m))) => assert!(m.contains("led"), "{m}"),
        other => panic!("{other:?}"),
    }
}

/// `task chop(brake: Pwm) { brake.duty(100%) commit at tim1.update; }` on a centre-aligned take of
/// reload 4250 whose channel 4 compare register is at `0x4001_2c40`: one whole-register store of
/// 4251 (100% is one past the reload, rule 6), and `0%` stores 0 (D15, N14-Q293).
#[test]
fn a_committed_literal_duty_is_one_whole_register_store_of_the_compare() {
    use quartzite_front::{PwmTake, Rich};
    use regolith_num::Exact;
    let take = PwmTake {
        timer: sym("tim1"),
        center: true,
        repeat: 1,
        brk: true,
        psc: 0,
        arr: 4250,
        rcr: 1,
        hz: Exact::from_int(20_000),
    };
    let task = |duty: Exact| Task {
        name: sym("chop"),
        params: vec![Param {
            name: sym("brake"),
            ty: ParamTy::Pwm,
            span: span(12, 23),
        }],
        aggregates: Vec::new(),
        states: Vec::new(),
        locals: Vec::new(),
        body: vec![Stmt::Duty {
            param: 0,
            value: Rich::Ratio(duty),
            timer: sym("tim1"),
            event: sym("update"),
            at: span(40, 50),
            span: span(51, 63),
        }],
        span: span(1, 78),
    };
    let space = sym("data");
    let bind = PwmBind {
        param: 0,
        take,
        writes: vec![PinWrite {
            addr: 0x4001_2c40,
            value: 0,
            bits: 32,
        }],
        space: space.clone(),
        max: None,
    };
    for (duty, want) in [(Exact::one(), 4251), (Exact::zero(), 0)] {
        let unit = sym("ctx.blink");
        let t = task(duty);
        let u = task_unit(&BodyInput {
            unit: &unit,
            task: &t,
            outputs: &[],
            pwms: std::slice::from_ref(&bind),
            sensors: &[],
            fns: &[],
            counts: &[],
            latest_binds: &[],
            consts: &[],
            space: (&space, 32),
            period_s: None,
        })
        .expect("a literal duty lowers");
        let units = [u];
        let build = verify_all(&units, &[]).unwrap_or_else(|r| panic!("refused: {r:?}"));
        let map = map();
        let mut mem = LirMemory::new(&build, &map, RamMode::Initialised);
        assert_eq!(
            entry_stores(&build, &map, &mut mem),
            [(0x4001_2c40, 32, want)]
        );
    }
}

/// `task regen(vbus: Sensor<auto>, brake: Pwm)` of the ESC: read the bus, brake above 31.2 V
/// (`.hi`), release below 30.5 V (`.lo`). The chain is `q = 0.01 * counts` with an offset bound of
/// 0.1 and no other term, so `hi(c) = c/100 + 0.1` and `lo(c) = c/100 - 0.1`: `hi > 31.2` first
/// holds at 3111 counts and `lo < 30.5` stops holding at 3060 (D12, N14-Q290, N14-C155).
mod sensor {
    use super::*;
    use quartzite_front::{PwmTake, Rich, RichTy};
    use quartzite_mid::body::{Affine, SensorBind};
    use regolith_num::Exact;

    fn dec(s: &str) -> Exact {
        Exact::from_decimal(s).expect("a decimal")
    }

    pub fn field(of: &str, name: &str) -> Rich {
        Rich::Field {
            of: Box::new(Rich::Bound(sym(of))),
            name: sym(name),
        }
    }

    pub fn cmp(op: &str, l: Rich, r: Rich) -> Rich {
        Rich::Cmp {
            op: sym(op),
            l: Box::new(l),
            r: Box::new(r),
        }
    }

    pub fn volts(v: &str) -> Rich {
        Rich::Quantity {
            value: dec(v),
            unit: sym("V"),
        }
    }

    fn duty(ratio: Exact, col: u32) -> Stmt {
        Stmt::Duty {
            param: 1,
            value: Rich::Ratio(ratio),
            timer: sym("tim1"),
            event: sym("update"),
            at: span(col, col + 5),
            span: span(col, col + 10),
        }
    }

    pub fn regen(cond_hi: Rich, cond_lo: Rich) -> Task {
        let params = vec![
            Param {
                name: sym("vbus"),
                ty: ParamTy::Sensor(sym("auto")),
                span: span(12, 23),
            },
            Param {
                name: sym("brake"),
                ty: ParamTy::Pwm,
                span: span(25, 35),
            },
        ];
        let release = Stmt::Branch {
            cond: cond_lo,
            then: vec![duty(Exact::zero(), 80)],
            els: Vec::new(),
            span: span(70, 90),
        };
        Task {
            name: sym("regen"),
            params,
            aggregates: Vec::new(),
            states: Vec::new(),
            locals: Vec::new(),
            body: vec![
                Stmt::Bind {
                    name: sym("v"),
                    ty: RichTy::Value,
                    value: Rich::OrReturn(Box::new(Rich::Read { param: 0 })),
                    span: span(40, 60),
                },
                Stmt::Branch {
                    cond: cond_hi,
                    then: vec![duty(Exact::one(), 50)],
                    els: vec![release],
                    span: span(61, 100),
                },
            ],
            span: span(1, 120),
        }
    }

    pub fn bind(unit: &str, shift: u8, width: u8) -> SensorBind {
        SensorBind {
            param: 0,
            chain: sym("v_bus"),
            unit: sym(unit),
            space: sym("data"),
            addr: 0x5000_0140,
            reg_bits: 32,
            shift,
            width,
            counts: 12,
            value: Affine {
                a: Exact::zero(),
                b: dec("0.01"),
            },
            bound: Affine {
                a: dec("0.1"),
                b: Exact::zero(),
            },
        }
    }

    pub fn pwm() -> PwmBind {
        PwmBind {
            param: 1,
            take: PwmTake {
                timer: sym("tim1"),
                center: true,
                repeat: 1,
                brk: true,
                psc: 0,
                arr: 4250,
                rcr: 1,
                hz: Exact::from_int(20_000),
            },
            writes: vec![PinWrite {
                addr: 0x4001_2c40,
                value: 0,
                bits: 32,
            }],
            space: sym("data"),
            max: None,
        }
    }

    /// The duty stores of one release whose result register reads `reg`.
    pub fn run(task: &Task, sensors: &[SensorBind], reg: u64) -> Result<Vec<u64>, MidFailure> {
        run_with(task, sensors, reg, &[])
    }

    /// `a const` quantity `name` of `value` volts.
    pub fn volt_const(name: &str, value: &str) -> quartzite_front::ConstItem {
        quartzite_front::ConstItem {
            name: sym(name),
            ty: None,
            value: Some(quartzite_front::ConstVal::Quantity {
                value: dec(value),
                unit: sym("V"),
            }),
            span: span(1, 20),
        }
    }

    /// Read the bus; `if <cond> { return; }`; then write the full duty.
    pub fn early(cond: Rich) -> Task {
        let mut t = regen(volts("0"), volts("0"));
        t.body = vec![
            t.body[0].clone(),
            Stmt::Branch {
                cond,
                then: vec![Stmt::Return { span: span(55, 62) }],
                els: Vec::new(),
                span: span(61, 100),
            },
            duty(Exact::one(), 110),
        ];
        t
    }

    /// As [`run`], with the program's `const` items.
    pub fn run_with(
        task: &Task,
        sensors: &[SensorBind],
        reg: u64,
        consts: &[quartzite_front::ConstItem],
    ) -> Result<Vec<u64>, MidFailure> {
        let unit = sym("ctx.regen");
        let space = sym("data");
        let u = task_unit(&BodyInput {
            unit: &unit,
            task,
            outputs: &[],
            pwms: &[pwm()],
            sensors,
            fns: &[],
            counts: &[],
            latest_binds: &[],
            consts,
            space: (&space, 32),
            period_s: None,
        })?;
        let units = [u];
        let build = verify_all(&units, &[]).unwrap_or_else(|r| panic!("refused: {r:?}"));
        let mut symbols = BTreeMap::new();
        symbols.insert(entry_symbol(&unit), 0x0800_0101);
        symbols.insert(body_symbol(&unit), 0x0800_0201);
        let map = AddressMap {
            symbols,
            stack: Extent {
                lo: 0x2000_7000,
                hi: 0x2000_8000,
                load: None,
            },
            extents: BTreeMap::new(),
        };
        let mut mem = LirMemory::new(&build, &map, RamMode::Initialised);
        let entry = entry_symbol(&unit);
        let r = InterpRun {
            build: &build,
            entry: &entry,
            args: &[],
            map: &map,
            ram: RamMode::Initialised,
            step_limit: 1000,
        };
        let mut world = ScriptWorld::new(vec![reg], Vec::new());
        let t = interpret_in(&r, &mut mem, &mut world).expect("the entry run runs");
        assert_eq!(t.end, TraceEnd::Ret(None), "trace: {t:?}");
        Ok(t.events
            .iter()
            .filter_map(|e| match e {
                TraceEvent::Access {
                    class: AccessClass::Mmio1,
                    store: true,
                    value,
                    ..
                } => Some(*value),
                _ => None,
            })
            .collect())
    }
}

#[test]
fn a_bound_comparison_of_hi_and_lo_lowers_to_counts_against_a_rounded_threshold() {
    use sensor::{bind, cmp, field, regen, run, volts};
    let task = regen(
        cmp(">", field("v", "hi"), volts("31.2")),
        cmp("<", field("v", "lo"), volts("30.5")),
    );
    let b = [bind("V", 0, 12)];
    // between the two thresholds nothing is written; at each threshold the duty is.
    for (counts, want) in [
        (3110, vec![]),
        (3060, vec![]),
        (3111, vec![4251]),
        (4095, vec![4251]),
        (3059, vec![0]),
        (0, vec![0]),
    ] {
        assert_eq!(run(&task, &b, counts).expect("lowers"), want, "{counts}");
    }
}

#[test]
fn the_counts_are_the_field_of_the_result_register() {
    use sensor::{bind, cmp, field, regen, run, volts};
    let task = regen(
        cmp(">", field("v", "hi"), volts("31.2")),
        cmp("<", field("v", "lo"), volts("30.5")),
    );
    // a left-aligned 12-bit field at bit 4 of a 32-bit register; the other bits are noise.
    let b = [bind("V", 4, 12)];
    let reg = |c: u64| (c << 4) | 0xf | (0xabcd << 16);
    assert_eq!(run(&task, &b, reg(3111)).expect("lowers"), [4251]);
    assert_eq!(run(&task, &b, reg(3059)).expect("lowers"), [0]);
    assert_eq!(
        run(&task, &b, reg(3100)).expect("lowers"),
        Vec::<u64>::new()
    );
}

#[test]
fn a_quantity_on_the_left_swaps_the_comparison() {
    use sensor::{bind, cmp, field, regen, run, volts};
    let task = regen(
        cmp("<", volts("31.2"), field("v", "hi")),
        cmp(">", volts("30.5"), field("v", "lo")),
    );
    let b = [bind("V", 0, 12)];
    assert_eq!(run(&task, &b, 3111).expect("lowers"), [4251]);
    assert_eq!(run(&task, &b, 3059).expect("lowers"), [0]);
}

#[test]
fn a_threshold_beyond_the_counts_is_a_constant_condition() {
    use sensor::{bind, cmp, field, regen, run, volts};
    // 4095 counts read 41.05 V at most: `hi > 99 V` never holds; `lo < 99 V` always does.
    let task = regen(
        cmp(">", field("v", "hi"), volts("99")),
        cmp("<", field("v", "lo"), volts("99")),
    );
    let b = [bind("V", 0, 12)];
    assert_eq!(run(&task, &b, 2000).expect("lowers"), [0]);
}

#[test]
fn an_equality_on_a_bound_is_refused_by_name() {
    use sensor::{bind, cmp, field, regen, run, volts};
    let task = regen(
        cmp("==", field("v", "hi"), volts("31.2")),
        cmp("<", field("v", "lo"), volts("30.5")),
    );
    let b = [bind("V", 0, 12)];
    let Err(MidFailure::Defect(MidDefect::Unsupported(what))) = run(&task, &b, 0) else {
        panic!("an equality on a bound must be refused");
    };
    assert!(what.contains("`==`"), "{what}");
}

#[test]
fn a_comparison_in_another_unit_is_refused_by_name() {
    use sensor::{bind, cmp, field, regen, run, volts};
    let task = regen(
        cmp(">", field("v", "hi"), volts("31.2")),
        cmp("<", field("v", "lo"), volts("30.5")),
    );
    let b = [bind("A", 0, 12)];
    let Err(MidFailure::Defect(MidDefect::Unsupported(what))) = run(&task, &b, 0) else {
        panic!("a unit mismatch must be refused");
    };
    assert!(what.contains('A') && what.contains('V'), "{what}");
}

/// `let theta = enc.read().wind(pole_pairs);` of the ESC `current`: the encoder count of a 16-bit
/// timer of 4096 counts per revolution, wound 7 times, is `(cnt * 16 * 7) mod 2^16`: one load of
/// `CNT`, one multiply by 112 and one mask to 16 bits (B14.4, 12.1).
mod count {
    use super::*;
    use quartzite_front::{ConstItem, ConstVal, Rich, RichTy};
    use quartzite_mid::body::CountBind;

    fn task(by: &str) -> Task {
        Task {
            name: sym("current"),
            params: vec![Param {
                name: sym("enc"),
                ty: ParamTy::Sensor(sym("auto")),
                span: span(12, 30),
            }],
            aggregates: Vec::new(),
            states: Vec::new(),
            locals: Vec::new(),
            body: vec![Stmt::Bind {
                name: sym("theta"),
                ty: RichTy::Value,
                value: Rich::Wind {
                    of: Box::new(Rich::Read { param: 0 }),
                    by: sym(by),
                },
                span: span(40, 60),
            }],
            span: span(1, 78),
        }
    }

    fn consts(k: i64) -> Vec<ConstItem> {
        vec![ConstItem {
            name: sym("pole_pairs"),
            ty: None,
            value: Some(ConstVal::Int(k)),
            span: span(1, 20),
        }]
    }

    fn bind(per_rev: u32, width: u8) -> CountBind {
        CountBind {
            param: 0,
            timer: sym("tim3"),
            space: sym("data"),
            addr: 0x4000_0424,
            reg_bits: 32,
            width,
            per_rev,
        }
    }

    fn lower(by: &str, k: i64, c: &CountBind) -> Result<LirUnit, MidFailure> {
        let unit = sym("ctx.current");
        let space = sym("data");
        let t = task(by);
        task_unit(&BodyInput {
            unit: &unit,
            task: &t,
            outputs: &[],
            pwms: &[],
            sensors: &[],
            fns: &[],
            counts: std::slice::from_ref(c),
            latest_binds: &[],
            consts: &consts(k),
            space: (&space, 32),
            period_s: None,
        })
    }

    #[test]
    fn a_wound_encoder_angle_is_one_load_one_exact_multiply_and_a_mask() {
        let u = lower("pole_pairs", 7, &bind(4096, 16)).expect("an exact angle lowers");
        if let Err(r) = verify_all(std::slice::from_ref(&u), &[]) {
            panic!("refused: {r:?}");
        }
        let text = String::from_utf8(print_unit(&u)).expect("text");
        for want in ["iconst 112", "iconst 65535", "iconst 1073742884"] {
            assert!(text.contains(want), "{want}: {text}");
        }
    }

    #[test]
    fn an_angle_that_is_not_exact_or_a_cover_too_large_is_refused_by_name() {
        for (per_rev, k, words) in [(1000, 7, "do not divide 2^16"), (2, 7, "above 2^15")] {
            let Err(MidFailure::Defect(MidDefect::Unsupported(w))) =
                lower("pole_pairs", k, &bind(per_rev, 16))
            else {
                panic!("{per_rev} counts must be refused");
            };
            assert!(w.contains("`theta`") && w.contains(words), "{w}");
        }
        let Err(MidFailure::Defect(MidDefect::Unsupported(w))) =
            lower("missing", 7, &bind(4096, 16))
        else {
            panic!("an unknown const must be refused");
        };
        assert!(w.contains("`missing`"), "{w}");
    }
}

/// `let rf = r.get() orelse return;` of the ESC `current`: a `Latest<DqRef>` view of a 4-byte
/// `shared` object is one address of `@rt.shared.refs` and one volatile-class load of it, with
/// no lock and no masked region (21.1, N14-L454).
mod latest {
    use super::*;
    use quartzite_front::{Rich, RichTy};
    use quartzite_mid::body::LatestBind;

    fn task(param: u32) -> Task {
        Task {
            name: sym("current"),
            params: vec![Param {
                name: sym("r"),
                ty: ParamTy::Latest(sym("DqRef")),
                span: span(12, 30),
            }],
            aggregates: Vec::new(),
            states: Vec::new(),
            locals: Vec::new(),
            body: vec![Stmt::Bind {
                name: sym("rf"),
                ty: RichTy::Value,
                value: Rich::OrReturn(Box::new(Rich::Get { param })),
                span: span(40, 60),
            }],
            span: span(1, 78),
        }
    }

    fn bind(bytes: u64) -> LatestBind {
        LatestBind {
            param: 0,
            object: sym("refs"),
            sym: sym("@rt.shared.refs"),
            bytes,
            fields: Vec::new(),
            preempted: false,
            raise: quartzite_mid::body::Raise::Unneeded,
            cost: quartzite_mid::body::Cost::none(),
        }
    }

    fn lower(param: u32, b: &[LatestBind]) -> Result<LirUnit, MidFailure> {
        let unit = sym("ctx.current");
        let space = sym("data");
        task_unit(&BodyInput {
            unit: &unit,
            task: &task(param),
            outputs: &[],
            pwms: &[],
            sensors: &[],
            fns: &[],
            counts: &[],
            latest_binds: b,
            consts: &[],
            space: (&space, 32),
            period_s: None,
        })
    }

    #[test]
    fn a_latest_get_is_one_address_and_one_volatile_load_of_the_shared_object() {
        let u = lower(0, &[bind(4)]).expect("a bound view lowers");
        let text = String::from_utf8(print_unit(&u)).expect("text");
        assert!(text.contains("@rt.shared.refs"), "{text}");
        assert_eq!(text.matches("load").count(), 1, "{text}");
        assert!(text.contains("volatile"), "{text}");
    }

    #[test]
    fn a_view_bound_to_no_object_or_an_odd_width_is_refused_by_name() {
        for (b, words) in [
            (vec![], "bound to no `shared` object"),
            (vec![bind(3)], "not 1, 2 or 4"),
        ] {
            let Err(MidFailure::Defect(MidDefect::Unsupported(w))) = lower(0, &b) else {
                panic!("{words} must be refused");
            };
            assert!(w.contains("`rf`") && w.contains(words), "{w}");
        }
    }
}

mod shared_write {
    use super::*;
    use quartzite_front::BinOp;
    use quartzite_mid::body::{Cost, Estimate, LatestBind, LockRegion, Raise, task_unit_regions};
    use regolith_num::Exact;

    fn task() -> Task {
        Task {
            name: sym("tally"),
            params: vec![Param {
                name: sym("n"),
                ty: ParamTy::Shared(sym("u8")),
                span: span(12, 30),
            }],
            aggregates: Vec::new(),
            states: Vec::new(),
            locals: Vec::new(),
            body: vec![Stmt::SharedWrite {
                param: 0,
                value: Expr::Const(7),
                span: span(40, 60),
            }],
            span: span(1, 78),
        }
    }

    fn lower(bytes: u64, bound: bool) -> Result<LirUnit, MidFailure> {
        let b = LatestBind {
            param: 0,
            object: sym("ntasks"),
            sym: sym("@rt.shared.ntasks"),
            bytes,
            fields: Vec::new(),
            preempted: false,
            raise: Raise::Unneeded,
            cost: Cost::none(),
        };
        let binds = if bound { vec![b] } else { Vec::new() };
        let (unit, space) = (sym("ctx.tally"), sym("data"));
        task_unit(&BodyInput {
            unit: &unit,
            task: &task(),
            outputs: &[],
            pwms: &[],
            sensors: &[],
            fns: &[],
            counts: &[],
            latest_binds: &binds,
            consts: &[],
            space: (&space, 32),
            period_s: None,
        })
    }

    #[test]
    fn a_write_is_one_address_a_trunc_and_one_volatile_store() {
        let u = lower(1, true).expect("a bound write lowers");
        let text = String::from_utf8(print_unit(&u)).expect("text");
        assert!(text.contains("@rt.shared.ntasks"), "{text}");
        assert_eq!(text.matches("store").count(), 1, "{text}");
        assert!(
            text.contains("volatile") && text.contains("trunc"),
            "{text}"
        );
        assert!(!text.contains("load"), "{text}");
    }

    #[test]
    fn a_word_wide_write_needs_no_trunc() {
        let u = lower(4, true).expect("a word write lowers");
        let text = String::from_utf8(print_unit(&u)).expect("text");
        assert!(
            text.contains("volatile") && !text.contains("trunc"),
            "{text}"
        );
    }

    #[test]
    fn a_write_bound_to_no_object_or_an_odd_width_is_refused_by_name() {
        let got = lower(1, false);
        assert!(matches!(
            got,
            Err(MidFailure::Defect(MidDefect::Unsupported(_)))
        ));
        let Err(MidFailure::Defect(MidDefect::Unsupported(w))) = lower(3, true) else {
            panic!("an odd width must be refused");
        };
        assert!(w.contains("`ntasks`") && w.contains("not 1, 2 or 4"), "{w}");
    }

    /// `let v = n.read(); n.write(v);` on a `u8` object, outside any `lock` (N14-L473).
    fn read_then_write() -> Task {
        let mut t = task();
        let u8t = quartzite_front::Num {
            lo: 0,
            hi: 255,
            frac: 0,
            dec: 0,
        };
        t.locals = vec![quartzite_front::Local {
            name: sym("v"),
            ty: Ty::Num(u8t),
            span: span(20, 30),
        }];
        t.body = vec![
            Stmt::Let {
                local: 0,
                value: Expr::Shared {
                    param: 0,
                    ty: Ty::Num(u8t),
                },
                span: span(20, 38),
            },
            Stmt::SharedWrite {
                param: 0,
                value: Expr::Local(0),
                span: span(40, 60),
            },
        ];
        t
    }

    #[test]
    fn a_read_outside_a_lock_is_one_address_and_one_volatile_load() {
        let b = LatestBind {
            param: 0,
            object: sym("ntasks"),
            sym: sym("@rt.shared.ntasks"),
            bytes: 1,
            fields: Vec::new(),
            preempted: false,
            raise: Raise::Unneeded,
            cost: Cost::none(),
        };
        let (unit, space) = (sym("ctx.tally"), sym("data"));
        let t = read_then_write();
        let u = task_unit(&BodyInput {
            unit: &unit,
            task: &t,
            outputs: &[],
            pwms: &[],
            sensors: &[],
            fns: &[],
            counts: &[],
            latest_binds: &[b],
            consts: &[],
            space: (&space, 32),
            period_s: None,
        })
        .expect("a read and a write lower");
        let text = String::from_utf8(print_unit(&u)).expect("text");
        assert_eq!(text.matches("load").count(), 1, "{text}");
        assert_eq!(text.matches("store").count(), 1, "{text}");
        assert!(text.matches("volatile").count() >= 2, "{text}");
    }

    /// `lock n { n = n + 1 }` on a `u8` object: two accesses, a load then a store.
    fn locked() -> Task {
        let mut t = task();
        let u8t = quartzite_front::Num {
            lo: 0,
            hi: 255,
            frac: 0,
            dec: 0,
        };
        let read = Expr::Shared {
            param: 0,
            ty: Ty::Num(u8t),
        };
        t.body = vec![Stmt::Lock {
            param: 0,
            body: vec![Stmt::SharedWrite {
                param: 0,
                value: Expr::Bin(BinOp::Add, Box::new(read), Box::new(Expr::Const(1))),
                span: span(40, 60),
            }],
            budget_s: None,
            span: span(30, 70),
        }];
        t
    }

    /// The model of the tests: the rows of the shipped `cortex_m4` and a 170 MHz core clock.
    fn m4() -> Cost {
        let row = |n: &str, lo: u32, hi: u32| (sym(n), lo, hi);
        Cost {
            arch: "thumbv7em".to_owned(),
            rows: vec![
                row("ldr", 2, 2),
                row("str", 2, 2),
                row("alu", 1, 1),
                row("b", 2, 4),
                row("mrs", 2, 2),
                row("msr", 2, 2),
                row("muls", 1, 1),
            ],
            sysclk_hz: Some(Exact::from_int(170_000_000)),
        }
    }

    fn lower_locked(preempted: bool) -> Result<LirUnit, MidFailure> {
        let raise = if preempted {
            Raise::Basepri(32)
        } else {
            Raise::Unneeded
        };
        lock_with(raise, None, m4()).map(|(u, _)| u)
    }

    /// The task of `locked()` with `raise`, a `budget` on the lock and the cost model `cost`.
    fn lock_with(
        raise: Raise,
        budget: Option<Exact>,
        cost: Cost,
    ) -> Result<(LirUnit, Vec<LockRegion>), MidFailure> {
        let preempted = !matches!(raise, Raise::Unneeded);
        let b = LatestBind {
            param: 0,
            object: sym("ntasks"),
            sym: sym("@rt.shared.ntasks"),
            bytes: 1,
            fields: Vec::new(),
            preempted,
            raise,
            cost,
        };
        let (unit, space) = (sym("ctx.tally"), sym("data"));
        let mut t = locked();
        if let Stmt::Lock { budget_s, .. } = &mut t.body[0] {
            *budget_s = budget;
        }
        task_unit_regions(&BodyInput {
            unit: &unit,
            task: &t,
            outputs: &[],
            pwms: &[],
            sensors: &[],
            fns: &[],
            counts: &[],
            latest_binds: &[b],
            consts: &[],
            space: (&space, 32),
            period_s: None,
        })
    }

    #[test]
    fn an_unpreempted_lock_is_elided_to_one_load_and_one_store() {
        let u = lower_locked(false).expect("an elided lock lowers");
        let text = String::from_utf8(print_unit(&u)).expect("text");
        assert_eq!(text.matches("load").count(), 1, "{text}");
        assert_eq!(text.matches("store").count(), 1, "{text}");
        assert!(!text.contains("mask"), "{text}");
    }

    #[test]
    fn a_preempted_lock_raises_to_the_ceiling_and_restores() {
        let u = lower_locked(true).expect("a preempted lock lowers");
        let text = String::from_utf8(print_unit(&u)).expect("text");
        assert_eq!(text.matches("mask_raise 32").count(), 1, "{text}");
        assert_eq!(text.matches("mask_restore").count(), 1, "{text}");
        let at = |w: &str| text.find(w).unwrap_or_else(|| panic!("{w} in {text}"));
        assert!(
            at("mask_raise") < at("load") && at("store") < at("mask_restore"),
            "{text}"
        );
        // the object's item lives in the unit `rt.shared`, so only LV13 (the unresolved symbol)
        // may refuse a unit alone: LV15 (the mask raise and restore pair) must hold
        let refused = quartzite_lir::verify_unit(&u);
        assert!(
            refused.iter().all(|r| format!("{:?}", r.rule) == "LV13"),
            "{refused:?}\n{text}"
        );
    }

    #[test]
    fn a_raise_that_cannot_be_built_is_refused_by_name() {
        let why = "the `masking: global` of the architecture is not built";
        let got = lock_with(Raise::Refused(why.to_owned()), None, m4());
        let Err(MidFailure::Defect(MidDefect::Unsupported(w))) = got else {
            panic!("a lock that cannot be raised must be refused");
        };
        assert!(w.contains("`ntasks`") && w.contains(why), "{w}");
    }

    #[test]
    fn a_region_is_priced_from_the_rows_and_reported() {
        let (_, regions) = lock_with(Raise::Basepri(32), None, m4()).expect("lowers");
        let [r] = regions.as_slice() else {
            panic!("one region, got {regions:?}");
        };
        let Estimate::Cycles(lo, hi) = r.estimate else {
            panic!("an estimate, got {:?}", r.estimate);
        };
        assert!(0 < lo && lo <= hi, "{lo}..={hi}");
        let line = r.report();
        assert!(
            line.contains("lock ntasks in ctx.tally")
                && line.contains("BASEPRI 32")
                && line.contains(&format!("estimate {lo}..={hi} cycles"))
                && line.contains("estimated; not a bound"),
            "{line}"
        );
    }

    #[test]
    fn an_estimate_over_the_budget_is_q64501() {
        // the region is a few tens of cycles; 10 ns is under two cycles at 170 MHz
        let tiny = Exact::ratio(10, 1_000_000_000).expect("a ratio");
        let got = lock_with(Raise::Basepri(32), Some(tiny), m4());
        let Err(MidFailure::User(d)) = got else {
            panic!("an exceeded budget must be refused, got {got:?}");
        };
        assert_eq!(d.len(), 1, "{d:?}");
        assert_eq!(d[0].code().to_string(), "Q64501", "{d:?}");
    }

    #[test]
    fn a_budget_the_estimate_fits_is_stated_in_the_report() {
        let ok = Exact::ratio(5, 1_000_000).expect("a ratio");
        let (_, regions) = lock_with(Raise::Basepri(32), Some(ok), m4()).expect("5us is enough");
        assert!(regions[0].report().contains("budget 0.000005 s"));
    }

    #[test]
    fn a_class_with_no_row_has_no_estimate_and_no_refusal() {
        let mut cost = m4();
        cost.rows.retain(|(r, ..)| r.as_str() != "ldr");
        let tiny = Exact::ratio(10, 1_000_000_000).expect("a ratio");
        let (_, regions) = lock_with(Raise::Basepri(32), Some(tiny), cost).expect("no refusal");
        let line = regions[0].report();
        assert!(
            line.contains("estimate: none (ldr has no cost in thumbv7em)"),
            "{line}"
        );
    }
}

// Ticket ~5Q7MAVE (F1): the layout of a `PidState` aggregate (lithos 4.12): two words, `i` then
// `e_d_prev`, zero at boot.

fn with_aggregate(ty: quartzite_front::DeclTy) -> Task {
    let mut t = blink();
    t.aggregates.push(quartzite_front::AggState {
        name: sym("st_d"),
        ty,
        span: span(1, 2),
    });
    t
}

fn volts() -> quartzite_front::DeclTy {
    quartzite_front::DeclTy::Quantity {
        unit: sym("V"),
        repr: Ty::Num(quartzite_front::Num {
            lo: -32768,
            hi: 32767,
            frac: 11,
            dec: 0,
        }),
    }
}

fn lower_task(task: &Task) -> Result<LirUnit, MidFailure> {
    let unit = sym("ctx.blink");
    let space = sym("data");
    task_unit(&BodyInput {
        unit: &unit,
        task,
        outputs: &[led_ops(true)],
        pwms: &[],
        sensors: &[],
        fns: &[],
        counts: &[],
        latest_binds: &[],
        consts: &[],
        space: (&space, 32),
        period_s: None,
    })
}

#[test]
fn a_pid_state_is_two_zero_words_of_bss() {
    let task = with_aggregate(quartzite_front::DeclTy::Named {
        name: sym("PidState"),
        args: vec![volts()],
    });
    let u = lower_task(&task).expect("the aggregate state lowers");
    let d = u
        .data
        .iter()
        .find(|d| d.sym == sym("ctx.blink.state.st_d"))
        .expect("the aggregate has an item");
    assert_eq!(d.kind, quartzite_lir::DataKind::Bss);
    assert_eq!(d.align, 4);
    assert_eq!(d.init, vec![quartzite_lir::Init::Zero(8)]);
    // verifies as a whole unit
    assert!(String::from_utf8_lossy(&print_unit(&u)).contains("ctx.blink.state.st_d"));
}

#[test]
fn an_aggregate_without_a_layout_is_refused_by_name() {
    let task = with_aggregate(quartzite_front::DeclTy::Named {
        name: sym("Lag"),
        args: vec![volts()],
    });
    let Err(MidFailure::Defect(MidDefect::Unsupported(w))) = lower_task(&task) else {
        panic!("expected a refusal");
    };
    assert!(w.contains("st_d") && w.contains("Lag"), "{w}");
}

#[test]
fn a_pid_state_over_a_bool_is_refused_by_name() {
    let wide = with_aggregate(quartzite_front::DeclTy::Named {
        name: sym("PidState"),
        args: vec![quartzite_front::DeclTy::Scalar(Ty::Bool)],
    });
    let Err(MidFailure::Defect(MidDefect::Unsupported(w))) = lower_task(&wide) else {
        panic!("expected a refusal");
    };
    assert!(w.contains("st_d") && w.contains("PidState"), "{w}");
}

#[test]
fn a_named_quantity_const_is_the_threshold_of_a_face() {
    use sensor::{bind, cmp, field, regen, run_with, volt_const, volts};
    let task = regen(
        cmp(">", field("v", "hi"), quantity_name("v_trip")),
        cmp(">", volts("30.5"), field("v", "lo")),
    );
    let b = [bind("V", 0, 12)];
    let consts = [volt_const("v_trip", "31.2")];
    for (counts, want) in [(3110, vec![]), (3111, vec![4251])] {
        assert_eq!(
            run_with(&task, &b, counts, &consts).expect("lowers"),
            want,
            "{counts}"
        );
    }
}

fn quantity_name(n: &str) -> quartzite_front::Rich {
    quartzite_front::Rich::Bound(sym(n))
}

#[test]
fn a_face_against_a_non_quantity_or_a_field_is_refused_by_name() {
    use sensor::{bind, cmp, field, regen, run_with, volt_const, volts};
    let b = [bind("V", 0, 12)];
    let int_const = quartzite_front::ConstItem {
        name: sym("n"),
        ty: None,
        value: Some(quartzite_front::ConstVal::Int(3)),
        span: span(1, 5),
    };
    for (operand, consts, words) in [
        (quantity_name("n"), vec![int_const], "is not a quantity"),
        (
            quantity_name("nope"),
            vec![volt_const("v", "1")],
            "not a `const`",
        ),
        (field("s", "soil_min"), vec![], "read at run time"),
    ] {
        let task = regen(
            cmp("<", field("v", "hi"), operand),
            cmp("<", field("v", "lo"), volts("30.5")),
        );
        let Err(MidFailure::Defect(MidDefect::Unsupported(what))) = run_with(&task, &b, 0, &consts)
        else {
            panic!("{words} must be refused");
        };
        assert!(what.contains(words), "{what}");
    }
}

#[test]
fn return_ends_the_release_and_the_code_after_it_runs_on_the_other_path() {
    use sensor::{bind, cmp, early, field, run, volts};
    let task = early(cmp(">", field("v", "hi"), volts("31.2")));
    let b = [bind("V", 0, 12)];
    // above the threshold the release returns before the duty write; below it the write runs.
    assert_eq!(run(&task, &b, 3111).expect("lowers"), Vec::<u64>::new());
    assert_eq!(run(&task, &b, 100).expect("lowers"), [4251]);
}

/// A field of a held `Latest` reference against an integer, a quantity or another field.
mod plain {
    use super::*;
    use quartzite_front::{Rich, RichTy};
    use quartzite_mid::body::{FieldBind, LatestBind};

    fn field_bind(name: &str, unit: Option<&str>, frac: u8, lo: i128, hi: i128) -> FieldBind {
        FieldBind {
            name: sym(name),
            offset: 0,
            bytes: 2,
            unit: unit.map(sym),
            frac,
            dec: 0,
            lo,
            hi,
        }
    }

    fn task(cond: Rich) -> Task {
        Task {
            name: sym("phase"),
            params: vec![Param {
                name: sym("l"),
                ty: ParamTy::Latest(sym("Nav")),
                span: span(12, 30),
            }],
            aggregates: Vec::new(),
            states: Vec::new(),
            locals: Vec::new(),
            body: vec![
                Stmt::Bind {
                    name: sym("x"),
                    ty: RichTy::Value,
                    value: Rich::OrReturn(Box::new(Rich::Get { param: 0 })),
                    span: span(40, 60),
                },
                Stmt::Branch {
                    cond,
                    then: vec![Stmt::Return { span: span(70, 77) }],
                    els: Vec::new(),
                    span: span(61, 100),
                },
            ],
            span: span(1, 120),
        }
    }

    fn lower(cond: Rich, consts: &[quartzite_front::ConstItem]) -> Result<String, MidFailure> {
        let b = LatestBind {
            param: 0,
            object: sym("nav"),
            sym: sym("@rt.shared.nav"),
            bytes: 4,
            fields: vec![
                field_bind("vel", None, 0, -32768, 32767),
                field_bind("alt", Some("V"), 4, -32768, 32767),
                field_bind("big", None, 0, 0, 4_294_967_295),
            ],
            preempted: false,
            raise: quartzite_mid::body::Raise::Unneeded,
            cost: quartzite_mid::body::Cost::none(),
        };
        let unit = sym("ctx.phase");
        let space = sym("data");
        let t = task(cond);
        let u = task_unit(&BodyInput {
            unit: &unit,
            task: &t,
            outputs: &[],
            pwms: &[],
            sensors: &[],
            fns: &[],
            counts: &[],
            latest_binds: std::slice::from_ref(&b),
            consts,
            space: (&space, 32),
            period_s: None,
        })?;
        let units = [u];
        Ok(String::from_utf8(print_unit(&units[0])).expect("text"))
    }

    fn vel() -> Rich {
        sensor::field("x", "vel")
    }

    #[test]
    fn a_field_against_an_integer_is_one_signed_compare() {
        for (op, want) in [(">", "slt"), ("<=", "sle"), ("==", "eq"), ("!=", "ne")] {
            let text = lower(sensor::cmp(op, vel(), Rich::Int(100)), &[]).expect("lowers");
            assert!(text.contains(want), "{op}: {text}");
        }
        // the integer on the left
        let text = lower(sensor::cmp("<", Rich::Int(100), vel()), &[]).expect("lowers");
        assert!(text.contains("slt"), "{text}");
    }

    #[test]
    fn a_field_against_a_named_int_const_is_one_compare() {
        let n = quartzite_front::ConstItem {
            name: sym("v_max"),
            ty: None,
            value: Some(quartzite_front::ConstVal::Int(100)),
            span: span(1, 5),
        };
        let text = lower(sensor::cmp(">", vel(), quantity_name("v_max")), &[n]).expect("lowers");
        assert!(text.contains("slt"), "{text}");
    }

    #[test]
    fn a_field_in_a_unit_against_a_quantity_is_one_compare() {
        let text = lower(
            sensor::cmp(">", sensor::field("x", "alt"), sensor::volts("1.5")),
            &[],
        )
        .expect("lowers");
        assert!(text.contains("slt"), "{text}");
    }

    #[test]
    fn a_field_against_a_field_of_one_type_is_one_compare() {
        let text = lower(sensor::cmp("<", vel(), sensor::field("x", "vel")), &[]).expect("lowers");
        assert!(text.contains("slt"), "{text}");
    }

    #[test]
    fn operands_that_are_not_exact_words_are_refused_by_name() {
        let cases = [
            (
                sensor::cmp(">", vel(), sensor::volts("1")),
                "a plain number",
            ),
            (
                sensor::cmp(">", sensor::field("x", "alt"), Rich::Int(3)),
                "a quantity in `V`",
            ),
            (
                sensor::cmp(">", sensor::field("x", "alt"), sensor::volts("0.01")),
                "exact multiple",
            ),
            (
                sensor::cmp(">", sensor::field("x", "big"), Rich::Int(3)),
                "32-bit unsigned",
            ),
            (
                sensor::cmp(">", vel(), sensor::field("x", "alt")),
                "differ in unit or scale",
            ),
            (
                sensor::cmp(">", vel(), Rich::Int(1 << 40)),
                "outside 32 bits",
            ),
            (
                sensor::cmp(">", Rich::Int(1), Rich::Int(2)),
                "two constants",
            ),
            (
                sensor::cmp(">", vel(), quantity_name("zz")),
                "not a `const`",
            ),
        ];
        for (cond, words) in cases {
            let Err(MidFailure::Defect(MidDefect::Unsupported(what))) = lower(cond, &[]) else {
                panic!("{words} must be refused");
            };
            assert!(what.contains(words), "{what}");
        }
    }
}

// N14-L476: `Expr::And` on two `bool` operands lowers to one bit-and of the two 0/1 words.
fn blink_with(value: Expr) -> Task {
    let mut t = blink();
    t.body[0] = Stmt::Assign {
        state: 0,
        value,
        span: span(51, 63),
    };
    t
}

fn and_stores(value: Expr, releases: usize) -> Vec<(u64, u8, u64)> {
    let task = blink_with(value);
    let units = [lower_task(&task).expect("lowers")];
    let build = verify_all(&units, &[]).unwrap_or_else(|r| panic!("refused: {r:?}"));
    let map = map();
    let mut mem = LirMemory::new(&build, &map, RamMode::Initialised);
    (0..releases)
        .flat_map(|_| entry_stores(&build, &map, &mut mem))
        .collect()
}

#[test]
fn and_of_two_bools_lowers_to_their_conjunction() {
    let not_on = || Box::new(Expr::Not(Box::new(Expr::State(0))));
    // `not on and true` is `not on`: blink again.
    let both = and_stores(Expr::And(not_on(), Box::new(Expr::Bool(true))), 2);
    assert_eq!(
        both,
        [(0x4800_0018, 32, 0x20), (0x4800_0018, 32, 0x20_0000)]
    );
    // `not on and false` is false: the pin is driven off every release.
    let never = and_stores(Expr::And(not_on(), Box::new(Expr::Bool(false))), 2);
    assert_eq!(
        never,
        [(0x4800_0018, 32, 0x20_0000), (0x4800_0018, 32, 0x20_0000)]
    );
}

// N14-L477: `Expr::Or` on two `bool` operands lowers to one bit-or of the two 0/1 words.
#[test]
fn or_of_two_bools_lowers_to_their_disjunction() {
    let not_on = || Box::new(Expr::Not(Box::new(Expr::State(0))));
    // `not on or false` is `not on`: blink again.
    let blink = and_stores(Expr::Or(not_on(), Box::new(Expr::Bool(false))), 2);
    assert_eq!(
        blink,
        [(0x4800_0018, 32, 0x20), (0x4800_0018, 32, 0x20_0000)]
    );
    // `not on or true` is true: the pin is driven on every release.
    let always = and_stores(Expr::Or(not_on(), Box::new(Expr::Bool(true))), 2);
    assert_eq!(always, [(0x4800_0018, 32, 0x20), (0x4800_0018, 32, 0x20)]);
}

/// `task cmp(led: Pin[Output]) { static a: u32 = <a>; static b: u32 = <b>; led.set(a <op> b); }` with the
/// compare `cmp` over the two states, run once; the LED write is on (`0x20`) or off (`0x20_0000`).
fn u32_compare_drives_led(a: i64, b: i64, cmp: Expr) -> u64 {
    let u32_ty = Ty::Num(quartzite_front::Num {
        lo: 0,
        hi: i64::from(u32::MAX),
        frac: 0,
        dec: 0,
    });
    states_drive_led((u32_ty, a), (u32_ty, b), cmp)
}

/// The same task over two states of any type, `(type, initial value)` each.
fn states_drive_led(a: (Ty, i64), b: (Ty, i64), cmp: Expr) -> u64 {
    states_try_led(a, b, cmp).expect("the compare lowers")
}

/// `states_drive_led`, or the refusal of the lowering.
fn states_try_led(
    (ty_a, a): (Ty, i64),
    (ty_b, b): (Ty, i64),
    cmp: Expr,
) -> Result<u64, MidFailure> {
    let task = Task {
        name: sym("blink"),
        params: vec![Param {
            name: sym("led"),
            ty: ParamTy::Output,
            span: span(12, 23),
        }],
        aggregates: Vec::new(),
        states: vec![
            State {
                name: sym("a"),
                ty: ty_a,
                init: a,
                span: span(27, 50),
            },
            State {
                name: sym("b"),
                ty: ty_b,
                init: b,
                span: span(27, 50),
            },
        ],
        locals: Vec::new(),
        body: vec![Stmt::PinSet {
            param: 0,
            value: cmp,
            span: span(64, 75),
        }],
        span: span(1, 78),
    };
    let unit = sym("ctx.blink");
    let space = sym("data");
    let outputs = [led_ops(true)];
    let lowered = task_unit(&BodyInput {
        unit: &unit,
        task: &task,
        outputs: &outputs,
        pwms: &[],
        sensors: &[],
        fns: &[],
        counts: &[],
        latest_binds: &[],
        consts: &[],
        space: (&space, 32),
        period_s: None,
    })?;
    let units = [lowered];
    let build = verify_all(&units, &[]).unwrap_or_else(|r| panic!("refused: {r:?}"));
    let mut map = map();
    map.symbols
        .insert(state_symbol(&unit, &sym("a")), 0x2000_0000);
    map.symbols
        .insert(state_symbol(&unit, &sym("b")), 0x2000_0004);
    let mut mem = LirMemory::new(&build, &map, RamMode::Initialised);
    let stores = entry_stores(&build, &map, &mut mem);
    assert_eq!(stores.len(), 1, "{stores:?}");
    Ok(stores[0].2)
}

#[test]
fn an_unsigned_compare_of_u32_states_orders_past_i32_max() {
    use quartzite_front::CmpOp;
    let both = |op: CmpOp, unsigned: bool| {
        let (x, y) = (Box::new(Expr::State(0)), Box::new(Expr::State(1)));
        if unsigned {
            Expr::CmpU(op, x, y)
        } else {
            Expr::Cmp(op, x, y)
        }
    };
    // 4_000_000_000 > 5 as unsigned words; as signed words it is negative
    let (on, off) = (0x20, 0x20_0000);
    assert_eq!(
        u32_compare_drives_led(4_000_000_000, 5, both(CmpOp::Gt, true)),
        on
    );
    assert_eq!(
        u32_compare_drives_led(4_000_000_000, 5, both(CmpOp::Gt, false)),
        off
    );
    assert_eq!(
        u32_compare_drives_led(5, 4_000_000_000, both(CmpOp::Lt, true)),
        on
    );
    assert_eq!(
        u32_compare_drives_led(4_000_000_000, 4_000_000_000, both(CmpOp::Le, true)),
        on
    );
    assert_eq!(
        u32_compare_drives_led(4_000_000_000, 4_000_000_001, both(CmpOp::Ge, true)),
        off
    );
    assert_eq!(
        u32_compare_drives_led(4_000_000_000, 4_000_000_000, both(CmpOp::Eq, true)),
        on
    );
}

#[test]
fn an_exact_u32_product_compares_unsigned_in_32_bits() {
    use quartzite_front::{BinOp, CmpOp};
    // 65535 * 65535 = 4_294_836_225 is above 4_000_000_000 only as an unsigned word
    let product = Expr::Bin(
        BinOp::Mul,
        Box::new(Expr::State(0)),
        Box::new(Expr::State(1)),
    );
    let cmp = Expr::CmpU(
        CmpOp::Gt,
        Box::new(product),
        Box::new(Expr::Const(4_000_000_000)),
    );
    assert_eq!(u32_compare_drives_led(65_535, 65_535, cmp), 0x20);
}

/// `.to(..)` between `i32` and `u32` on the interpreter: `a` is the state `a` (of type `from`),
/// and the LED is on when the converted word equals `want` as a 32-bit word.
fn conv_is(
    from: (i64, i64),
    a: i64,
    to: (i64, i64),
    mode: quartzite_front::RangeMode,
    want: i64,
) -> bool {
    use quartzite_front::{CmpOp, Num};
    let num = |(lo, hi)| Num {
        lo,
        hi,
        frac: 0,
        dec: 0,
    };
    let conv = Expr::Conv {
        value: Box::new(Expr::State(0)),
        from: num(from),
        to: num(to),
        round: None,
        range: Some(mode),
    };
    let eq = Expr::Cmp(CmpOp::Eq, Box::new(conv), Box::new(Expr::Const(want)));
    let ty = Ty::Num(num(from));
    states_drive_led((ty, a), (ty, 0), eq) == 0x20
}

#[test]
fn a_conversion_between_i32_and_u32_clamps_or_copies_the_word() {
    use quartzite_front::RangeMode::{Sat, Wrap};
    let (i32t, u32t) = (
        (i64::from(i32::MIN), i64::from(i32::MAX)),
        (0, i64::from(u32::MAX)),
    );
    // i32 -> u32: sat clamps a negative to 0; wrap copies the bits
    assert!(conv_is(i32t, -5, u32t, Sat, 0));
    assert!(conv_is(i32t, 7, u32t, Sat, 7));
    assert!(conv_is(i32t, -1, u32t, Wrap, 4_294_967_295));
    // u32 -> i32: sat clamps past i32::MAX (unsigned compare); wrap copies the bits
    assert!(conv_is(u32t, 4_000_000_000, i32t, Sat, i64::from(i32::MAX)));
    assert!(conv_is(u32t, 9, i32t, Sat, 9));
    assert!(conv_is(u32t, 4_294_967_295, i32t, Wrap, -1));
    assert!(!conv_is(u32t, 4_000_000_000, i32t, Sat, -294_967_296));
}

// Ticket ~CH6XBXB: the mixed-precision table of the mid end. Every `.to` between two of
// `u8 i16 fixed<i16, frac: 13> fixed<i16, frac: 15> fixed<i32, frac: 31> pct<u16>` with at least one `pct` is run over
// the interpreter and compared with the exact rational result, or refused by name; nothing is
// ever lowered as a plain count.

/// `(name, lo, hi, frac, dec)`.
const NUMS: [(&str, i64, i64, u8, u8); 6] = [
    ("u8", 0, 255, 0, 0),
    ("i16", -32768, 32767, 0, 0),
    ("fixed<i16, frac: 13>", -32768, 32767, 13, 0),
    ("fixed<i16, frac: 15>", -32768, 32767, 15, 0),
    ("fixed<i32, frac: 31>", -2_147_483_648, 2_147_483_647, 31, 0),
    ("pct<u16>", 0, 65535, 0, 4),
];

/// The value of the denominator `2^frac 10^dec`.
fn scale_den(n: (&str, i64, i64, u8, u8)) -> i128 {
    (1_i128 << n.3) * 10_i128.pow(u32::from(n.4))
}

/// `round(num / den)` by `mode`: `f` floor, `c` ceil, `t` toward zero, `n` nearest and away.
fn rdiv(num: i128, den: i128, mode: char) -> i128 {
    let (q, r) = (num.div_euclid(den), num.rem_euclid(den));
    match mode {
        'f' => q,
        'c' => q + i128::from(r != 0),
        't' => q + i128::from(r != 0 && num < 0),
        _ => {
            let twice = 2 * r;
            if twice > den || (twice == den && num >= 0) {
                q + 1
            } else {
                q
            }
        }
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a } else { gcd(b, a % b) }
}

#[test]
fn a_decimal_conversion_is_the_exact_ratio_or_refused_by_name() {
    use quartzite_front::{CmpOp, Num, RangeMode, Round};
    let modes = [
        (Some(Round::Floor), 'f'),
        (Some(Round::Ceil), 'c'),
        (Some(Round::Trunc), 't'),
        (Some(Round::Nearest), 'n'),
        (None, 'x'),
    ];
    let (mut ran, mut refused) = (0, 0);
    for a in NUMS {
        for b in NUMS {
            if a.4 == 0 && b.4 == 0 {
                continue;
            }
            let (sf, st) = (scale_den(a), scale_den(b));
            let g = gcd(sf, st);
            let (mul, div) = (st / g, sf / g);
            for (round, tag) in modes {
                for range in [None, Some(RangeMode::Sat)] {
                    // the front writes a rounding word exactly when the scale coarsens, and a
                    // range word when the result can leave the target
                    if (round.is_none() && div > 1) || (round.is_some() && div == 1) {
                        continue;
                    }
                    let num = |(_, lo, hi, frac, dec): (&str, i64, i64, u8, u8)| Num {
                        lo,
                        hi,
                        frac,
                        dec,
                    };
                    let (nf, nt) = (num(a), num(b));
                    let m_lo = |x: i128| rdiv(x * mul, div, tag);
                    let (slo, shi) = (m_lo(i128::from(nf.lo)), m_lo(i128::from(nf.hi)));
                    let inside = slo >= i128::from(nt.lo) && shi <= i128::from(nt.hi);
                    if range.is_none() && !inside {
                        continue; // the front writes `.sat` or refuses `R25001`
                    }
                    let build = |m: i64, want: i64| {
                        let c = Expr::Conv {
                            value: Box::new(Expr::State(0)),
                            from: nf,
                            to: nt,
                            round,
                            range,
                        };
                        let eq = Expr::Cmp(CmpOp::Eq, Box::new(c), Box::new(Expr::Const(want)));
                        states_try_led((Ty::Num(nf), m), (Ty::Num(nt), 0), eq)
                    };
                    let name = format!("{} -> {} {tag} {range:?}", a.0, b.0);
                    // the product of the interval and the multiplier must stay in one i32 word
                    let fits = i128::from(nf.lo) * mul >= i128::from(i32::MIN)
                        && i128::from(nf.hi) * mul <= i128::from(i32::MAX);
                    match build(0, 0) {
                        Err(MidFailure::Defect(_)) => {
                            assert!(!fits, "{name}: refused though it fits one word");
                            refused += 1;
                        }
                        Err(other) => panic!("{name}: {other:?}"),
                        Ok(_) => {
                            assert!(fits, "{name}: lowered though the product leaves one word");
                            let samples = [nf.lo, nf.hi, 0, 1, -1, 5, 3750, 10000, 12345, -777]
                                .into_iter()
                                .filter(|m| (nf.lo..=nf.hi).contains(m));
                            for m in samples {
                                let mut want = rdiv(i128::from(m) * mul, div, tag);
                                if range.is_some() {
                                    want = want.clamp(i128::from(nt.lo), i128::from(nt.hi));
                                }
                                let want = i64::try_from(want).expect("a word");
                                assert_eq!(
                                    build(m, want).expect("lowers"),
                                    0x20,
                                    "{name}: {m} -> {want}"
                                );
                                let off = if want == 0 { 1 } else { want - 1 };
                                assert_eq!(
                                    build(m, off).expect("lowers"),
                                    0x20_0000,
                                    "{name}: {m} is not {off}"
                                );
                                ran += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(ran > 250 && refused > 0, "ran {ran}, refused {refused}");
}

#[test]
fn a_wrap_on_a_decimal_scale_and_a_decimal_state_read_are_refused_by_name() {
    use quartzite_front::{CmpOp, Num, RangeMode};
    let pct = Num {
        lo: 0,
        hi: 65535,
        frac: 0,
        dec: 4,
    };
    let plain = Num {
        lo: 0,
        hi: 65535,
        frac: 0,
        dec: 0,
    };
    for (from, to) in [(pct, plain), (plain, pct), (pct, pct)] {
        let c = Expr::Conv {
            value: Box::new(Expr::State(0)),
            from,
            to,
            round: None,
            range: Some(RangeMode::Wrap),
        };
        let eq = Expr::Cmp(CmpOp::Eq, Box::new(c), Box::new(Expr::Const(0)));
        let r = states_try_led((Ty::Num(from), 0), (Ty::Num(to), 0), eq);
        let Err(MidFailure::Defect(d)) = r else {
            panic!("a wrap on a decimal scale lowered: {r:?}");
        };
        assert!(d.to_string().contains("wrap"), "{d}");
    }
}

#[test]
fn a_pct_state_is_lowered_as_its_mantissa_never_refused_and_never_a_plain_count() {
    use quartzite_front::{CmpOp, Num};
    let pct = Num {
        lo: 0,
        hi: 65535,
        frac: 0,
        dec: 4,
    };
    // `static a: pct<u16> = 37.5%` is the mantissa 3750; a == 3750 holds, a == 38 does not
    let on = |want: i64| {
        let eq = Expr::Cmp(
            CmpOp::Eq,
            Box::new(Expr::State(0)),
            Box::new(Expr::Const(want)),
        );
        states_drive_led((Ty::Num(pct), 3750), (Ty::Num(pct), 0), eq)
    };
    assert_eq!((on(3750), on(38)), (0x20, 0x20_0000));
}

/// `a *| b` as the front reads it (card C3.10): the exact product converted into `to` with `sat`,
/// run on the interpreter for the states `(ta, a)` and `(tb, b)`; true when the result is `want`.
fn sat_product_is(
    (ta, a): ((i64, i64), i64),
    (tb, b): ((i64, i64), i64),
    to: (i64, i64),
    want: i64,
) -> bool {
    use quartzite_front::{BinOp, CmpOp, Num, RangeMode};
    let num = |(lo, hi)| Num {
        lo,
        hi,
        frac: 0,
        dec: 0,
    };
    let corners = [ta.0 * tb.0, ta.0 * tb.1, ta.1 * tb.0, ta.1 * tb.1];
    let from = (
        corners.into_iter().min().expect("corners"),
        corners.into_iter().max().expect("corners"),
    );
    let product = Expr::Bin(
        BinOp::Mul,
        Box::new(Expr::State(0)),
        Box::new(Expr::State(1)),
    );
    let conv = Expr::Conv {
        value: Box::new(product),
        from: num(from),
        to: num(to),
        round: None,
        range: Some(RangeMode::Sat),
    };
    let eq = Expr::Cmp(CmpOp::Eq, Box::new(conv), Box::new(Expr::Const(want)));
    states_drive_led((Ty::Num(num(ta)), a), (Ty::Num(num(tb)), b), eq) == 0x20
}

/// Card C3.10: each corner of the saturating product has one answer.
#[test]
fn the_saturating_product_corners_of_card_c3_10_hold() {
    let (i8t, u8t) = ((-128, 127), (0, 255));
    // signed min times minus one is 128 exactly, which saturates to 127 at i8
    assert!(sat_product_is((i8t, -128), (i8t, -1), i8t, 127));
    assert!(!sat_product_is((i8t, -128), (i8t, -1), i8t, -128));
    // the other signed corners: max times max and min times min saturate, inside values are exact
    assert!(sat_product_is((i8t, 127), (i8t, 127), i8t, 127));
    assert!(sat_product_is((i8t, -128), (i8t, -128), i8t, 127));
    assert!(sat_product_is((i8t, 127), (i8t, -128), i8t, -128));
    assert!(sat_product_is((i8t, -7), (i8t, 9), i8t, -63));
    // a negative product into an unsigned left operand is 0
    assert!(sat_product_is((u8t, 200), (i8t, -2), u8t, 0));
    assert!(!sat_product_is((u8t, 200), (i8t, -2), u8t, 156));
    // a positive product past the type saturates at its maximum
    assert!(sat_product_is((u8t, 200), (i8t, 2), u8t, 255));
    // a zero factor is exact
    assert!(sat_product_is((u8t, 200), (i8t, 0), u8t, 0));
    assert!(sat_product_is((u8t, 0), (i8t, -128), u8t, 0));
}
