//! Rows 83 to 85 of slice 2 plan section 7 F (package WP-F2): the item readers and typing of the
//! slice subset, through `check_program` (IC-QZ), against the G474 fixture set and the sealed
//! `sensor_board` rev b carry of WP-D.

use std::path::{Path, PathBuf};

use quartzite_front::{
    Board, Expr, FactDb, File, FrontDefect, FrontFailure, IdleMode, Init, Items, LetValue, Panic,
    ParamTy, PolicyValue, RunArg, Stmt, Timing, Ty, bind_board, check_program, compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;
use regolith_num::Exact;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// The fact files of `e2e/blinky/source.toml`, in its order (quartzite 16.1b, N14-Q246): the
/// quoted `.qzp` and `.qzf` paths of its `facts` list, read from the case so the two never drift.
fn fact_paths() -> Vec<String> {
    let toml = std::fs::read_to_string(repo_root().join(SOURCE_TOML)).expect("source.toml");
    toml.lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.split('"').next())
        .filter(|p| {
            std::path::Path::new(p)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("qzp") || e.eq_ignore_ascii_case("qzf"))
        })
        .map(str::to_owned)
        .collect()
}
const SOURCE_TOML: &str = "conformance/quartzite/_toolchain/e2e/blinky/source.toml";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const BLINKY: &str = "examples/blinky/blinky/blinky.qz";
const UNSUPPORTED: &str = "conformance/quartzite/_toolchain/src/unsupported";

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The fact base and the board of every test here.
fn world() -> (FactDb, Board) {
    let paths = fact_paths();
    assert!(!paths.is_empty(), "facts of {SOURCE_TOML}");
    let bytes: Vec<(&str, Vec<u8>)> = paths.iter().map(|p| (p.as_str(), read(p))).collect();
    let files: Vec<File<'_>> = bytes
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    let facts = compile_facts(&files).unwrap_or_else(|e| panic!("facts: {e:?}"));
    let carry = parse(&read(CARRY), KindRegistry::builtin(), &[PROFILE_V1])
        .unwrap_or_else(|e| panic!("carry: {e:?}"));
    let board = bind_board(&Symbol::new("board"), &carry, &facts)
        .unwrap_or_else(|e| panic!("board: {e:?}"));
    (facts, board)
}

fn check(path: &str, src: &[u8]) -> Result<Items, FrontFailure> {
    let (facts, board) = world();
    let sources = [File { path, bytes: src }];
    check_program(&Symbol::new("blinky"), &sources, &board, &facts).map(|c| c.items)
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s)
}

fn exact(num: i64, den: i64) -> Exact {
    Exact::ratio(num, den).expect("ratio")
}

// Row 83, rule 1 of plan section 4: each refused-form file of WP-D names its form, at its file,
// line and column, with a plain-words sentence (decision N14-L417).
#[test]
fn each_form_outside_the_subset_is_unsupported_naming_it() {
    let cases = [
        ("stmt_loop.qz", "loop"),
        ("item_const.qz", "const"),
        ("item_fn.qz", "fn"),
        ("item_shared.qz", "shared"),
        ("stmt_while.qz", "while"),
    ];
    let dir = std::fs::read_dir(repo_root().join(UNSUPPORTED)).expect("unsupported dir");
    assert_eq!(dir.count(), cases.len(), "one case per refused-form file");
    for (file, form) in cases {
        let rel = format!("{UNSUPPORTED}/{file}");
        let src = String::from_utf8(read(&rel)).expect("utf-8");
        // an item head the front reads and carries unbuilt (~4JFPNC2) is the mid stage's refusal
        let r = match check(&rel, src.as_bytes()) {
            Err(FrontFailure::Defect(FrontDefect::UnsupportedAt(r))) => r,
            Ok(items) if matches!(form, "const" | "fn" | "shared") => {
                items.unbuilt.into_iter().next().expect("carried unbuilt")
            }
            other => panic!("{file}: not a located refusal: {other:?}"),
        };
        assert_eq!(r.form, form, "{file}");
        assert_eq!(r.span.file, rel, "{file}");
        // the line and column of the form's first occurrence outside a comment
        let (line, col) = src
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.starts_with("//"))
            .find_map(|(i, l)| {
                let code = l.split("//").next().unwrap_or(l);
                code.match_indices(form)
                    .find(|(k, _)| {
                        let before = code[..*k].chars().last();
                        let after = code[k + form.len()..].chars().next();
                        !before.is_some_and(|c| c.is_alphanumeric() || c == '_')
                            && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
                    })
                    .map(|(k, _)| (i + 1, k + 1))
            })
            .expect("the form is in the file");
        assert_eq!(
            (r.span.line as usize, r.span.col as usize),
            (line, col),
            "{file}: {r}"
        );
        assert!(
            r.what.contains(&format!("`{form}")) || r.what.contains(form),
            "{file}: {}",
            r.what
        );
        assert!(
            r.to_string().starts_with(&format!("{rel}:{line}:{col}: ")),
            "{r}"
        );
    }
}

