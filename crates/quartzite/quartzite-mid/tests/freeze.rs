//! Freeze test of IC-QZ, `quartzite-mid` (lithos 14.4.2 item 1; decision N14-L412): every public
//! signature, as a function pointer, and the unchecked list of quartzite 29.5.5 (decision N14-Q252).
//! The stage 3 to 6 entry points are each called once on `e2e/blinky`.

// A frozen signature is written out whole; factoring it into aliases would hide the contract.
#![allow(clippy::type_complexity)]

use quartzite_front::{Board, Checked, FactDb, File, bind_board, check_program, compile_facts};
use quartzite_mid::{
    Context, ContextKind, Graph, Lowered, MidFailure, Taken, UNCHECKED_SLICE_2, context_graph,
    lower, lower_all,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;

const BLINKY: &str = "examples/blinky/blinky/blinky.qz";

fn read(rel: &str) -> Vec<u8> {
    let p = quartzite_corpus::root().join("../../..").join(rel);
    std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Stages 0 to 2 for `e2e/blinky`, with the program text replaced by `source` when given.
fn front(source: Option<&str>) -> (Checked, Board, FactDb) {
    let case = quartzite_corpus::root().join("e2e/blinky");
    let st = quartzite_corpus::read_source(&case).expect("e2e/blinky/source.toml");
    let fact_bytes: Vec<Vec<u8>> = st.facts.iter().map(|f| read(f)).collect();
    let fact_files: Vec<File<'_>> = st
        .facts
        .iter()
        .zip(&fact_bytes)
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    let facts = compile_facts(&fact_files).expect("the G474 fact files compile");
    let carry = parse(
        &read(&st.carries[0]),
        KindRegistry::builtin(),
        &[PROFILE_V1],
    )
    .expect("the sensor_board rev b carry is accepted");
    let board = bind_board(&Symbol::new("board"), &carry, &facts).expect("the board binds");
    let text = source.map_or_else(|| read(BLINKY), |s| s.as_bytes().to_vec());
    let files = [File {
        path: BLINKY,
        bytes: &text,
    }];
    let checked = check_program(&Symbol::new(st.program.as_str()), &files, &board, &facts)
        .expect("the program checks");
    (checked, board, facts)
}

#[test]
fn the_stage_3_to_6_signatures_are_the_frozen_ones() {
    let _: fn(&Checked, &Board, &FactDb) -> Result<Graph, MidFailure> = context_graph;
    let _: fn(&Graph) -> &[Context] = Graph::contexts;
    let _: fn(&Graph) -> &[Taken] = Graph::taken;
    let _: fn(&Graph) -> String = Graph::ledger_line;
    let _: fn(&Graph) -> &[&'static str] = Graph::unchecked;
    let _: fn(&Checked, &Graph, &Board, &FactDb) -> Result<Lowered, MidFailure> = lower;
    // IC-QZ bump ~81Q4QK3 (R1): `lower_all`, every refusal of one lowering pass; additive.
    let _: fn(&Checked, &Graph, &Board, &FactDb) -> Result<Lowered, Vec<MidFailure>> = lower_all;
    // IC-QZ bump ~4JFPNC2: `ContextKind::Event`, a converter event handler (22.2); additive.
    let _ = ContextKind::Event;
    // IC-QZ bump ~7723AJF (D12, N14-Q290): the `Sensor<..>` binding of a task body, additive.
    let _: Option<quartzite_mid::body::SensorBind> = None;
    let _: Option<quartzite_mid::body::Affine> = None;
    // IC-QZ bump ~QEHEVT6 (N14-L452): `BodyInput.fns`, the built fns a body may call; additive.
    let _: Option<quartzite_mid::body::FnBind> = None;
    let _: Option<quartzite_mid::body::ParamBind> = None;
    let _: fn(&quartzite_lir::Symbol) -> quartzite_lir::Symbol = quartzite_mid::body::fn_unit_name;
    let _: fn(&quartzite_lir::Symbol) -> quartzite_lir::Symbol = quartzite_mid::body::fn_symbol;
    // IC-QZ bump ~9JHY6EC (N14-L453): `BodyInput.counts` and `.consts`; additive.
    let _: Option<quartzite_mid::body::CountBind> = None;
    // IC-QZ bump ~SRF239D (N14-L454): `BodyInput.latest_binds`; additive.
    let _: Option<quartzite_mid::body::LatestBind> = None;
    // IC-QZ bump ~66SZF8H (N14-L457): `ParamBind.angle`; additive.
    let _ = |p: quartzite_mid::body::ParamBind| p.angle;
    // IC-QZ bump ~8HZAMAE (N14-L462): `FnBind.shapes` and `ParamShape`, the declared shape of each parameter; additive.
    let _ = |f: quartzite_mid::body::FnBind| f.shapes;
    let _: Option<quartzite_mid::body::ParamShape> = None;
    // IC-QZ bump ~A48ERTN (N14-L461): `PwmBind.max`, the bound of a `std.pwm3` group; additive.
    let _ = |p: quartzite_mid::body::PwmBind| p.max;
    // IC-QZ bump ~55ZFQ0T (N14-L460): `LatestBind.fields` and `FnBind.fields`, the fields a call argument reads; additive.
    let _ =
        |l: quartzite_mid::body::LatestBind, f: quartzite_mid::body::FnBind| (l.fields, f.fields);
    let _: Option<quartzite_mid::body::FieldBind> = None;
    // IC-QZ bump N14-L468: `Stmt::Lock.budget_s` is read by the lowering; `LatestBind.raise` and
    // `.cost` (the raise to the ceiling and the cycle rows), `task_unit_regions` and
    // `Lowered.regions`; additive.
    let _ = |l: quartzite_mid::body::LatestBind| (l.raise, l.cost);
    let _: Option<quartzite_mid::body::LockRegion> = None;
    let _: Option<quartzite_mid::body::Estimate> = None;
    let _: fn(
        &quartzite_mid::body::BodyInput<'_>,
    ) -> Result<
        (quartzite_lir::LirUnit, Vec<quartzite_mid::body::LockRegion>),
        quartzite_mid::MidFailure,
    > = quartzite_mid::body::task_unit_regions;
    let _ = |l: quartzite_mid::Lowered| l.regions;
    // IC-QZ bump ~A1J3Q5W (N14-L459): `BodyInput.period_s`, the run period of the task; additive.
    let _ = |b: &quartzite_mid::body::BodyInput<'_>| b.period_s.is_some();

    // Behaviour: the blinky program gets a context graph that starts at `boot` and names every
    // unchecked item, lowers to units, and `lower_all` agrees with `lower`.
    let (checked, board, facts) = front(None);
    let g = context_graph(&checked, &board, &facts).expect("blinky's context graph");
    assert_eq!(g.contexts()[0].name.as_str(), "boot");
    assert_eq!(g.contexts()[0].kind, ContextKind::Boot);
    assert_eq!(g.unchecked(), UNCHECKED_SLICE_2);
    assert!(
        g.ledger_line().starts_with("runtime:"),
        "{}",
        g.ledger_line()
    );
    let one = lower(&checked, &g, &board, &facts).expect("blinky lowers");
    assert!(!one.units.is_empty(), "lowering yields units");
    let all = lower_all(&checked, &g, &board, &facts).expect("blinky lowers, every refusal");
    assert_eq!(all.units.len(), one.units.len());
}

/// Fail closed: without its `tick:` entry the program has no graph, `Q34401` and no units.
#[test]
fn a_blinky_without_its_tick_entry_has_no_context_graph() {
    let text = String::from_utf8(read(BLINKY)).expect("UTF-8");
    let tick = "    tick: periodic(board.tim6, at: 1kHz),\n";
    assert!(text.contains(tick), "blinky.qz holds its tick entry");
    let (checked, board, facts) = front(Some(&text.replacen(tick, "", 1)));
    match context_graph(&checked, &board, &facts) {
        Err(MidFailure::User(ds)) => {
            let codes: Vec<String> = ds.iter().map(|d| d.code().to_string()).collect();
            assert_eq!(codes, ["Q34401"]);
        }
        other => panic!("a missing tick must be Q34401, got {other:?}"),
    }
}

#[test]
fn the_unchecked_list_of_slice_2_is_the_twenty_six_names_of_29_5_5() {
    assert_eq!(
        UNCHECKED_SLICE_2,
        [
            "lock_pins",
            "errata",
            "electrical",
            "clock_solve",
            "clock_tolerance",
            "effect_latency",
            "rta",
            "alive_bounds",
            "kick_window",
            "monitor_cover",
            "monitor_nesting",
            "stack_guard",
            "stack_bound",
            "image_vectors",
            "image_reset_path",
            "image_segments",
            "image_extents",
            "fpu_setup",
            "unbound_vector_trap",
            "blackbox",
            "startup_time",
            "budget_estimate",
            "build_report",
            "ledger_escape",
            "runtime_entry_unused",
            "waiver_expiry",
        ]
    );
}

#[test]
fn the_serial_port_startup_input_is_the_frozen_one() {
    // IC-QZ bump ~WFBPH7Q (additive): `RtInput.usart`, one `UsartIn` per serial port claim (19.1).
    let _ = |u: quartzite_mid::rt::UsartIn| {
        let quartzite_mid::rt::UsartIn {
            peripheral: _,
            brr: _,
            data_bits: _,
            parity: _,
            stop_bits: _,
            pins: _,
        } = u;
    };
    let _ = |i: quartzite_mid::rt::RtInput| i.usart;
    assert!(std::any::type_name::<quartzite_mid::rt::UsartIn>().ends_with("UsartIn"));
}

#[test]
fn the_i2c_startup_input_is_the_frozen_one() {
    // IC-QZ bump ~CSTMY1B (additive): `RtInput.i2c`, one `I2cIn` per I2C master claim (19.1).
    let _ = |u: quartzite_mid::rt::I2cIn| {
        let quartzite_mid::rt::I2cIn {
            peripheral: _,
            timingr: _,
            anfoff: _,
            dnf: _,
        } = u;
    };
    let _ = |i: quartzite_mid::rt::RtInput| i.i2c;
    assert!(std::any::type_name::<quartzite_mid::rt::I2cIn>().ends_with("I2cIn"));
}

#[test]
fn the_decimal_scale_and_lock_binds_are_the_frozen_ones() {
    // IC-QZ bump N14-L503 records what N14-L497 and N14-L467/N14-L468 added without a pin:
    // `ParamBind.dec` and `FieldBind.dec` (the decimal scale exponent, additive), and the
    // `LatestBind.preempted` flag, `Raise` and `Cost` of a lock region.
    let _ = |p: quartzite_mid::body::ParamBind| -> u8 { p.dec };
    let _ = |f: quartzite_mid::body::FieldBind| -> u8 { f.dec };
    let _ = |l: quartzite_mid::body::LatestBind| -> bool { l.preempted };
    let _ = |r: quartzite_mid::body::Raise| match r {
        quartzite_mid::body::Raise::Unneeded => 0,
        quartzite_mid::body::Raise::Basepri(_) => 1,
        quartzite_mid::body::Raise::Refused(_) => 2,
    };
    let _ = |c: quartzite_mid::body::Cost| {
        let quartzite_mid::body::Cost {
            arch: _,
            rows: _,
            sysclk_hz: _,
        } = c;
    };
    assert!(std::any::type_name::<quartzite_mid::body::Raise>().ends_with("Raise"));
    assert!(std::any::type_name::<quartzite_mid::body::Cost>().ends_with("Cost"));
}

#[test]
fn the_spi_startup_input_is_the_frozen_one() {
    // IC-QZ bump N14-L503 (records N14-L494, additive): `RtInput.spi`, one `SpiIn` per SPI master
    // take with a bus clocking (19.1).
    let _ = |u: quartzite_mid::rt::SpiIn| {
        let quartzite_mid::rt::SpiIn {
            peripheral: _,
            div: _,
        } = u;
    };
    let _ = |i: quartzite_mid::rt::RtInput| i.spi;
    assert!(std::any::type_name::<quartzite_mid::rt::SpiIn>().ends_with("SpiIn"));
}
