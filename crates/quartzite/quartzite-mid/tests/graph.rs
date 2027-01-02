//! Stage 3, the context graph (package WP-M1; rows 86 to 89 of the slice 2 plan).
//!
//! Every test builds its inputs through stages 0 to 2 of `quartzite-front` from the from-source case
//! `e2e/blinky` (29.5.7): its fact files, its board carry and `examples/blinky/blinky/blinky.qz`, the last
//! edited in memory where a row needs another program.

use std::path::{Path, PathBuf};

use quartzite_front::{
    Board, Checked, FactDb, File, FrontFailure, bind_board, check_program, compile_facts,
};
use quartzite_mid::{
    Context, ContextKind, Graph, MidDefect, MidFailure, Release, Taken, UNCHECKED_SLICE_2,
    context_graph,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::{Code, Diagnostic, Registry, Symbol, render_json, render_text};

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
    front_over(&|_, b| b, source)
}

/// As [`front`], each fact file's bytes passed through `edit` with its path first.
fn front_over(
    edit: &dyn Fn(&str, Vec<u8>) -> Vec<u8>,
    source: Option<&str>,
) -> (Result<Checked, FrontFailure>, Board, FactDb) {
    let case = quartzite_corpus::root().join("e2e/blinky");
    let st = quartzite_corpus::read_source(Path::new(&case)).expect("e2e/blinky/source.toml");
    let fact_bytes: Vec<Vec<u8>> = st.facts.iter().map(|f| edit(f, read(f))).collect();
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
        // the program's claims in source order: the port of `board.led` (pa5)
        taken("gpioa", "ctx.blink", Some(extent_of(&facts, "gpioa"))),
        // the watchdog
        taken("iwdg", "watchdog", Some(extent_of(&facts, "iwdg"))),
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
    // The whole path, and the parameter the run line already binds it to (finding E11 of
    // ~04Y1TJR).
    assert!(d.contains(r#"("r", "`board.led`")"#), "{d}");
    assert!(d.contains("write `led` in place of `board.led`"), "{d}");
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
    // E10 of slice 3 plan 3.3 as N14-Q264 edits it: the `tick:` entry alone deleted is one
    // `Q34401 runtime_entry_missing` (the one code of H3) at the run line, naming the entry.
    let only_tick = blinky_with("    tick: periodic(board.tim6, at: 1kHz),\n", "");
    let (checked, board, facts) = front(Some(&only_tick));
    match context_graph(&checked.expect("checks"), &board, &facts) {
        Err(MidFailure::User(ds)) => {
            assert_eq!(codes(&ds), vec![code("Q34401")], "{ds:#?}");
            let reg = Registry::builtin();
            let j = render_json(&ds[0], reg).expect("registered");
            let run = line_of(&only_tick, "run blink");
            assert_eq!(
                (j["span"]["file"].as_str(), j["span"]["line"].as_u64()),
                (Some(BLINKY), Some(run)),
                "{j}"
            );
            let m = j["message"].as_str().unwrap_or_default();
            assert!(m.contains("`tick`"), "{m}");
        }
        other => panic!("stage 3 gave {:?}", other.map(|g| g.ledger_line())),
    }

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
    assert_eq!(want.len(), 26, "29.5.5 names twenty-six checks: {want:?}");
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

/// The 1-based number of the first line of `src` that starts with `head`.
fn line_of(src: &str, head: &str) -> u64 {
    let i = src
        .lines()
        .position(|l| l.starts_with(head))
        .unwrap_or_else(|| panic!("no line starts `{head}`"));
    u64::try_from(i + 1).expect("line")
}

/// Stage 3 over `src` (and the fact files through `edit`): the user diagnostics, or what else came.
fn graph_over(
    edit: &dyn Fn(&str, Vec<u8>) -> Vec<u8>,
    src: &str,
) -> Result<Vec<Diagnostic>, String> {
    let (checked, board, facts) = front_over(edit, Some(src));
    let c = checked.map_err(|e| format!("stages 0 to 2 refused: {e:?}"))?;
    match context_graph(&c, &board, &facts) {
        Err(MidFailure::User(ds)) => Ok(ds),
        Err(MidFailure::Defect(d)) => Err(format!("a tool defect: {d}")),
        Ok(g) => Err(format!("accepted: {}", g.ledger_line())),
    }
}

fn graph_of(src: &str) -> Result<Vec<Diagnostic>, String> {
    graph_over(&|_, b| b, src)
}

/// Template text a row prints as written, for the user to fill: not a placeholder of the printer.
const LITERAL_IN_TEMPLATE: [&str; 1] = ["<yyyy-mm-dd>"];

/// The `<name>` placeholders of a registry template.
fn placeholders(template: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = template;
    while let Some(i) = rest.find('<') {
        rest = &rest[i + 1..];
        let Some(j) = rest.find('>') else { break };
        let inner = &rest[..j];
        let ok = inner.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && inner
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || " _-,".contains(c));
        let p = format!("<{inner}>");
        if ok && !LITERAL_IN_TEMPLATE.contains(&p.as_str()) {
            out.push(p);
        }
    }
    out
}

/// Every finding of rule D1 (slice 3 plan 3.3) on one diagnostic over the source `src`.
fn judge(d: &Diagnostic, src: &str) -> Vec<String> {
    let reg = Registry::builtin();
    let Some(row) = reg.get(d.code()) else {
        return vec![format!("{} is not registered", d.code())];
    };
    let mut bad = Vec::new();
    match render_text(d, reg) {
        Ok(t) if t.starts_with(&format!("{} {}: ", d.code(), row.slug())) => {}
        Ok(t) => bad.push(format!("text does not start `<code> <slug>: `: {t}")),
        Err(e) => bad.push(format!("render_text: {e}")),
    }
    let Ok(j) = render_json(d, reg) else {
        bad.push("render_json refused".to_owned());
        return bad;
    };
    let message = j["message"].as_str().unwrap_or_default();
    for p in placeholders(row.template()) {
        if message.contains(&p) {
            bad.push(format!("placeholder {p} left in: {message}"));
        }
    }
    let span = &j["span"];
    if span.is_null() {
        bad.push("no span".to_owned());
        return bad;
    }
    let (file, line, col) = (
        span["file"].as_str().unwrap_or_default(),
        span["line"].as_u64().unwrap_or(0),
        span["col"].as_u64().unwrap_or(0),
    );
    let lines: Vec<&str> = src.split('\n').collect();
    let inside = file == BLINKY
        && usize::try_from(line)
            .ok()
            .filter(|l| (1..=lines.len()).contains(l))
            .is_some_and(|l| {
                usize::try_from(col).is_ok_and(|k| (1..=lines[l - 1].len() + 1).contains(&k))
            });
    if !inside {
        bad.push(format!("span {file}:{line}:{col} lies outside {BLINKY}"));
    }
    bad
}

// Row 126 of slice 3 plan section 7 D (E12): deleting `watch blink;` is one `Q37210
// task_not_watched` at the run line of the task no `watch` names, rendered whole.
#[test]
fn a_released_task_no_leaf_names_is_q37210() {
    let src = blinky_with("{ watch blink; }", "{ }");
    let ds = graph_of(&src).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(codes(&ds), vec![code("Q37210")], "{ds:#?}");
    let bad = judge(&ds[0], &src);
    assert!(bad.is_empty(), "{bad:#?}");
    let j = render_json(&ds[0], Registry::builtin()).expect("registered");
    assert_eq!(
        j["span"]["line"].as_u64(),
        Some(line_of(&src, "run blink")),
        "{j}"
    );
    let m = j["message"].as_str().unwrap_or_default();
    assert!(m.contains("`blink`"), "{m}");
}

// Row 127 of slice 3 plan section 7 D (rules D1, D2): one input per code stage 3 raises; one
// diagnostic, rendered whole, at a place inside the program.
/// One case of row 127: its name, the code it must raise, the source and what stage 3 gave.
type GraphCase = (
    &'static str,
    &'static str,
    String,
    Result<Vec<Diagnostic>, String>,
);

#[test]
#[allow(clippy::too_many_lines)] // one case per code stage 3 raises
fn every_user_diagnostic_of_the_graph_renders_with_a_span_and_a_filled_template() {
    let facet_without_caches = |p: &str, b: Vec<u8>| {
        if !Path::new(p)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("qzf"))
        {
            return b;
        }
        let t = String::from_utf8(b).expect("ASCII");
        t.lines()
            .filter(|l| !l.starts_with("caches "))
            .map(|l| l.replacen("cache: [art_i, art_d], ", "", 1))
            .collect::<Vec<_>>()
            .join("\n")
            .into_bytes()
    };
    let run = "run blink(board.led)                              every 500ms budget 20us;";
    let cases: Vec<GraphCase> = {
        let mut v = Vec::new();
        let mut add = |name, c, src: String| {
            let got = graph_of(&src);
            v.push((name, c, src, got));
        };
        add(
            "a task that names the board (E11)",
            "Q34018",
            blinky_with("led.set(on);", "board.led.set(on);"),
        );
        let split = blinky_with(
            "task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }",
            "shared cnt: u8 = 0; \
             task blink(led: Pin[Output], n: shared u8) { static on: bool = false; \
             let v = n.read(); n.write(v); led.set(on); } \
             task clr(n: shared u8) { n.write(0); }",
        )
        .replace(
            "run blink(board.led) ",
            "run clr(cnt) every 100ms budget 20us;\nrun blink(board.led, cnt) ",
        )
        .replace("{ watch blink; }", "{ watch blink; watch clr; }");
        add(
            "a shared object read then written outside one lock (21.1)",
            "Q34134",
            split,
        );
        add(
            "a task watched twice",
            "Q34303",
            blinky_with("{ watch blink; }", "{ watch blink; watch blink; }"),
        );
        add(
            "the tick entry deleted (E10)",
            "Q34401",
            blinky_with("    tick: periodic(board.tim6, at: 1kHz),\n", ""),
        );
        add(
            "the cache entry deleted on a part with caches",
            "Q34401",
            blinky_with(
                "    cache: [art_i, art_d],    // the part's flash-interface caches (20.4)\n",
                "",
            ),
        );
        add(
            "two deadlines and one dispatch vector",
            "Q34403",
            blinky_with(
                "dispatch: [board.pendsv, board.spare(0), board.spare(1), board.spare(2), board.spare(3)],",
                "dispatch: [board.pendsv],",
            )
            .replacen(
                run,
                &format!(
                    "{run}\ntask tock() {{ static n: bool = false; n = not n; }}\nrun tock() every 250ms budget 20us;"
                ),
                1,
            )
            .replacen("{ watch blink; }", "{ watch blink; watch tock; }", 1),
        );
        add(
            "no watchdog line",
            "Q37202",
            blinky_with(
                "watchdog board.iwdg every 250ms startup 1.5s { watch blink; }",
                "",
            ),
        );
        add(
            "no reset cause read",
            "Q37203",
            blinky_with(
                "let cause = board.reset_cause;                                 // consumed at startup (16.2)\n",
                "",
            ),
        );
        add(
            "no watch names the task (E12)",
            "Q37210",
            blinky_with("{ watch blink; }", "{ }"),
        );
        add(
            "one pin passed to two run lines",
            "Q43001",
            blinky_with(
                "run blink(",
                "run blink(board.led) every 250ms budget 20us;\nrun blink(",
            ),
        );
        v
    };
    let mut cases = cases;
    cases.push((
        "an error dropped by an empty arm in a periodic task",
        "Q34123",
        dropping("error(e) => {}"),
        graph_of(&dropping("error(e) => {}")),
    ));
    let mut all = cases;
    let src = blinky_with("cache: [art_i, art_d],", "cache: none,");
    let got = graph_over(&facet_without_caches, &src);
    all.push(("a cache entry on a part without caches", "Q34402", src, got));

    let mut bad: Vec<String> = Vec::new();
    for (name, want, src, got) in &all {
        let ds = match got {
            Ok(ds) => ds,
            Err(e) => {
                bad.push(format!("{name} (want {want}): {e}"));
                continue;
            }
        };
        let cs: Vec<String> = ds.iter().map(|d| d.code().to_string()).collect();
        if cs != [*want] {
            bad.push(format!("{name}: want [{want}], got {cs:?}"));
        }
        for d in ds {
            for b in judge(d, src) {
                bad.push(format!("{name} ({}): {b}", d.code()));
            }
        }
    }

    // Every code literal of `src/graph` has a case here.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/graph");
    for e in std::fs::read_dir(&dir).expect("src/graph") {
        let t = std::fs::read_to_string(e.expect("entry").path()).expect("a source file");
        for w in t.split('"').skip(1).step_by(2) {
            let b = w.as_bytes();
            if b.len() == 6
                && (b[0] == b'Q' || b[0] == b'R')
                && b[1..].iter().all(u8::is_ascii_digit)
                && !all.iter().any(|(_, c, _, _)| c == &w)
            {
                bad.push(format!("{w}: raised by the graph and no case here"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} findings:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// Blinky whose task matches a fn that can fail, with `arm` as the error arm.
fn dropping(arm: &str) -> String {
    let body = format!("match load(1) {{ ok(v) => {{}}, none => {{}}, {arm} }}");
    blinky_with("on = not on;", &format!("on = not on; {body}")).replacen(
        "task blink",
        "error StoreError = Missing | Corrupt;\nfn load(k: u8) -> ?u8!StoreError;\ntask blink",
        1,
    )
}

/// Blinky whose task calls a fn that can fail, with `handler` after the call.
fn catching(handler: &str) -> String {
    blinky_with(
        "on = not on;",
        &format!("on = not on; send(1) catch {handler};"),
    )
    .replacen(
        "task blink",
        "error StoreError = Missing | Corrupt;\nfn send(v: u8) -> void!StoreError;\ntask blink",
        1,
    )
}

#[test]
fn a_catch_that_returns_is_accepted() {
    let src = catching("return");
    let (checked, board, facts) = front(Some(&src));
    let g = context_graph(&checked.expect("checks"), &board, &facts);
    assert!(g.is_ok(), "`catch return` is refused");
}

#[test]
fn an_empty_catch_is_q34123() {
    let got = graph_of(&catching("{}")).expect("the graph");
    assert_eq!(codes(&got), [code("Q34123")]);
}

// An arm that returns, and an arm that takes no error, drop nothing (decisions N14-Q176, N14-M267).
#[test]
fn an_error_arm_that_returns_is_not_an_error_dropped() {
    let src = dropping("error(e) => { return; }");
    let (checked, board, facts) = front(Some(&src));
    let g = context_graph(&checked.expect("checks"), &board, &facts);
    assert!(g.is_ok(), "an arm that returns is refused");
}

// Slice 3 plan finding F5 (decision N14-L428), WP-G: a construct of the program that stage 3 does
// not build is refused with its place, the run line of the period that is no whole number of ticks.
#[test]
fn an_unsupported_form_of_the_graph_carries_its_position() {
    let src = blinky_with("every 500ms", "every 1500us");
    let (checked, board, facts) = front(Some(&src));
    match context_graph(&checked.expect("checks"), &board, &facts) {
        Err(MidFailure::Defect(MidDefect::UnsupportedAt(r))) => {
            let line = u32::try_from(line_of(&src, "run blink")).expect("line");
            assert_eq!((r.span.file.as_str(), r.span.line), (BLINKY, line), "{r}");
            assert!(
                r.to_string().starts_with(&format!("{BLINKY}:{line}:")),
                "{r}"
            );
        }
        other => panic!(
            "not a located refusal: {:?}",
            other.map(|g| g.ledger_line())
        ),
    }
}

// ~4JFPNC2: an item the front reads and carries unbuilt (`const`, `shared`, `fn`) is refused by
// the mid, at its own line, after the graph checks pass.
#[test]
fn an_unbuilt_item_is_refused_by_the_mid_at_its_line() {
    for (form, item) in [
        // an unevaluated `const` (a call of a board method) stays deferred
        ("const", "const x = tim1.ch(1).pwm(max: 88%, i: 0A);"),
        ("shared", "shared on: int<0..=9> = 1 + 2;"),
    ] {
        let mut src = String::from_utf8(read(BLINKY)).expect("UTF-8");
        src = format!("{src}\n{item}\n");
        let (checked, board, facts) = front(Some(&src));
        match context_graph(&checked.expect("checks"), &board, &facts) {
            Err(MidFailure::Defect(MidDefect::UnsupportedAt(r))) => {
                let line = u32::try_from(line_of(&src, item)).expect("line");
                assert_eq!((r.form.as_str(), r.span.line), (form, line), "{r}");
                assert!(r.what.contains("not built"), "{r}");
            }
            other => panic!(
                "{item}: not a located refusal: {:?}",
                other.map(|g| g.ledger_line())
            ),
        }
    }
}

// ~GMDEY6P: an evaluated `const` is built, the mid does not refuse it.
#[test]
fn an_evaluated_const_is_not_refused_by_the_mid() {
    let mut src = String::from_utf8(read(BLINKY)).expect("UTF-8");
    src = format!("{src}\nconst turns: int<1..=32> = 7;\n");
    let (checked, board, facts) = front(Some(&src));
    let g = context_graph(&checked.expect("checks"), &board, &facts)
        .unwrap_or_else(|e| panic!("refused: {e:?}"));
    assert!(!g.ledger_line().contains("const"), "{}", g.ledger_line());
}

// ~4JFPNC2: a `plant` and a `layout` put nothing in an image (a model reference and a type): they
// are carried, reported as not lowered, and do not stop the build.
#[test]
fn a_plant_and_a_layout_are_carried_and_reported_not_lowered() {
    let mut src = String::from_utf8(read(BLINKY)).expect("UTF-8");
    src.push_str("\nlayout Ref { a: u8 }\nplant drive = cuprite:esc_a.drive_a#fit=0;\n");
    let (checked, board, facts) = front(Some(&src));
    let g = context_graph(&checked.expect("checks"), &board, &facts).expect("the graph builds");
    let line = g.ledger_line();
    assert!(
        line.lines()
            .any(|l| l == "carried, not lowered: layout, plant"),
        "{line}"
    );
}

// ~step 2b (N14-L449), step 4a (N14-L452): a `fn` the front typed is built into the image as the
// unit `fn.<name>` and the report names it (it is no longer carried, not lowered); a `fn` the front read and cannot build
// (outside the numeric subset, or typed with a form the mid has no lowering for) is refused at its
// own line with the front's words; the two `fixed<i32, frac: 31>` constants are built.
#[test]
fn a_typed_fn_is_built_and_an_unbuilt_fn_is_refused_at_its_line() {
    let base = String::from_utf8(read(BLINKY)).expect("UTF-8");
    let typed = "fn twice(a: A<fixed<i16, frac: 11>>) -> A<fixed<i32, frac: 11>> { return a + a; }";
    let consts =
        "const inv_sqrt3: fixed<i32, frac: 31> = (1 / sqrt(3)).to(fixed<i32, frac: 31>, .round);";
    let src = format!("{base}\n{consts}\n{typed}\n");
    let (checked, board, facts) = front(Some(&src));
    let g = context_graph(&checked.expect("checks"), &board, &facts)
        .unwrap_or_else(|e| panic!("refused: {e:?}"));
    let line = g.ledger_line();
    assert!(
        line.lines()
            .any(|l| l == "fn twice: built as unit fn.twice, scalar parameters 1, results 1"),
        "{line}"
    );
    assert!(!line.contains("carried, not lowered"), "{line}");
    assert!(!line.contains("const"), "{line}");
    for (item, words) in [
        (
            "fn pick(v: [2]V<fixed<i16, frac: 11>>, i: u8) -> V<fixed<i16, frac: 11>> { return v[i]; }",
            "constant index",
        ),
        (
            "fn spin(a: u8) -> u8 { while a > 0 { } return a; }",
            "no image",
        ),
    ] {
        let src = format!("{base}\n{item}\n");
        let (checked, board, facts) = front(Some(&src));
        match context_graph(&checked.expect("checks"), &board, &facts) {
            Err(MidFailure::Defect(MidDefect::UnsupportedAt(r))) => {
                let line = u32::try_from(line_of(&src, item)).expect("line");
                assert_eq!((r.form.as_str(), r.span.line), ("fn", line), "{r}");
                assert!(r.what.contains(words), "{r}");
            }
            other => panic!(
                "{item}: not a located refusal: {:?}",
                other.map(|g| g.ledger_line())
            ),
        }
    }
}

// ---- ticket ~8BBB3TS: `shared` objects (quartzite 21.1, 29.5.5) ----

const DQ: &str = "layout DqRef { id: A<fixed<i16, frac: 11>>, iq: A<fixed<i16, frac: 11>> }\n";

/// Blinky with `extra` appended, stages 0 to 3.
fn graph_with(extra: &str) -> (String, Result<Graph, MidFailure>) {
    let src = format!(
        "{}\n{extra}\n",
        String::from_utf8(read(BLINKY)).expect("UTF-8")
    );
    let (checked, board, facts) = front(Some(&src));
    let g = context_graph(&checked.expect("checks"), &board, &facts);
    (src, g)
}

#[test]
fn a_shared_object_within_atomic_width_is_built_and_reported() {
    let (_, g) = graph_with(&format!("{DQ}shared refs: DqRef = DqRef(id: 0A, iq: 0A);"));
    let g = g.unwrap_or_else(|e| panic!("refused: {e:?}"));
    let line = g.ledger_line();
    assert!(
        line.lines()
            .any(|l| l == "shared refs: 4 bytes, .bss, one access, writers: none"),
        "{line}"
    );
    assert!(
        !line
            .lines()
            .any(|l| l.starts_with("carried") && l.contains("shared")),
        "{line}"
    );
}

#[test]
fn a_shared_object_wider_than_atomic_width_is_refused_at_its_line() {
    let item = "shared wide: Wide = Wide(a: 0A, b: 0A, c: 0A);";
    let layout = "layout Wide { a: A<fixed<i16, frac: 11>>, b: A<fixed<i16, frac: 11>>, c: A<fixed<i16, frac: 11>> }";
    let (src, g) = graph_with(&format!("{layout}\n{item}"));
    match g {
        Err(MidFailure::Defect(MidDefect::UnsupportedAt(r))) => {
            let line = u32::try_from(line_of(&src, item)).expect("line");
            assert_eq!((r.form.as_str(), r.span.line), ("shared", line), "{r}");
            for words in ["N14-Q248", "masked region", "atomic_width", "48 bits"] {
                assert!(r.what.contains(words), "{words}: {r}");
            }
        }
        other => panic!(
            "not a located refusal: {:?}",
            other.map(|g| g.ledger_line())
        ),
    }
}

#[test]
fn a_shared_initial_value_the_reader_does_not_evaluate_is_refused() {
    let item = "shared n: int<0..=9> = 1 + 2;";
    let (src, g) = graph_with(&format!("{DQ}{item}"));
    match g {
        Err(MidFailure::Defect(MidDefect::UnsupportedAt(r))) => {
            let line = u32::try_from(line_of(&src, item)).expect("line");
            assert_eq!((r.form.as_str(), r.span.line), ("shared", line), "{r}");
            assert!(r.what.contains("not built"), "{r}");
        }
        other => panic!(
            "not a located refusal: {:?}",
            other.map(|g| g.ledger_line())
        ),
    }
}

/// Stages 0 to 6 over blinky with `extra`: the lowered units.
fn lowered_with(extra: &str) -> quartzite_mid::Lowered {
    let src = format!(
        "{}\n{extra}\n",
        String::from_utf8(read(BLINKY)).expect("UTF-8")
    );
    let (checked, board, facts) = front(Some(&src));
    let checked = checked.expect("checks");
    let g = context_graph(&checked, &board, &facts).unwrap_or_else(|e| panic!("refused: {e:?}"));
    quartzite_mid::lower(&checked, &g, &board, &facts).unwrap_or_else(|e| panic!("lower: {e:?}"))
}

#[test]
fn a_zero_shared_object_is_one_aligned_bss_item_of_the_rt_shared_unit() {
    use quartzite_lir::{DataKind, Init, verify_all};
    let out = lowered_with(&format!("{DQ}shared refs: DqRef = DqRef(id: 0A, iq: 0A);"));
    let names: Vec<&str> = out.units.iter().map(|u| u.name.as_str()).collect();
    assert_eq!(names[..2], ["rt.boot", "rt.shared"], "{names:?}");
    let u = &out.units[1];
    assert_eq!(u.context.as_str(), "rt.shared");
    assert!(u.fns.is_empty());
    let [d] = u.data.as_slice() else {
        panic!("{:?}", u.data)
    };
    assert_eq!(d.sym.as_str(), "@rt.shared.refs");
    assert_eq!((d.kind, d.align), (DataKind::Bss, 4));
    assert_eq!(d.init, [Init::Zero(4)]);
    if let Err(r) = verify_all(std::slice::from_ref(u), &[]) {
        panic!("refused: {r:#?}");
    }
}

#[test]
fn a_nonzero_shared_object_is_a_data_item_of_its_mantissas_little_endian() {
    use quartzite_lir::{DataKind, Init};
    // 1 A is 2048 at 11 fraction bits (0x0800), -0.5 A is -1024 (0xFC00)
    let out = lowered_with(&format!(
        "{DQ}shared refs: DqRef = DqRef(id: 1A, iq: -0.5A);\nshared on: bool = true;"
    ));
    let u = out
        .units
        .iter()
        .find(|u| u.name.as_str() == "rt.shared")
        .expect("rt.shared");
    let by = |n: &str| u.data.iter().find(|d| d.sym.as_str() == n).expect(n);
    let refs = by("@rt.shared.refs");
    assert_eq!((refs.kind, refs.align), (DataKind::Data, 4));
    assert_eq!(refs.init, [Init::Bytes(vec![0x00, 0x08, 0x00, 0xFC])]);
    let on = by("@rt.shared.on");
    assert_eq!((on.kind, on.align), (DataKind::Data, 1));
    assert_eq!(on.init, [Init::Bytes(vec![1])]);
}

#[test]
fn a_program_with_no_shared_object_has_no_rt_shared_unit() {
    let out = lowered_with("");
    assert!(out.units.iter().all(|u| u.name.as_str() != "rt.shared"));
}

const TWICE: &str =
    "fn twice(a: A<fixed<i16, frac: 11>>) -> A<fixed<i32, frac: 11>> { return a + a; }";

/// Stages 0 to 6 over blinky whose task `blink` also runs `stmt` first, with `item` after it.
fn lowered_calling(stmt: &str, item: &str) -> Result<quartzite_mid::Lowered, MidFailure> {
    let src = blinky_with(
        "static on: bool = false;",
        &format!("static on: bool = false; {stmt}"),
    );
    let (checked, board, facts) = front(Some(&format!("{src}\n{item}\n")));
    let checked = checked.expect("checks");
    let g = context_graph(&checked, &board, &facts).unwrap_or_else(|e| panic!("refused: {e:?}"));
    quartzite_mid::lower(&checked, &g, &board, &facts)
}

#[test]
fn a_typed_fn_is_one_unit_of_the_image() {
    use quartzite_lir::verify_all;
    let out = lowered_with(TWICE);
    let u = out
        .units
        .iter()
        .find(|u| u.name.as_str() == "fn.twice")
        .expect("the unit fn.twice");
    assert_eq!(u.context.as_str(), "fn.twice");
    let names: Vec<&str> = u.fns.iter().map(|f| f.sym.as_str()).collect();
    assert_eq!(names, ["fn.twice.run"]);
    if let Err(r) = verify_all(std::slice::from_ref(u), &[]) {
        panic!("refused: {r:#?}");
    }
}

#[test]
fn a_body_call_of_a_built_fn_passes_the_scalars_and_one_result_block() {
    use quartzite_lir::{DataKind, Init, print_unit, verify_all};
    // 1.5 A is 3072 at 11 fraction bits
    let out = lowered_calling("let r = twice(1.5A);", TWICE).unwrap_or_else(|e| panic!("{e:?}"));
    let u = out
        .units
        .iter()
        .find(|u| u.name.as_str() == "ctx.blink")
        .expect("ctx.blink");
    let block = u
        .data
        .iter()
        .find(|d| d.sym.as_str() == "ctx.blink.call.0")
        .unwrap_or_else(|| {
            panic!(
                "{:?}",
                u.data.iter().map(|d| d.sym.as_str()).collect::<Vec<_>>()
            )
        });
    assert_eq!((block.kind, block.align), (DataKind::Bss, 4));
    assert_eq!(block.init, [Init::Zero(4)]);
    let text = String::from_utf8(print_unit(u)).expect("text");
    assert!(text.contains("iconst 3072"), "{text}");
    assert!(text.contains("addr @ctx.blink.call.0"), "{text}");
    assert!(text.contains("call @fn.twice.run("), "{text}");
    let callee = out
        .units
        .iter()
        .find(|u| u.name.as_str() == "fn.twice")
        .expect("fn.twice");
    if let Err(r) = verify_all(&[u.clone(), callee.clone()], &[]) {
        panic!("refused: {r:#?}");
    }
}

#[test]
fn a_call_argument_the_mid_cannot_scale_exactly_is_refused_at_the_call() {
    for (stmt, words) in [
        ("let r = twice(1.0001A);", "would round it"),
        ("let r = twice(2V);", "unit `V`"),
        ("let r = twice(20A);", "outside"),
        ("let r = twice(blink_arg);", "not a literal"),
    ] {
        let src = if stmt.contains("blink_arg") {
            "let q = twice(1A); let r = twice(q);"
        } else {
            stmt
        };
        match lowered_calling(src, TWICE) {
            Err(MidFailure::Defect(MidDefect::Unsupported(m))) => {
                assert!(m.contains("the call of `twice`"), "{m}");
                assert!(m.contains(words), "{m}");
            }
            other => panic!("{stmt}: not a refusal: {:?}", other.map(|o| o.units.len())),
        }
    }
}

#[test]
fn a_typed_fn_binds_its_scalar_parameters_at_their_scale() {
    use quartzite_mid::body::FnBind;
    let src = format!(
        "{}\n{TWICE}\n",
        String::from_utf8(read(BLINKY)).expect("UTF-8")
    );
    let (checked, _, _) = front(Some(&src));
    let checked = checked.expect("checks");
    let binds: Vec<FnBind> = checked.items.fns.iter().filter_map(FnBind::of).collect();
    let [b] = binds.as_slice() else {
        panic!("{} binds", binds.len())
    };
    assert_eq!((b.name.as_str(), b.sym.as_str()), ("twice", "fn.twice.run"));
    assert_eq!(b.results, 1);
    let params = b.params.as_ref().expect("scalar parameters");
    assert_eq!(params.len(), 1);
    assert_eq!(params[0].frac, 11);
}

const MIX: &str = "fn mix(v: [2]V<fixed<i16, frac: 11>>) -> AlphaBeta<V<fixed<i16, frac: 11>>> { return AlphaBeta(alpha: v[0], beta: v[1]); }\n\
fn norm(v: AlphaBeta<V<fixed<i16, frac: 11>>>) -> V<fixed<i32, frac: 11>> { return v.alpha + v.beta; }";

/// Ticket E4 (N14-L462): a declared parameter is a scalar, a list or an aggregate, by the names
/// the front flattened it to (`v[0]`, `v.alpha`).
#[test]
fn a_typed_fn_binds_a_list_and_an_aggregate_parameter_by_shape() {
    use quartzite_mid::body::{FnBind, ParamShape};
    let src = format!(
        "{}\n{MIX}\n",
        String::from_utf8(read(BLINKY)).expect("UTF-8")
    );
    let (checked, _, _) = front(Some(&src));
    let checked = checked.expect("checks");
    let binds: Vec<FnBind> = checked.items.fns.iter().filter_map(FnBind::of).collect();
    let by = |n: &str| binds.iter().find(|b| b.name.as_str() == n).expect("a bind");
    let ParamShape::List(list) = &by("mix").shapes.as_ref().expect("shapes")[0] else {
        panic!("not a list")
    };
    assert_eq!(list.len(), 2);
    assert!(list.iter().all(|p| p.frac == 11 && p.unit.is_some()));
    let ParamShape::Aggregate(fields) = &by("norm").shapes.as_ref().expect("shapes")[0] else {
        panic!("not an aggregate")
    };
    let names: Vec<&str> = fields.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["alpha", "beta"]);
    assert!(
        by("norm").params.is_err(),
        "the flat scalar view stays refused"
    );
}

#[test]
fn a_list_and_a_nested_call_result_are_passed_element_and_field_by_field() {
    use quartzite_lir::{print_unit, verify_all};
    let out =
        lowered_calling("let r = norm(mix([1V, 2V]));", MIX).unwrap_or_else(|e| panic!("{e:?}"));
    let u = out
        .units
        .iter()
        .find(|u| u.name.as_str() == "ctx.blink")
        .expect("ctx.blink");
    let text = String::from_utf8(print_unit(u)).expect("text");
    // 1 V and 2 V at 11 fraction bits, then the two fields of the nested result
    assert!(
        text.contains("iconst 2048") && text.contains("iconst 4096"),
        "{text}"
    );
    assert!(
        text.contains("call @fn.mix.run(") && text.contains("call @fn.norm.run("),
        "{text}"
    );
    let mut all: Vec<_> = out
        .units
        .iter()
        .filter(|x| x.name.as_str().starts_with("fn."))
        .cloned()
        .collect();
    all.push(u.clone());
    if let Err(r) = verify_all(&all, &[]) {
        panic!("refused: {r:#?}");
    }
}

// ---- ticket ~ANNFMDM: the startup reset cause held for a body (spec 16.2) ----

/// Blinky whose task `blink` also takes `param`, bound by `arg` on its run line.
fn blink_taking(param: &str, arg: &str) -> String {
    let src = blinky_with(
        "task blink(led: Pin[Output])",
        &format!("task blink(led: Pin[Output], {param})"),
    );
    src.replacen(
        "run blink(board.led)",
        &format!("run blink(board.led, {arg})"),
        1,
    )
}

#[test]
fn a_reset_cause_parameter_is_held_and_the_report_says_it_is_not_latched() {
    let src = blink_taking("c: &ResetCause", "&cause");
    let (checked, board, facts) = front(Some(&src));
    let checked = checked.expect("checks");
    let g = context_graph(&checked, &board, &facts).unwrap_or_else(|e| panic!("refused: {e:?}"));
    assert!(
        g.ledger_line()
            .lines()
            .any(|l| l == "reset cause: not latched (bound, never read)"),
        "{}",
        g.ledger_line()
    );
    let out = quartzite_mid::lower(&checked, &g, &board, &facts)
        .unwrap_or_else(|e| panic!("lower: {e:?}"));
    // the cause is no data: no latch and no extra unit
    assert!(out.units.iter().all(|u| !u.name.as_str().contains("cause")));
}

#[test]
fn a_reset_cause_parameter_bound_to_another_handle_is_refused_by_name() {
    let src = blink_taking("c: &ResetCause", "&t");
    let take = "let t = board.tim1.claim(at: 1kHz +/- 0.0%, count: .edge);";
    let src = src.replacen(
        "let cause = board.reset_cause;",
        &format!("let cause = board.reset_cause;\n{take}"),
        1,
    );
    let (checked, board, facts) = front(Some(&src));
    let checked = checked.expect("checks");
    let g = context_graph(&checked, &board, &facts).unwrap_or_else(|e| panic!("refused: {e:?}"));
    match quartzite_mid::lower(&checked, &g, &board, &facts) {
        Err(MidFailure::Defect(MidDefect::Unsupported(w))) => {
            assert!(
                w.contains("`c`") && w.contains("`t`") && w.contains("no reset cause"),
                "{w}"
            );
        }
        other => panic!("not a named refusal: {:?}", other.map(|l| l.units.len())),
    }
}

/// The blinky program with a second writer `clr` of `cnt` and `body` as the task `blink` on it.
fn shared_cnt_with(blink_body: &str) -> String {
    blinky_with(
        "task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }",
        &format!(
            "shared cnt: u8 = 0; \
             task blink(led: Pin[Output], n: shared u8) {{ static on: bool = false; \
             {blink_body} led.set(on); }} \
             task clr(n: shared u8) {{ n.write(0); }}"
        ),
    )
    .replace(
        "run blink(board.led) ",
        "run clr(cnt) every 100ms budget 20us;\nrun blink(board.led, cnt) ",
    )
    .replace("{ watch blink; }", "{ watch blink; watch clr; }")
}

/// 21.1 (~ZB0H81F): a read then a write of one shared object outside one lock is refused whatever
/// is written; a lock, a write alone and a read alone stay accepted.
#[test]
fn a_write_after_a_read_of_one_object_needs_one_lock() {
    let refused = |body: &str| {
        let got = graph_of(&shared_cnt_with(body)).expect("graph stage runs");
        codes(&got)
    };
    let q = vec![code("Q34134")];
    assert_eq!(refused("let a = n.read(); n.write(0);"), q);
    assert_eq!(refused("let a = n.read(); n.write(a);"), q);
    assert_eq!(refused("if n.read() > 3 { n.write(0); }"), q);
    assert_eq!(refused("let a = n.read(); if on { n.write(1); }"), q);
    for ok in [
        "lock n { n = n + 1; }",
        "n.write(0);",
        "let a = n.read();",
        "lock n { let a = n; n = 0; }",
    ] {
        let got = graph_of(&shared_cnt_with(ok));
        assert!(
            got.as_ref().is_err_and(|e| e.starts_with("accepted:")),
            "{ok}: {got:?}"
        );
    }
}