// Row 84: `board.<name>` that is neither a net of the board nor a fact of the part.
#[test]
fn an_unknown_board_name_is_r20201() {
    let src = String::from_utf8(read(BLINKY)).expect("utf-8");
    for (from, to) in [
        ("run blink(board.led)", "run blink(board.lde)"),
        ("periodic(board.tim6,", "periodic(board.tim66,"),
        ("watchdog board.iwdg", "watchdog board.wdg"),
        ("board.spare(3)", "board.spare(9)"),
    ] {
        assert!(src.contains(from), "{from}");
        let bad = src.replace(from, to);
        let Err(FrontFailure::User(diags)) = check(BLINKY, bad.as_bytes()) else {
            panic!("{to}: not a user failure");
        };
        let codes: Vec<String> = diags.iter().map(|d| d.code().to_string()).collect();
        assert_eq!(codes, ["R20201"], "{to}");
    }
}

// Row 85: the `Items` value of plan 3.1, field by field.
#[test]
#[allow(clippy::too_many_lines)]
fn blinky_reads_to_its_typed_items() {
    let items = check(BLINKY, &read(BLINKY)).unwrap_or_else(|e| panic!("{e:?}"));

    // policy: the 14 std entries of 27.5 in order, `task.budget` rewritten in place, then the
    // program's new keys in source order; one counted waiver.
    let p = &items.policy;
    let keys: Vec<&str> = p.entries.iter().map(|e| e.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "task.budget",
            "supervision.watchdog",
            "startup.reset_cause",
            "actuator.safe_state",
            "input.bounce",
            "control.plant_must_be_derived",
            "time.tick_tolerance",
            "fp.contract",
            "fp.ftz",
            "control.residual_splits",
            "const_eval.fuel",
            "lint.naming",
            "lint.error_absorb",
            "lint.loop_bound_is_for",
            "task.deadline",
            "startup.identity",
            "waivers",
        ]
    );
    let from_std: Vec<bool> = p.entries.iter().map(|e| e.from_std).collect();
    assert!(!from_std[0], "task.budget is written by the program");
    assert!(from_std[1..14].iter().all(|b| *b));
    assert!(from_std[14..].iter().all(|b| !*b));
    assert_eq!(p.entries[0].value, PolicyValue::Word(sym("explicit")));
    assert_eq!(p.entries[10].value, PolicyValue::Int(10_000_000));
    assert_eq!(p.entries[14].value, PolicyValue::Word(sym("period")));
    assert_eq!(
        p.entries[15].value,
        PolicyValue::Waived {
            word: sym("unchecked"),
            because: "the board states no identity to compare".to_owned(),
            expires: "2027-12-31".to_owned()
        }
    );
    assert_eq!(p.entries[16].value, PolicyValue::Int(1));
    assert_eq!(p.waivers, 1);
    assert_eq!(p.span.file, BLINKY);
    assert_eq!(p.span.line, 2);

    // runtime: every key resolved against the G474 facts.
    let rt = items.runtime.as_ref().expect("runtime");
    let tick = rt.tick.as_ref().expect("tick");
    assert_eq!(tick.timer, sym("tim6"));
    assert_eq!(tick.hz, Exact::from_int(1000));
    let dispatch: Vec<&str> = rt.dispatch.iter().map(Symbol::as_str).collect();
    assert_eq!(
        dispatch,
        ["pendsv", "spare(0)", "spare(1)", "spare(2)", "spare(3)"]
    );
    assert_eq!(rt.budget_timer, Some(sym("tim7")));
    assert_eq!(rt.stack, Some((sym("sram1"), 0x7000, 0x8000)));
    assert_eq!(rt.frames, Some(sym("sram1")));
    assert_eq!(
        rt.init,
        [
            Init::Zero { kind: sym("bss") },
            Init::Copy {
                kind: sym("data"),
                from: sym("flash")
            }
        ]
    );
    assert_eq!(rt.vectors, Some(sym("app")));
    assert_eq!(rt.cache, Some(vec![sym("art_i"), sym("art_d")]));
    assert_eq!(rt.idle, Some(IdleMode::Wait));
    assert_eq!(rt.fpu.map(|f| f.save_in_isr), Some(false));
    assert_eq!(rt.panic, Some(Panic::ResetAfterBlackbox));
    assert_eq!(rt.timing, Some(Timing::Measured));
    assert_eq!((rt.span.line, rt.span.end_line), (4, 17));

    // let
    assert_eq!(items.lets.len(), 1);
    assert_eq!(items.lets[0].name, sym("cause"));
    assert_eq!(items.lets[0].value, LetValue::ResetCause);
    assert_eq!(items.lets[0].span.line, 18);

    // task
    assert_eq!(items.tasks.len(), 1);
    let t = &items.tasks[0];
    assert_eq!(t.name, sym("blink"));
    assert_eq!(t.params.len(), 1);
    assert_eq!(
        (t.params[0].name.as_str(), &t.params[0].ty),
        ("led", &ParamTy::Output)
    );
    assert_eq!(t.states.len(), 1);
    assert_eq!(
        (t.states[0].name.as_str(), t.states[0].init, t.states[0].ty),
        ("on", 0, Ty::Bool)
    );
    assert_eq!(t.body.len(), 2);
    let Stmt::Assign { state, value, .. } = &t.body[0] else {
        panic!("assign first")
    };
    assert_eq!((*state, value), (0, &Expr::Not(Box::new(Expr::State(0)))));
    let Stmt::PinSet { param, value, span } = &t.body[1] else {
        panic!("set second")
    };
    assert_eq!((*param, value), (0, &Expr::State(0)));
    assert_eq!(span.line, 20);
    assert_eq!(t.span.line, 20);

    // run: the deadline is the period under `task.deadline: period`.
    assert_eq!(items.runs.len(), 1);
    let r = &items.runs[0];
    assert_eq!(r.task, sym("blink"));
    assert_eq!(r.args, [RunArg::Net(sym("led"))]);
    assert_eq!(r.every_s, exact(1, 2));
    assert_eq!(r.deadline_s, exact(1, 2));
    assert_eq!(r.budget_s, exact(20, 1_000_000));
    assert_eq!(r.span.line, 21);

    // the watchdog line
    let root = items.root.as_ref().expect("root");
    assert_eq!(root.watchdog, sym("iwdg"));
    assert_eq!(root.every_s, exact(1, 4));
    assert_eq!(root.startup_s, exact(3, 2));
    assert_eq!(root.leaves, [sym("blink")]);
    assert_eq!(root.span.line, 23);
}

