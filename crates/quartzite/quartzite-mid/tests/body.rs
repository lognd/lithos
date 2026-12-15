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

/// `task blink(led: Output) { state on: bool = false; on = not on; led.set(on); }`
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
        space: (&space, 32),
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
    };
    for (duty, want) in [(Exact::one(), 4251), (Exact::zero(), 0)] {
        let unit = sym("ctx.blink");
        let t = task(duty);
        let u = task_unit(&BodyInput {
            unit: &unit,
            task: &t,
            outputs: &[],
            pwms: std::slice::from_ref(&bind),
            space: (&space, 32),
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
