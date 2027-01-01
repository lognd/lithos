//! Stage 3 for a real PWM + ADC event-run program (quartzite 22.2, ticket ~GQPSGPN): the blinky
//! program with a `tim1` claim, a triggered `adc1` claim and `adc1.eos -> run` lines, built through
//! stages 0 to 2 on the G4 fixture facts and the `sensor_board` rev b carry with its timer nets.
//! The context graph must hold one `rt.adc1.eos` event context on the `ADC1_2` vector with one release
//! per `-> run` entry.

use std::path::{Path, PathBuf};

use quartzite_front::{Board, FactDb, File, bind_board, check_program, compile_facts};
use quartzite_mid::{Context, ContextKind, Graph, Release, context_graph};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;

const G4: &str = "conformance/quartzite/_fixtures/g4";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const BLINKY: &str = "examples/blinky/blinky/blinky.qz";

mod pwm_board {
    use regolith_carry::{Carry, SectionName, Value};

    /// The nets added before and after `led` of `sensor_board` rev b, in key order: one bridge channel
    /// behind gate nets, the second channel wired directly, and the third channel's main output.
    const BEFORE: &str = "g_h: { members: [{ pin: q1.g }], type: push_pull }, \
        g_l: { members: [{ pin: q2.g }], type: push_pull }";
    const AFTER: &str = "other: { members: [{ pin: r1.p1 }], type: push_pull }, \
        pwm_h: { members: [{ as: tim1.ch1, pin: u2.pa8 }], type: push_pull }, \
        pwm_l: { members: [{ as: tim1.ch1n, pin: u2.pb13 }], type: push_pull }, \
        three: { members: [{ as: tim1.ch3, pin: u2.pa10 }], type: push_pull }, \
        two: { members: [{ as: tim1.ch2, pin: u2.pa9 }], type: push_pull }, \
        two_n: { members: [{ as: tim1.ch2n, pin: u2.pb14 }], type: push_pull }";

    const ROLES: &str =
        "{ br: { gate_hi[0]: [g_h], gate_lo[0]: [g_l], pwm_hi[0]: pwm_h, pwm_lo[0]: pwm_l } }";

    /// The `nets:` map of `text` with the timer nets around it, in key order.
    fn nets_with_pwm(text: &str) -> String {
        let nets = text
            .lines()
            .find_map(|l| l.strip_prefix("nets: "))
            .expect("a nets line");
        let led = nets
            .trim()
            .strip_prefix('{')
            .and_then(|n| n.strip_suffix('}'))
            .expect("a map")
            .trim();
        format!("{{ {BEFORE}, {led}, {AFTER} }}")
    }

    /// The sense chain `i_a`, as `cup check` writes it: it ends at `adc1.ch(1)`.
    const SENSE: &str = "{ i_a: { adc: { block: adc1, channel: 1, net: so_a, pin: mcu.pa0 }, in_modes: [drive], plant: drive_a, quantity: Current, stages: { adc: { function: adc1.ch, parts: [mcu], pins: [mcu.pa0] } }, unchecked: [h1] } }";

    /// `carry` with the PWM nets and roles, sealed again.
    pub fn with_pwm(mut carry: Carry, text: &str) -> Carry {
        let nets = nets_with_pwm(text);
        let mut values = carry.values().expect("values").clone();
        values.insert("nets", Value::parse(&nets).expect("the nets"));
        values.insert("roles", Value::parse(ROLES).expect("the roles"));
        values.insert("sense_chain", Value::parse(SENSE).expect("the chains"));
        carry.set_section(SectionName::Values, Some(values));
        carry.seal();
        carry
    }
}

fn repo(rel: &str) -> PathBuf {
    quartzite_corpus::root().join("../../..").join(rel)
}

/// The G4 facts and the board of the fixture carry with its timer nets.
fn world() -> (FactDb, Board) {
    let files: Vec<(String, Vec<u8>)> = std::fs::read_dir(repo(G4))
        .expect("the g4 fixtures")
        .map(|e| {
            let p = Path::new(G4).join(e.expect("an entry").file_name());
            let bytes = std::fs::read(repo(&p.display().to_string())).expect("a fact file");
            (p.display().to_string(), bytes)
        })
        .collect();
    let refs: Vec<File<'_>> = files
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    let facts = compile_facts(&refs).expect("the g4 facts compile");
    let text = std::fs::read_to_string(repo(CARRY)).expect("the fixture carry");
    let carry = parse(text.as_bytes(), KindRegistry::builtin(), &[PROFILE_V1]).expect("accepted");
    let carry = pwm_board::with_pwm(carry, &text);
    let board = bind_board(&Symbol::new("board"), &carry, &facts).expect("the board binds");
    (facts, board)
}