// N14-Q251: a retired `runtime` spelling is `R10214 other_language_word`, never read.
#[test]
fn a_retired_runtime_spelling_is_r10214() {
    let src = String::from_utf8(read(BLINKY)).expect("utf-8");
    for (from, to) in [
        (
            "tick: periodic(board.tim6, at: 1kHz),",
            "tick: board.tim6 at 1kHz periodic,",
        ),
        (
            "init: [zero(.bss), copy(.data, from: flash)],",
            "init: zero(.bss) copy(.data from flash),",
        ),
    ] {
        assert!(src.contains(from), "{from}");
        let bad = src.replace(from, to);
        let Err(FrontFailure::User(diags)) = check(BLINKY, bad.as_bytes()) else {
            panic!("{to}: not a user failure");
        };
        let codes: Vec<String> = diags.iter().map(|d| d.code().to_string()).collect();
        assert_eq!(codes, ["R10214"], "{to}");
    }
}

// Purity (IC-QZ invariants): equal inputs give equal outputs.
#[test]
fn two_readings_of_blinky_are_equal() {
    let a = check(BLINKY, &read(BLINKY)).unwrap_or_else(|e| panic!("{e:?}"));
    let b = check(BLINKY, &read(BLINKY)).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(a, b);
}

// Slice 3 W1: `const`, `layout`, `shared`, `fn` and `plant` are read and carried in `Items.unbuilt`;
// the mid stage refuses them (decision N14-L444, ticket ~4JFPNC2).
fn blinky_with(extra: &str) -> Result<Items, FrontFailure> {
    let mut src = String::from_utf8(read(BLINKY)).expect("utf-8");
    src.push_str(extra);
    check("blinky.qz", src.as_bytes())
}

fn refused(got: Result<Items, FrontFailure>, what: &str) -> quartzite_front::Refusal {
    match got {
        Err(FrontFailure::Defect(FrontDefect::UnsupportedAt(r))) => r,
        other => panic!("{what}: want a located refusal, got {other:?}"),
    }
}

#[test]
fn const_layout_shared_and_plant_are_read_with_their_value_forms() {
    for (form, item) in [
        ("const", "const pole_pairs: int<1..=32> = 7;"),
        ("const", "const v: V<fixed<i16, frac: 10>> = 24V;"),
        (
            "const",
            "const cfg: PidCfg<A<fixed<i16, frac: 11>>, V<fixed<i16, frac: 11>>> = PidCfg(kp: 0.8[V/A], \
             ki: 1200[V/(A*s)], d_filter: .identity, aw: back_calc(0.5Hz), limits: -12V..=12V);",
        ),
        ("const", "const f: Hz<u16> = 20kHz +/- 0.5%;"),
        ("const", "const d: ns<u16> = 95ns..=105ns;"),
        (
            "const",
            "const x = tim1.ch(1).pwm(max: 88%, margin: 20dB, i: 0A);",
        ),
        ("const", "const y = (1 + 2) * 3 - 4 / 5 >= 6;"),
        (
            "layout",
            "layout DqRef { id: A<fixed<i16, frac: 11>>, iq: A<fixed<i16, frac: 11>> }",
        ),
        (
            "layout",
            "layout DqRef { id: A<fixed<i16, frac: 11>>, iq: A<fixed<i16, frac: 11>> }\n\
             shared refs: DqRef = DqRef(id: 0A, iq: 0A);",
        ),
        ("shared", "shared on: bool = false;"),
        ("fn", "fn spin(a: u8) -> u8 { while a > 0 { } return a; }"),
        ("plant", "plant drive = cuprite:esc_a.drive_a#fit=0;"),
    ] {
        let items = blinky_with(&format!("{item}\n")).unwrap_or_else(|e| panic!("{item}: {e:?}"));
        if form == "const" && items.consts.iter().all(|c| c.value.is_some()) {
            continue; // an evaluated `const` is built (~GMDEY6P), not carried
        }
        if form == "fn" && items.fns.iter().all(|f| f.typed.is_some()) {
            continue; // a typed `fn` is built (N14-L449), not carried
        }
        if form == "shared" && items.shared.iter().all(|s| s.value.is_some()) {
            continue; // an evaluated `shared` is built (ticket ~8BBB3TS), not carried
        }
        let r = items
            .unbuilt
            .iter()
            .find(|r| r.form == form)
            .unwrap_or_else(|| panic!("{item}: carried"));
        assert_eq!(r.form, form, "{item}: {r}");
        assert!(r.what.contains("not built"), "{item}: {r}");
    }
}

