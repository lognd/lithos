//! Stage 3, the context graph (package WP-M1; rows 86 to 89 of `docs/notes/slice2_plan.md`).
//!
//! Every test builds its inputs through stages 0 to 2 of `quartzite-front` from the from-source case
//! `e2e/blinky` (29.5.7): its fact files, its board carry and `examples/blinky/blinky/blinky.qz`, the last
//! edited in memory where a row needs another program.

use std::path::{Path, PathBuf};

use quartzite_front::{
    Board, Checked, FactDb, File, FrontFailure, bind_board, check_program, compile_facts,
};
use quartzite_mid::{
    Context, ContextKind, Graph, MidFailure, Release, Taken, UNCHECKED_SLICE_2, context_graph,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::{Code, Diagnostic, Symbol};

const BLINKY: &str = "examples/blinky/blinky/blinky.qz";

fn repo_root() -> PathBuf {
    quartzite_corpus::root().join("../../..")
}

fn read(rel: &str) -> Vec<u8> {
    let p = repo_root().join(rel);
    std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Stages 0 to 2 for `e2e/blinky`, with the program text replaced by `source` when given.
fn front(source: Option<&str>) -> (Result<Checked, FrontFailure>, Board, FactDb) {
    let case = quartzite_corpus::root().join("e2e/blinky");
    let st = quartzite_corpus::read_source(Path::new(&case)).expect("e2e/blinky/source.toml");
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
    let text = match source {
        Some(s) => s.as_bytes().to_vec(),
        None => read(&st.sources[0]),
    };
    let files = [File {
        path: BLINKY,
        bytes: &text,
    }];
    let checked = check_program(&Symbol::new(st.program.as_str()), &files, &board, &facts);
    (checked, board, facts)
}

fn blinky_graph() -> Graph {
    let (checked, board, facts) = front(None);
    let checked = checked.expect("blinky.qz checks");
    context_graph(&checked, &board, &facts).expect("blinky's context graph")
}

fn blinky_with(from: &str, to: &str) -> String {
    let text = String::from_utf8(read(BLINKY)).expect("UTF-8");
    assert!(text.contains(from), "blinky.qz holds `{from}`");
    text.replacen(from, to, 1)
}

fn codes(ds: &[Diagnostic]) -> Vec<Code> {
    ds.iter().map(Diagnostic::code).collect()
}

fn code(s: &str) -> Code {
    s.parse().expect("a code")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s)
}

fn ctx(
    name: &str,
    kind: ContextKind,
    level: Option<u32>,
    vector: Option<&str>,
    dispatched_by: Option<&str>,
    releases: Vec<Release>,
) -> Context {
    Context {
        name: sym(name),
        kind,
        level,
        vector: vector.map(sym),
        dispatched_by: dispatched_by.map(sym),
        releases,
    }
}

fn taken(resource: &str, demander: &str, extent: Option<(u64, u64)>) -> Taken {
    Taken {
        resource: sym(resource),
        demander: sym(demander),
        extent,
    }
}

/// The extent `[base, end of the last register)` the fact compiler gives a peripheral.
fn extent_of(facts: &FactDb, name: &str) -> (u64, u64) {
    facts
        .peripheral(&sym(name))
        .unwrap_or_else(|| panic!("peripheral {name}"))
        .extent
}

// Row 86: 3.3 of the plan, the unit order and names of 29.5.5 (N14-Q249), Rule T (20.0), the ledger order of
// 29.5.5 (N14-Q250), the `runtime:` line of G.0c.
#[test]
fn blinky_graph_has_its_contexts_levels_and_taken_resources() {
    let (checked, board, facts) = front(None);
    let g = context_graph(&checked.expect("blinky.qz checks"), &board, &facts).expect("graph");

    let want = vec![
        ctx("boot", ContextKind::Boot, None, None, None, vec![]),
        ctx(
            "rt.expiry",
            ContextKind::Expiry,
            Some(0),
            Some("tim7"),
            None,
            vec![],
        ),
        ctx(
            "rt.tick",
            ContextKind::Tick,
            Some(1),
            Some("tim6"),
            None,
            vec![Release {
                context: sym("ctx.blink"),
                every_ticks: 500,
            }],
        ),
        ctx(
            "rt.dispatch.0",
            ContextKind::Dispatch,
            Some(2),
            Some("pendsv"),
            None,
            vec![],
        ),
        ctx(
            "ctx.blink",
            ContextKind::Task,
            None,
            None,
            Some("rt.dispatch.0"),
            vec![],
        ),
        ctx("rt.panic", ContextKind::Panic, None, None, None, vec![]),
    ];
    assert_eq!(g.contexts(), want.as_slice());

    let flash_if = extent_of(&facts, "flash_if");
    let want_taken = vec![
        // the `runtime` entries in the key order of 20.4
        taken("tim6", "tick", Some(extent_of(&facts, "tim6"))),
        taken("tim6", "tick", None),
        taken("pendsv", "dispatch", None),
        taken("spare(0)", "dispatch", None),
        taken("spare(1)", "dispatch", None),
        taken("spare(2)", "dispatch", None),
        taken("spare(3)", "dispatch", None),
        taken("tim7", "budget_timer", Some(extent_of(&facts, "tim7"))),
        taken("tim7", "budget_timer", None),
        taken("art_i", "cache", Some(flash_if)),
        taken("art_d", "cache", Some(flash_if)),
        // the program's takes in source order: the port of `board.led` (pa5)
        taken("gpioa", "ctx.blink", Some(extent_of(&facts, "gpioa"))),
        // the root
        taken("iwdg", "root", Some(extent_of(&facts, "iwdg"))),
        // the blocks the generated code writes for the rows above, in the order first needed
        taken("rcc", "tick", Some(extent_of(&facts, "rcc"))),
        taken("nvic", "tick", Some(extent_of(&facts, "nvic"))),
        taken("scb", "dispatch", Some(extent_of(&facts, "scb"))),
        // the clock floor item: the blocks of its `apply` list (N14-Q258); `rcc` is a row already,
        // and `flash_if` is a row by name though the cache rows hold its extent
        taken("pwr", "clock", Some(extent_of(&facts, "pwr"))),
        taken("flash_if", "clock", Some(extent_of(&facts, "flash_if"))),
    ];
    assert_eq!(g.taken(), want_taken.as_slice());

    assert_eq!(
        g.ledger_line(),
        "runtime: tick, 1 level, monitor, supervision"
    );
}

// Row 87: a task reaches hardware only through its parameters (20.1, rule 11). Stage 2 keeps the
// statement as `Stmt::BoardPath` and stage 3 raises the code, the stage CODES.md gives it (N14-L416).
#[test]
fn a_task_that_names_board_directly_is_q34018() {
    let src = blinky_with("led.set(on);", "board.led.set(on);");
    let (checked, board, facts) = front(Some(&src));
    let c = checked.expect("stage 2 accepts the statement; Q34018 is a stage 3 code");
    let ds = match context_graph(&c, &board, &facts) {
        Err(MidFailure::User(ds)) => ds,
        other => panic!("stage 3 gave {:?}", other.map(|g| g.ledger_line())),
    };
    assert_eq!(codes(&ds), vec![code("Q34018")], "{ds:#?}");
    let d = format!("{:?}", ds[0]);
    assert!(d.contains(r#"("r", "led")"#), "{d}");
}

// Row 88: an entry a construct needs and the program did not write is `Q34401`, one per entry (20.0 rule 2).
#[test]
fn a_missing_runtime_entry_is_q34401() {
    let mut src = blinky_with("    tick: periodic(board.tim6, at: 1kHz),\n", "");
    src = src.replacen(
        "    budget_timer: board.tim7, // execution-time monitor (20.4)\n",
        "",
        1,
    );
    assert!(!src.contains("tick:") && !src.contains("budget_timer:"));
    let (checked, board, facts) = front(Some(&src));
    let checked = checked.expect("stage 2 does not need a tick");
    match context_graph(&checked, &board, &facts) {
        Err(MidFailure::User(ds)) => {
            assert_eq!(codes(&ds), vec![code("Q34401"), code("Q34401")]);
        }
        other => panic!("stage 3 gave {:?}", other.map(|g| g.ledger_line())),
    }

    // the dispatch pool is an entry too: three entries missing, three diagnostics
    let src = src.replacen(
        "    dispatch: [board.pendsv, board.spare(0), board.spare(1), board.spare(2), board.spare(3)],\n",
        "",
        1,
    );
    let (checked, board, facts) = front(Some(&src));
    match context_graph(&checked.expect("checks"), &board, &facts) {
        Err(MidFailure::User(ds)) => assert_eq!(codes(&ds), vec![code("Q34401"); 3]),
        other => panic!("stage 3 gave {:?}", other.map(|g| g.ledger_line())),
    }
}

// Row 89: rule 2 of section 4 of the plan; the names of 29.5.5 (N14-Q252), in that order. The want
// list is read from the spec paragraph, not restated here, so the code's list and the normative one
// cannot drift apart unseen (ticket ~G1W6MVX): the backticked names outside parentheses between "The
// list of slice 2, in this order:" and the sentence's end.
#[test]
fn the_unchecked_list_is_exactly_this() {
    let g = blinky_graph();
    let want = spec_unchecked_list();
    assert_eq!(want.len(), 22, "29.5.5 names twenty-two checks: {want:?}");
    assert_eq!(g.unchecked(), want.as_slice());
    assert_eq!(g.unchecked(), UNCHECKED_SLICE_2);
}

/// The unchecked list of 29.5.5 as the spec writes it.
fn spec_unchecked_list() -> Vec<&'static str> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "../../../docs/spec/quartzite/05_build_policy_and_semantics/\
         s29_compiler_pipeline_stages_what_each_ir_feels_like/02_29_5_toolchain_contracts.md",
    );
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .leak();
    let head = "The list of slice 2, in this order: ";
    let at = text.find(head).expect("29.5.5 states the list") + head.len();
    let mut out = Vec::new();
    let (mut depth, mut open) = (0u32, None);
    for (k, ch) in text[at..].char_indices() {
        match ch {
            '(' if open.is_none() => depth += 1,
            ')' if open.is_none() => depth -= 1,
            '`' => match open.take() {
                None => open = Some(k + 1),
                Some(o) if depth == 0 => out.push(&text[at + o..at + k]),
                Some(_) => {}
            },
            '.' if depth == 0 && open.is_none() => break,
            _ => {}
        }
    }
    out
}