/// Blinky with `extra` appended and the watchdog watching `watched` besides `blink` (21.4).
fn program_text(extra: &str, watched: &[&str]) -> String {
    let src = std::fs::read_to_string(repo(BLINKY)).expect("blinky");
    let watch: String = std::iter::once("blink")
        .chain(watched.iter().copied())
        .map(|t| format!("watch {t};"))
        .collect::<Vec<_>>()
        .join(" ");
    let src = src.replacen("watch blink;", &watch, 1);
    assert!(src.contains(&watch), "blinky.qz holds `watch blink;`");
    format!("{src}\n{extra}")
}

/// The context graph of blinky with `extra` appended: the PWM and ADC claims, their tasks and runs.
fn graph_with(extra: &str, watched: &[&str]) -> Graph {
    let (facts, board) = world();
    let src = program_text(extra, watched);
    let prog = [File {
        path: BLINKY,
        bytes: src.as_bytes(),
    }];
    let checked = check_program(&Symbol::new("blinky"), &prog, &board, &facts)
        .unwrap_or_else(|e| panic!("{e:?}"));
    context_graph(&checked, &board, &facts).unwrap_or_else(|e| panic!("{e:?}"))
}

const CLAIMS: &str = "\
let t = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);
let adc1 = board.adc1.claim(trigger: t.update, min_sample_time: 0.5us);
task current() { }
task watch_v() { }
";

fn event_of(g: &Graph) -> &Context {
    let mut it = g.contexts().iter().filter(|c| c.kind == ContextKind::Event);
    let c = it.next().expect("an event context");
    assert!(
        it.next().is_none(),
        "one event context for one converter event"
    );
    c
}

fn release(name: &str) -> Release {
    Release {
        context: Symbol::new(name),
        every_ticks: 1,
    }
}

#[test]
fn an_event_run_builds_the_converter_event_context_on_its_vector() {
    let g = graph_with(
        &format!("{CLAIMS}adc1.eos -> run current() deadline 40us budget 18us;\n"),
        &["current"],
    );
    let e = event_of(&g);
    assert_eq!(e.name, Symbol::new("rt.adc1.eos"));
    assert_eq!(e.vector, Some(Symbol::new("adc1_2")));
    assert_eq!(e.dispatched_by, None);
    assert_eq!(e.releases, vec![release("ctx.current")]);
    // the task is a context of its own and the tick releases only the periodic run
    let tick = g
        .contexts()
        .iter()
        .find(|c| c.kind == ContextKind::Tick)
        .expect("the tick");
    assert!(
        tick.releases
            .iter()
            .all(|r| r.context != Symbol::new("ctx.current")),
        "{:?}",
        tick.releases
    );
    assert!(
        g.contexts()
            .iter()
            .any(|c| c.name == Symbol::new("ctx.current"))
    );
}

#[test]
fn each_event_run_entry_adds_one_release_to_the_same_event_context() {
    let g = graph_with(
        &format!(
            "{CLAIMS}adc1.eos -> run current() deadline 40us budget 18us;\n\
         adc1.eos -> run watch_v() deadline 40us budget 4us;\n"
        ),
        &["current", "watch_v"],
    );
    let e = event_of(&g);
    assert_eq!(e.name, Symbol::new("rt.adc1.eos"));
    assert_eq!(
        e.releases,
        vec![release("ctx.current"), release("ctx.watch_v")]
    );
}

#[test]
fn the_event_context_sits_above_the_tick_level() {
    let g = graph_with(
        &format!("{CLAIMS}adc1.eos -> run current() deadline 40us budget 18us;\n"),
        &["current"],
    );
    let level_of = |k: ContextKind| {
        g.contexts()
            .iter()
            .find(|c| c.kind == k)
            .and_then(|c| c.level)
            .expect("a level")
    };
    assert_eq!(
        level_of(ContextKind::Event),
        level_of(ContextKind::Tick) + 1
    );
}