// ~GMDEY6P: a `const` whose value the reader can evaluate is built: its value is carried in
// `Items.consts` and the item is no longer deferred; a value it cannot evaluate stays deferred.
#[test]
fn a_const_is_evaluated_and_not_deferred() {
    use quartzite_front::ConstVal;
    let items = blinky_with(
        "const pole_pairs: int<1..=32> = 7;\n\
         const v_bus_nom: V<fixed<i16, frac: 10>> = 24V;\n\
         const cfg: PidCfg<A<fixed<i16, frac: 11>>, V<fixed<i16, frac: 11>>> = PidCfg(kp: 0.8[V/A], \
         ki: 1200[V/(A*s)], d_filter: .identity, aw: back_calc(0.5Hz), limits: -12V..=12V);\n",
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        items.unbuilt.iter().all(|r| r.form != "const"),
        "{:?}",
        items.unbuilt
    );
    let value = |n: &str| {
        let c = items.consts.iter().find(|c| c.name.as_str() == n).expect(n);
        c.value.clone().unwrap_or_else(|| panic!("{n}: no value"))
    };
    assert_eq!(value("pole_pairs"), ConstVal::Int(7));
    assert_eq!(
        value("v_bus_nom"),
        ConstVal::Quantity {
            value: Exact::from_int(24),
            unit: Symbol::new("V")
        }
    );
    let ConstVal::Call { name, args } = value("cfg") else {
        panic!("a constructor call")
    };
    assert_eq!(name.as_str(), "PidCfg");
    let field = |f: &str| {
        let (_, v) = args
            .iter()
            .find(|(n, _)| n.as_ref().is_some_and(|n| n.as_str() == f))
            .unwrap_or_else(|| panic!("field {f}"));
        v.clone()
    };
    assert_eq!(
        field("kp"),
        ConstVal::Quantity {
            value: Exact::ratio(4, 5).expect("4/5"),
            unit: Symbol::new("V/A")
        }
    );
    assert_eq!(
        field("d_filter"),
        ConstVal::Variant(Symbol::new("identity"))
    );
    assert!(matches!(field("limits"), ConstVal::Range { .. }));
    // a value of a form the evaluator does not read stays deferred, unevaluated
    let items = blinky_with("const half = 1 / 2;\n").unwrap_or_else(|e| panic!("{e:?}"));
    assert!(items.unbuilt.iter().any(|r| r.form == "const"));
    assert!(items.consts.iter().all(|c| c.value.is_none()));
}

#[test]
fn a_read_item_of_a_wrong_shape_or_unit_is_reported_at_its_own_place() {
    let r = refused(blinky_with("const a = 1 + ;\n"), "dangling operator");
    assert!(!r.what.contains("not built"), "{r}");
    let r = refused(blinky_with("layout L = 3;\n"), "layout without a block");
    assert!(!r.what.contains("not built"), "{r}");
    let Err(FrontFailure::User(ds)) = blinky_with("const a = 3furlong;\n") else {
        panic!("an unknown unit");
    };
    assert_eq!(ds[0].code().to_string(), "R25313");
}

#[test]
fn a_read_item_yields_to_every_other_finding_and_a_name_is_declared_once() {
    let r = refused(
        blinky_with("const a = 1;\nlet t = board.tim6.claim(at: 1kHz);\n"),
        "a claim after a const",
    );
    assert_eq!(r.form, "claim", "{r}");
    let at = taken(blinky_with("const a = 1;\nconst a = 2;\n"), "twice");
    assert!(at.contains("(\"name\", \"a\")"), "{at}");
}

