//! The solved values of the PWM takes (quartzite 5.1a rules 1, 4, 6, 7, 9 and 10; decisions
//! N14-Q284 to N14-Q289), and the refusals a `let` line raises.

mod common;

use quartzite_front::{
    Board, FactDb, File, FrontFailure, Items, LetValue, PwmChannel, PwmTake, bind_board,
    check_program, compile_facts,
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

const TAKE: &str = "let t = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);\n";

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
    let items = program("let t = board.tim1.take(at: 1kHz +/- 0.0%, count: .edge);\n")
        .unwrap_or_else(|e| panic!("{e:?}"));
    let t = timer(&items);
    assert_eq!((t.psc, t.arr, t.rcr), (3, 42_499, 0));
    assert_eq!(t.hz, Exact::from_int(1_000));
}
