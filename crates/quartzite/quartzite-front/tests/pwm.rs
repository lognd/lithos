//! The solved values of the PWM claims (quartzite 5.1a rules 1, 4, 6, 7, 9 and 10; decisions
//! N14-Q284 to N14-Q289), and the refusals a `let` line raises.

mod common;

use quartzite_front::{
    Board, FactDb, File, FrontFailure, Items, LetValue, ParamTy, PwmChannel, PwmTake, RunArg,
    bind_board, check_program, compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;
use regolith_num::Exact;

const G4: &str = "conformance/quartzite/_fixtures/g4";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const BLINKY: &str = "examples/blinky/blinky/blinky.qz";

fn repo(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(rel)
}

fn facts() -> FactDb {
    let files: Vec<(String, Vec<u8>)> = std::fs::read_dir(repo(G4))
        .expect("the g4 fixtures")
        .map(|e| {
            let n = e.expect("an entry").file_name();
            std::path::Path::new(G4).join(n).display().to_string()
        })
        .map(|p| {
            let bytes = std::fs::read(repo(&p)).expect("a fact file");
            (p, bytes)
        })
        .collect();
    let refs: Vec<File<'_>> = files
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    compile_facts(&refs).expect("the g4 facts compile")
}

fn board(facts: &FactDb) -> Board {
    let text = std::fs::read_to_string(repo(CARRY)).expect("the fixture carry");
    let carry = parse(text.as_bytes(), KindRegistry::builtin(), &[PROFILE_V1]).expect("accepted");
    let carry = common::with_pwm(carry, &text);
    bind_board(&Symbol::new("board"), &carry, facts).expect("bound")
}

fn program(lets: &str) -> Result<Items, FrontFailure> {
    let src = std::fs::read_to_string(repo(BLINKY)).expect("blinky");
    let src = format!("{src}\n{lets}");
    let facts = facts();
    let files = [File {
        path: BLINKY,
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board(&facts), &facts).map(|c| c.items)
}

fn value(items: &Items, name: &str) -> LetValue {
    items
        .lets
        .iter()
        .find(|l| l.name.as_str() == name)
        .unwrap_or_else(|| panic!("no let {name}"))
        .value
        .clone()
}

fn timer(items: &Items) -> PwmTake {
    match value(items, "t") {
        LetValue::PwmTimer(t) => t,
        v => panic!("{v:?}"),
    }
}

fn channel(items: &Items, name: &str) -> PwmChannel {
    match value(items, name) {
        LetValue::PwmChannel(c) => c,
        v => panic!("{v:?}"),
    }
}

const TAKE: &str = "let t = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);\n";

#[test]
#[allow(clippy::many_single_char_names)] // the handle and channel names of the program
fn a_center_aligned_take_and_its_channels_are_solved() {
    let items = program(&format!(
        "{TAKE}\
         let a = t.ch(1).pwm(out: board.g_h, out_n: board.g_l, dead_time: 95ns..=105ns);\n\
         let b = t.ch(2).pwm(out: board.two, out_n: board.two_n, dead_time: 95ns..=105ns, duty: 100%);\n\
         let c = t.ch(3).pwm(out: board.three, duty: 25%);\n\
         let p = std.pwm3(a, b, c, max: 88%);\n"
    ))
    .unwrap_or_else(|e| panic!("{e:?}"));
    let t = timer(&items);
    assert_eq!(
        (t.psc, t.arr, t.rcr, t.center, t.brk),
        (0, 4250, 1, true, true)
    );
    assert_eq!(t.hz, Exact::from_int(20_000));
    let a = channel(&items, "a");
    // 17 ticks of 170 MHz are 100 ns, the midpoint of the interval.
    assert_eq!(a.dead, Some((17, 17)));
    assert_eq!(a.compare, 0);
    assert_eq!(a.bridge, Some(Symbol::new("br")));
    assert_eq!((a.out.net.as_str(), a.out.bit, a.out.af), ("pwm_h", 8, 6));
    let low = a.out_n.expect("a pair");
    assert_eq!((low.net.as_str(), low.port.as_str()), ("pwm_l", "gpiob"));
    let b = channel(&items, "b");
    assert_eq!((b.compare, b.bridge), (4251, None));
    let c = channel(&items, "c");
    assert_eq!((c.compare, c.out_n, c.dead), (1063, None, None));
    let LetValue::Pwm3(p) = value(&items, "p") else {
        panic!("no pwm3");
    };
    assert_eq!(p.max, Exact::ratio(88, 100).expect("a ratio"));
}

#[test]
fn an_edge_aligned_rate_takes_the_prescaler_the_reload_needs() {
    // 170 MHz / 1 kHz is 170000 counts: the smallest prescaler with an exact reload.
    let items = program("let t = board.tim1.claim(at: 1kHz +/- 0.0%, count: .edge);\n")
        .unwrap_or_else(|e| panic!("{e:?}"));
    let t = timer(&items);
    assert_eq!((t.psc, t.arr, t.rcr), (3, 42_499, 0));
    assert_eq!(t.hz, Exact::from_int(1_000));
}

// Task parameters of 12.1, 12.5 and 5.1a: `Sensor<auto>`, `Latest<T>`, `Saturating<T>`, `Pwm` and
// `&ResetCause`, and `run` arguments that name a top-level `let` (a handle) in place of a board net.
const HANDLES: &str = "\
let t = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);
let ch = t.ch(1).pwm(out: board.g_h, out_n: board.g_l, dead_time: 95ns..=105ns);
let adc = board.adc1.claim(continuous, min_sample_time: 0.5us);
let cur = adc.ch(1).sense(from: board.i_a, bandwidth: 2kHz, alias_margin: 20dB);
";

#[test]
fn a_task_reads_every_parameter_type_of_the_esc_forms() {
    let extra = format!(
        "{HANDLES}\
         task probe(s: Sensor<auto>, r: Latest<DqRef>, p: Saturating<Pwm3>, q: Saturating<Pwm>, \
         b: Pwm, c: &ResetCause) {{ }}\n"
    );
    let items = program(&extra).unwrap_or_else(|e| panic!("{e:?}"));
    let t = items
        .tasks
        .iter()
        .find(|t| t.name == sym("probe"))
        .expect("probe");
    let got: Vec<(&str, &ParamTy)> = t.params.iter().map(|p| (p.name.as_str(), &p.ty)).collect();
    assert_eq!(
        got,
        [
            ("s", &ParamTy::Sensor(sym("auto"))),
            ("r", &ParamTy::Latest(sym("DqRef"))),
            ("p", &ParamTy::Saturating(sym("Pwm3"))),
            ("q", &ParamTy::Saturating(sym("Pwm"))),
            ("b", &ParamTy::Pwm),
            ("c", &ParamTy::ResetCause),
        ]
    );
}

#[test]
fn a_run_names_let_handles_and_board_nets_in_parameter_order() {
    let extra = format!(
        "{HANDLES}\
         task probe(s: Sensor<auto>, b: Pwm, c: &ResetCause) {{ }}\n\
         run probe(cur, ch, &cause) every 1ms budget 20us;\n"
    );
    let items = program(&extra).unwrap_or_else(|e| panic!("{e:?}"));
    let r = items
        .runs
        .iter()
        .find(|r| r.task == sym("probe"))
        .expect("run probe");
    assert_eq!(
        r.args,
        [
            RunArg::Handle(sym("cur")),
            RunArg::Handle(sym("ch")),
            RunArg::Handle(sym("cause")),
        ]
    );
    // the blinky run still names its net
    let b = items
        .runs
        .iter()
        .find(|r| r.task == sym("blink"))
        .expect("blink");
    assert_eq!(b.args, [RunArg::Net(sym("led"))]);
}

#[test]
fn a_run_handle_that_no_let_declares_is_unresolved() {
    let extra = format!(
        "{HANDLES}task probe(s: Sensor<auto>) {{ }}\nrun probe(nope) every 1ms budget 20us;\n"
    );
    match program(&extra) {
        Err(FrontFailure::User(ds)) => {
            let text = format!("{ds:?}");
            assert!(text.contains("nope"), "{text}");
        }
        other => panic!("want a finding for `nope`, got {other:?}"),
    }
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s)
}

// quartzite 22.2: `adc1.eos -> run t(..) deadline d budget b;` is released by the converter's event; its
// period is the trigger route's, here the tim1 update at 20kHz (ticket ~GQPSGPN).
const EVENT_LETS: &str = "\
let t = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);
let adc1 = board.adc1.claim(trigger: t.update, min_sample_time: 0.5us);
task probe() { }
";

#[test]
fn an_event_run_takes_its_period_from_the_trigger_route() {
    let extra = format!("{EVENT_LETS}adc1.eos -> run probe() deadline 40us budget 18us;\n");
    let items = program(&extra).unwrap_or_else(|e| panic!("{e:?}"));
    let r = items
        .runs
        .iter()
        .find(|r| r.task == sym("probe"))
        .expect("run probe");
    assert_eq!(r.event, Some((sym("adc1"), sym("eos"))));
    assert_eq!(r.every_s.to_canonical(), "0.00005");
    assert_eq!(r.deadline_s.to_canonical(), "0.00004");
}

#[test]
fn an_event_run_needs_a_triggered_converter_and_a_known_event() {
    for (lets, run, want) in [
        (
            EVENT_LETS,
            "adc1.nonsense -> run probe() deadline 40us budget 18us;",
            "nonsense",
        ),
        (
            EVENT_LETS,
            "nope.eos -> run probe() deadline 40us budget 18us;",
            "nope",
        ),
    ] {
        match program(&format!("{lets}{run}\n")) {
            Err(FrontFailure::User(ds)) => {
                let text = format!("{ds:?}");
                assert!(text.contains(want), "{text}");
            }
            other => panic!("want a finding naming `{want}`, got {other:?}"),
        }
    }
}

#[test]
fn a_run_may_name_a_shared_item_as_a_handle() {
    // the item is built (its value is evaluated, ticket ~8BBB3TS); no `name_unresolved`
    let extra = "layout Ref { a: u8 }\nshared refs: Ref = Ref(a: 0);\n\
                 task probe(r: Latest<Ref>) { }\nrun probe(refs) every 1ms budget 20us;\n";
    match program(extra) {
        Ok(items) => assert!(
            items.unbuilt.iter().all(|r| r.form != "shared") && items.shared.len() == 1,
            "{items:?}"
        ),
        other => panic!("want the program checked with its shared built, got {other:?}"),
    }
}

// ticket ~8BBB3TS (N14-Q291): a `Latest<T>` parameter binds a `shared` of type `T`; a `shared` of
// another type is `R25301 kind_mismatch` at the run line.
#[test]
fn a_latest_parameter_bound_to_a_shared_of_another_type_is_a_kind_mismatch() {
    let extra = "layout Ref { a: u8 }\nlayout Other { b: u8 }\nshared refs: Other = Other(b: 0);\n\
                 task probe(r: Latest<Ref>) { }\nrun probe(refs) every 1ms budget 20us;\n";
    match program(extra) {
        Err(FrontFailure::User(ds)) => {
            let text = format!("{} {:?}", ds[0].code(), ds[0]);
            assert!(text.contains("R25301"), "{text}");
            assert!(text.contains("Other") && text.contains("Ref"), "{text}");
        }
        other => panic!("want R25301, got {other:?}"),
    }
}

// quartzite 5.1a rule 8 (ruling H-Q6): a sample starts at its trigger, so a claim has no `offset:`.
#[test]
fn an_offset_on_a_converter_claim_is_refused() {
    let lets = "\
let t = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);
let adc1 = board.adc1.claim(trigger: t.update, offset: 200ns, min_sample_time: 0.5us);
";
    match program(lets) {
        Err(FrontFailure::User(ds)) => {
            let text = format!("{ds:?}");
            assert!(text.contains("offset"), "{text}");
            assert!(text.contains("a sample starts at its trigger"), "{text}");
        }
        other => panic!("want a refusal of `offset:`, got {other:?}"),
    }
}