// Q07104: an MCU pin the board lists `nc` with no board line and no policy entry (16.2).
#[test]
fn an_unconnected_mcu_pin_needs_the_unused_pin_policy() {
    let (facts, _) = world();
    let text = String::from_utf8(read(CARRY))
        .expect("utf-8")
        .replacen("unused: { u2: analog }", "unused: {}", 1)
        .replacen("\nnets: ", "\nnc: [u2.pa3]\nnets: ", 1);
    let mut carry = parse(text.as_bytes(), KindRegistry::builtin(), &[PROFILE_V1])
        .unwrap_or_else(|e| panic!("carry: {e:?}"));
    carry.seal();
    let board = bind_board(&Symbol::new("board"), &carry, &facts).expect("bound");
    let src = String::from_utf8(read(BLINKY)).expect("utf-8");
    let run = |src: &str| {
        let sources = [File {
            path: "blinky.qz",
            bytes: src.as_bytes(),
        }];
        check_program(&Symbol::new("blinky"), &sources, &board, &facts).map(|c| c.items)
    };
    let Err(FrontFailure::User(ds)) = run(&src) else {
        panic!("no policy");
    };
    assert_eq!(ds[0].code().to_string(), "Q07104");
    let with = |mode: &str| {
        src.replacen(
            "task.budget: explicit,",
            &format!("task.budget: explicit, pins.unused: {mode},"),
            1,
        )
    };
    run(&with("analog")).expect("analog is the reset mode");
    let items = run(&with("pull_down")).expect("carried");
    assert_eq!(items.unbuilt[0].form, "pins.unused", "{:?}", items.unbuilt);
}

#[test]
fn a_generic_parameter_type_outside_the_forms_is_unsupported_naming_it() {
    let r = refused(
        blinky_with("task probe(s: Window<auto>) { }\n"),
        "an unknown generic parameter type",
    );
    assert!(format!("{r:?}").contains("Window"), "{r:?}");
}

fn codes_of(got: Result<Items, FrontFailure>, what: &str) -> Vec<String> {
    match got {
        Err(FrontFailure::User(ds)) => ds.iter().map(|d| d.code().to_string()).collect(),
        other => panic!("{what}: want findings, got {other:?}"),
    }
}

#[test]
fn a_const_value_is_checked_against_its_quantity_or_range_type() {
    for (item, code) in [
        ("const v: V<fixed<i16, frac: 10>> = 24A;", "R25301"),
        ("const v: V<fixed<i16, frac: 10>> = 24;", "R25201"),
        ("const v: V<fixed<i16, frac: 10>> = 40V;", "R25001"),
        ("const v: V<fixed<i16, frac: 10>> = 0.0001V;", "R25009"),
        ("const p: int<1..=32> = 40;", "R25001"),
        ("const v: Hz = 5Hz;", "R20102"),
        ("const v: Mystery<u8> = 1;", "R20201"),
    ] {
        assert_eq!(codes_of(blinky_with(&format!("{item}\n")), item), [code]);
    }
    // a struct value is checked field by field against its layout
    let layout = "layout DqRef { id: A<fixed<i16, frac: 11>>, iq: A<fixed<i16, frac: 11>> }\n";
    for (item, code) in [
        ("shared r: DqRef = DqRef(id: 0A, iq: 0V);", "R25301"),
        ("shared r: DqRef = DqRef(id: 0A, iq: 100A);", "R25001"),
        ("shared r: DqRef = DqRef(id: 0A, ix: 0A);", "R20201"),
        ("shared r: [2]A<fixed<i16, frac: 11>> = [0A, 1V];", "R25301"),
    ] {
        let src = format!("{layout}{item}\n");
        assert_eq!(codes_of(blinky_with(&src), item), [code], "{item}");
    }
    // a value that fits is read and evaluated, not found
    for item in [
        "const v: V<fixed<i16, frac: 10>> = 24V;",
        "const v: V<fixed<i16, frac: 10>> = 24000mV;",
        "const p: int<1..=32> = 7;",
    ] {
        let items = blinky_with(&format!("{item}\n")).unwrap_or_else(|e| panic!("{item}: {e:?}"));
        assert!(items.unbuilt.is_empty(), "{item}: {:?}", items.unbuilt);
        assert!(items.consts[0].value.is_some(), "{item}");
    }
}

#[test]
fn the_std_signatures_are_read_from_their_spec_text() {
    let pid = quartzite_front::items::std_fn("std.control.pid").expect("pid");
    let names: Vec<&str> = pid.params.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["e", "cfg", "st", "sat", "r"]);
    assert!(pid.params[0].tol_auto, "e: Q +/- auto");
    assert!(pid.ret.is_some());
    assert!(quartzite_front::items::std_fn("pwm.sat").is_some());
    assert!(quartzite_front::items::std_fn("std.nothing").is_none());
}

#[test]
fn clarke_park_is_a_std_function_with_its_prelude_signature() {
    use quartzite_front::items::std_fn;
    let cp = std_fn("std.control.clarke_park").expect("clarke_park");
    let names: Vec<&str> = cp.params.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["ia", "ib", "theta"]);
    assert!(cp.params[0].tol_auto && cp.params[1].tol_auto);
    assert!(cp.ret_tol_auto, "the result is `+/- auto`");
}

#[test]
fn inv_park_is_a_std_function_with_its_prelude_signature() {
    use quartzite_front::items::std_fn;
    let ip = std_fn("std.control.inv_park").expect("inv_park");
    let names: Vec<&str> = ip.params.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["v", "theta"]);
}

#[test]
fn svm_is_a_std_function_with_its_prelude_signature() {
    use quartzite_front::items::std_fn;
    let svm = std_fn("std.control.svm").expect("svm");
    assert_eq!(svm.params.len(), 1);
    assert!(svm.ret.is_some());
}

// ~step 2b (N14-L449): a `const` whose value is a `.to` of an exact expression is evaluated at
// read time, to its mantissa at the scale of its `fixed<iN, frac: f>` type (f up to 31, the two prelude
// constants of lithos 14.5.4); a typed `fn` is built (it puts no code in an image until a body
// calls it); an untyped or not-built `fn` stays a refusal.
#[test]
fn a_to_const_is_evaluated_to_its_mantissa_at_31_bits() {
    use quartzite_front::ConstVal;
    let items = blinky_with(
        "const inv_sqrt3: fixed<i32, frac: 31> = (1 / sqrt(3)).to(fixed<i32, frac: 31>, .round);\n\
         const half_sqrt3: fixed<i32, frac: 31> = (sqrt(3) / 2).to(fixed<i32, frac: 31>, .round);\n\
         const small: fixed<i16, frac: 4> = sqrt(2).to(fixed<i16, frac: 4>, .floor);\n",
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        items.unbuilt.iter().all(|r| r.form != "const"),
        "{:?}",
        items.unbuilt
    );
    let value = |n: &str| {
        let c = items.consts.iter().find(|c| c.name.as_str() == n).expect(n);
        c.value.clone().unwrap_or_else(|| panic!("{n}: no value"))
    };
    assert_eq!(
        value("inv_sqrt3"),
        ConstVal::Fixed {
            mant: 1_239_850_262,
            frac: 31
        }
    );
    assert_eq!(
        value("half_sqrt3"),
        ConstVal::Fixed {
            mant: 1_859_775_393,
            frac: 31
        }
    );
    assert_eq!(value("small"), ConstVal::Fixed { mant: 22, frac: 4 });
}

#[test]
fn a_to_const_without_a_rounding_word_is_r25009_not_a_silent_deferral() {
    // an inexact value with no rounding word is R25009 (the same finding as in a fn body)
    let got = blinky_with("const c: fixed<i16, frac: 4> = sqrt(2).to(fixed<i16, frac: 4>);\n");
    assert_eq!(codes_of(got, "no rounding word"), ["R25009"]);
}

#[test]
fn a_to_const_beyond_its_type_is_r25001_not_a_silent_deferral() {
    // 4000 at 4 fraction bits is 64000, beyond the 32767 of an i16
    let got =
        blinky_with("const c: fixed<i16, frac: 4> = (4000).to(fixed<i16, frac: 4>, .round);\n");
    assert_eq!(codes_of(got, "out of range"), ["R25001"]);
}

#[test]
fn a_typed_fn_is_built() {
    let typed =
        "fn twice(a: A<fixed<i16, frac: 11>>) -> A<fixed<i32, frac: 11>> { return a + a; }\n";
    let items = blinky_with(typed).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        items.unbuilt.iter().all(|r| r.form != "fn"),
        "{:?}",
        items.unbuilt
    );
    let f = items
        .fns
        .iter()
        .find(|f| f.name.as_str() == "twice")
        .expect("twice");
    assert!(f.typed.is_some());
}

#[test]
fn a_typed_fn_with_a_runtime_index_stays_a_refusal_with_its_words() {
    let idx = "fn pick(v: [2]V<fixed<i16, frac: 11>>, i: u8) -> V<fixed<i16, frac: 11>> { return v[i]; }\n";
    let items = blinky_with(idx).unwrap_or_else(|e| panic!("{e:?}"));
    let r = items
        .unbuilt
        .iter()
        .find(|r| r.form == "fn")
        .expect("refused");
    assert!(r.what.contains("constant index"), "{r}");
}

#[test]
fn a_fn_body_outside_the_numeric_subset_stays_deferred() {
    let other = "fn spin(a: u8) -> u8 { while a > 0 { } return a; }\n";
    let items = blinky_with(other).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(items.unbuilt.iter().any(|r| r.form == "fn"));
}

// ~8BBB3TS: a `shared` whose initial value the reader evaluates is built: the item keeps the value
// (an IC-QZ additive bump) and is not deferred; a value it does not evaluate (`none`, an
// expression) stays deferred and the mid refuses the item at its line.
#[test]
fn a_shared_item_keeps_its_value_and_is_not_deferred() {
    use quartzite_front::ConstVal;
    let items = blinky_with(
        "layout DqRef { id: A<fixed<i16, frac: 11>>, iq: A<fixed<i16, frac: 11>> }\n\
         shared refs: DqRef = DqRef(id: 0A, iq: 0A);\n\
         shared on: bool = true;\n",
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        items.unbuilt.iter().all(|r| r.form != "shared"),
        "{:?}",
        items.unbuilt
    );
    let value = |n: &str| {
        let s = items.shared.iter().find(|s| s.name.as_str() == n).expect(n);
        s.value.clone().unwrap_or_else(|| panic!("{n}: no value"))
    };
    assert_eq!(value("on"), ConstVal::Bool(true));
    match value("refs") {
        ConstVal::Call { name, args } => {
            assert_eq!(name.as_str(), "DqRef");
            let names: Vec<_> = args
                .iter()
                .map(|(n, _)| n.as_ref().map(|n| n.as_str().to_owned()))
                .collect();
            assert_eq!(names, [Some("id".to_owned()), Some("iq".to_owned())]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_shared_item_with_a_value_the_reader_does_not_evaluate_stays_deferred() {
    let items = blinky_with("shared n: int<0..=9> = 1 + 2;\n").unwrap_or_else(|e| panic!("{e:?}"));
    let r = items
        .unbuilt
        .iter()
        .find(|r| r.form == "shared")
        .unwrap_or_else(|| panic!("{:?}", items.unbuilt));
    assert!(r.what.contains("not built"), "{r}");
    assert!(items.shared.iter().all(|s| s.value.is_none()));
}

// ~P3XGQRF: outcome types in a fn signature (quartzite 15.5, 23.1): `?T`, `T!E`, `?T!E`, `T!auto`
// and `error` items are read; the signature keeps the written type; the spelling refusals are
// findings at the type.
#[test]
fn a_fn_signature_with_outcome_types_is_read() {
    use quartzite_front::outcome::TypeKind;
    let items = blinky_with(
        "error LookupError = Missing | Stale;\n\
         fn find(k: u8) -> ?u8;\n\
         fn load(k: u8) -> u8!LookupError;\n\
         fn both(k: u8) -> ?u8!LookupError;\n\
         fn guess(k: u8) -> u8!auto;\n\
         fn show(r: (?u8)!LookupError);\n",
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    let f = |n: &str| {
        items
            .fns
            .iter()
            .find(|f| f.name.as_str() == n)
            .unwrap_or_else(|| panic!("no fn {n}"))
    };
    for n in ["find", "load", "both", "guess"] {
        let ret = f(n).ret_syntax.as_ref().unwrap_or_else(|| panic!("{n}"));
        assert!(
            matches!(ret.kind, TypeKind::Optional(_) | TypeKind::Outcome { .. }),
            "{n}: {ret:?}"
        );
    }
    let p = &f("show").params[0];
    let t = p.syntax.as_ref().expect("param syntax");
    assert!(matches!(t.kind, TypeKind::Outcome { .. }), "{t:?}");
    // the span of the nested `(?u8)` is the span a later check reports
    let TypeKind::Outcome { ok, .. } = &t.kind else {
        unreachable!()
    };
    let mut full = String::from_utf8(read(BLINKY)).expect("utf-8");
    full.push_str("error LookupError = Missing | Stale;\nfn find(k: u8) -> ?u8;\nfn load(k: u8) -> u8!LookupError;\nfn both(k: u8) -> ?u8!LookupError;\nfn guess(k: u8) -> u8!auto;\nfn show(r: (?u8)!LookupError);\n");
    assert_eq!(ok.span.text(&full), "(?u8)");
    assert!(items.errors.iter().any(|e| e.name == "LookupError"));
}

#[test]
fn an_outcome_spelling_refusal_in_a_signature_is_a_finding() {
    for (item, code) in [
        ("fn f(k: u8) -> u8!A | B;", "Q10208"),
        ("fn f(k: u8) -> u8!;", "Q10318"),
        ("fn f(k: u8) -> u8!?;", "Q10324"),
        ("fn f(k: u8, s: Sensor<..>);", "Q10329"),
    ] {
        let got = blinky_with(&format!("{item}\n"));
        assert_eq!(codes_of(got, item), [code], "{item}");
    }
}

// ~FACRDTX: the set-name checks run over the `error` items and the signatures of a program
// (quartzite 23.1), at the positions of the cases of Q25812, Q25813 and Q25814.
#[test]
fn the_set_name_checks_are_findings_of_a_program() {
    for (item, code, at) in [
        (
            "error CfgError = BadHeader | Crc;\nerror CfgError = Timeout;\n",
            "Q25812",
            "col: 7",
        ),
        (
            "fn read(raw: u8) -> u8!CfgErr { return raw; }\n",
            "Q25813",
            "col: 24",
        ),
        (
            "error ParseError = Corrupt | Version(u8);\nerror LoadError = ParseError | Version(u16);\n",
            "Q25814",
            "col: 32",
        ),
    ] {
        match blinky_with(item) {
            Err(FrontFailure::User(ds)) => {
                assert_eq!(ds.len(), 1, "{item}");
                assert_eq!(ds[0].code().to_string(), code, "{item}");
                assert!(format!("{:?}", ds[0]).contains(at), "{item}: {:?}", ds[0]);
            }
            other => panic!("{item}: want a finding, got {other:?}"),
        }
    }
}

#[test]
fn the_accept_forms_of_the_set_name_cases_are_read() {
    for item in [
        "error CfgError = BadHeader | Crc;\nerror LinkError = Timeout;\n",
        "error CfgErr = Timeout;\nfn read(raw: u8) -> u8!CfgErr { return raw; }\n",
        "error ParseError = Corrupt | Version(u8);\nerror LoadError = ParseError | Version;\n",
    ] {
        blinky_with(item).unwrap_or_else(|e| panic!("{item}: {e:?}"));
    }
}

// ~VWH9X8C (N14-L443, cuprite C53126 for the same rule): a name means one thing. A second place
// that takes a name is refused as `C53126 block_name_taken` at the second place, naming both.
fn taken(got: Result<Items, FrontFailure>, what: &str) -> String {
    let ds = match got {
        Err(FrontFailure::User(ds)) => ds,
        other => panic!("{what}: want a finding, got {other:?}"),
    };
    let codes: Vec<String> = ds.iter().map(|d| d.code().to_string()).collect();
    assert_eq!(codes, ["C53126"], "{what}");
    format!("{:?}", ds[0])
}

fn line_of(src: &str, word: &str) -> usize {
    1 + src
        .lines()
        .position(|l| l.contains(word))
        .unwrap_or_else(|| panic!("{word}"))
}

#[test]
fn a_name_declared_twice_names_both_places() {
    let src = String::from_utf8(read(BLINKY)).expect("utf-8");
    let first = line_of(&src, "task blink");
    let at = taken(
        blinky_with("task blink(led: Pin[Output]) { led.set(true); }\n"),
        "a task twice",
    );
    assert!(at.contains(&format!("blinky.qz:{first}")), "{at}");
    assert!(
        at.contains(&format!("line: {}", src.lines().count() + 1)),
        "{at}"
    );
}

#[test]
fn a_name_declared_in_two_files_names_both_places() {
    let (facts, board) = world();
    let one = read(BLINKY);
    let two = b"task blink(led: Pin[Output]) { led.set(true); }\n";
    let sources = [
        File {
            path: "blinky.qz",
            bytes: &one,
        },
        File {
            path: "more.qz",
            bytes: two,
        },
    ];
    let got = check_program(&Symbol::new("blinky"), &sources, &board, &facts).map(|c| c.items);
    let at = taken(got, "a task in two files");
    assert!(at.contains("more.qz"), "{at}");
    assert!(at.contains("blinky.qz"), "{at}");
}

#[test]
fn a_let_twice_in_one_body_names_both_places() {
    let at = taken(
        blinky_with(
            "task two(led: Pin[Output]) {\n    let k = 1;\n    let k = 2;\n    led.set(true);\n}\n",
        ),
        "a let twice",
    );
    assert!(at.contains("(\"name\", \"k\")"), "{at}");
}

#[test]
fn a_let_with_the_name_of_a_parameter_names_both_places() {
    let at = taken(
        blinky_with("task two(led: Pin[Output]) {\n    let led = 2;\n    led.set(true);\n}\n"),
        "a let over a parameter",
    );
    assert!(at.contains("led"), "{at}");
}

#[test]
fn a_let_twice_in_one_fn_body_names_both_places() {
    let at = taken(
        blinky_with("fn g(a: u8) -> u8 { let k = 1; let k = 2; return k; }\n"),
        "a fn body",
    );
    assert!(at.contains("(\"name\", \"k\")"), "{at}");
}

#[test]
fn a_let_with_the_name_of_a_fn_parameter_names_both_places() {
    let at = taken(
        blinky_with("fn f(a: u8) -> u8 { let a = 1; return a; }\n"),
        "a fn let over a parameter",
    );
    assert!(at.contains("(\"name\", \"a\")"), "{at}");
}

// A number type of lithos this toolchain does not build yet is "not built" (exit 3), never an
// unknown name (ticket ~1KSZXQD; quartzite 3.1, 4.1, 9.1).
const NUMBER_SITES: [&str; 4] = [
    "const k: {T} = 1;\n",
    "fn f(a: {T}) -> u8 { return 1; }\n",
    "shared s: {T} = 0;\n",
    "layout L { f: {T} }\n",
];

#[test]
fn an_unbuilt_number_type_is_not_unknown() {
    for ty in ["u32", "i64", "f32", "be16"] {
        for site in NUMBER_SITES {
            let item = site.replace("{T}", ty);
            let r = refused(blinky_with(&item), &item);
            assert_eq!(r.form, ty, "{item}");
            assert!(r.what.contains(&format!("`{ty}`")), "{item}: {r}");
            assert!(r.what.contains("not built"), "{item}: {r}");
        }
    }
}

#[test]
fn a_c_number_type_is_unknown_and_names_its_spelling() {
    for (c, fix) in [("uint8_t", "u8"), ("float", "f32"), ("int", "i32")] {
        for site in NUMBER_SITES {
            let item = site.replace("{T}", c);
            let Err(FrontFailure::User(ds)) = blinky_with(&item) else {
                panic!("{item}: want findings");
            };
            assert_eq!(ds.len(), 1, "{item}: one finding");
            assert_eq!(ds[0].code().to_string(), "R20201", "{item}");
            let text = format!("{:?}", ds[0]);
            assert!(
                text.contains(&format!("`{c}` is written `{fix}` here")),
                "{item}: {text}"
            );
        }
    }
}
