//! Values of a task body built from its handles (slice 3 W6, ticket ~Q8NC22A): `s.read()`,
//! `l.get()`, `orelse return`, `.wind(k)` and the call of a program `fn`, through `check_program`
//! against the G474 fixture set.

use std::path::{Path, PathBuf};

use quartzite_front::{
    Board, Expr, FactDb, File, FrontFailure, Items, ParamTy, Rich, RichTy, Stmt, bind_board,
    check_program, compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;
use regolith_num::Exact;

const SOURCE_TOML: &str = "conformance/quartzite/_toolchain/e2e/blinky/source.toml";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const BLINKY: &str = "examples/blinky/blinky/blinky.qz";
const BLINK_TASK: &str =
    "task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }";
/// A constant and a function that a body may use, declared after the task as in a prelude file.
const PRELUDE: &str = "const turns: int<1..=32> = 7; const gain: bool = true; \
                       fn twice(a: u8, b: u8) -> u8 { return a; }";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn world() -> (FactDb, Board) {
    let toml = String::from_utf8(read(SOURCE_TOML)).expect("utf-8");
    let paths: Vec<String> = toml
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.split('"').next())
        .filter(|p| {
            Path::new(p)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("qzp") || e.eq_ignore_ascii_case("qzf"))
        })
        .map(str::to_owned)
        .collect();
    let bytes: Vec<(&str, Vec<u8>)> = paths.iter().map(|p| (p.as_str(), read(p))).collect();
    let files: Vec<File<'_>> = bytes
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    let facts = compile_facts(&files).unwrap_or_else(|e| panic!("facts: {e:?}"));
    let carry = parse(&read(CARRY), KindRegistry::builtin(), &[PROFILE_V1]).expect("carry");
    let board = bind_board(&Symbol::new("board"), &carry, &facts).expect("board");
    (facts, board)
}

/// Blinky with its task replaced by a task `blink(led: Pin[Output], s: Sensor<auto>, l: Latest<T>)`
/// whose body is `body`, and the prelude after it. The run line passes the led only.
fn with_body(body: &str) -> Result<Items, FrontFailure> {
    program(body, PRELUDE)
}

fn program(body: &str, prelude: &str) -> Result<Items, FrontFailure> {
    let src = String::from_utf8(read(BLINKY)).expect("utf-8");
    assert!(src.contains(BLINK_TASK));
    let task = format!(
        "task blink(led: Pin[Output], s: Sensor<auto>, l: Latest<u8>) {{ static on: bool = false; \
         {body} led.set(on); }} {prelude}"
    );
    let src = src.replace(BLINK_TASK, &task).replace(
        "run blink(board.led) ",
        "run blink(board.led, board.led, board.led) ",
    );
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items)
}

fn codes(got: Result<Items, FrontFailure>) -> Vec<String> {
    match got {
        Err(FrontFailure::User(ds)) => ds.iter().map(|d| d.code().to_string()).collect(),
        other => panic!("want findings, got {other:?}"),
    }
}

fn refused(got: Result<Items, FrontFailure>) -> String {
    match got {
        Err(FrontFailure::Defect(d)) => format!("{d:?}"),
        other => panic!("want a refusal, got {other:?}"),
    }
}

#[test]
fn a_read_a_get_orelse_and_a_list_are_typed() {
    let items = match program(
        "let theta = s.read() catch return; let v = l.get() orelse return; let r = [theta, v];",
        "",
    ) {
        Ok(i) => i,
        Err(e) => panic!("{e:?}"),
    };
    let t = &items.tasks[0];
    assert!(matches!(t.params[1].ty, ParamTy::Sensor(_)));
    let binds: Vec<_> = t
        .body
        .iter()
        .filter_map(|s| match s {
            Stmt::Bind {
                name, ty, value, ..
            } => Some((name.as_str(), *ty, value)),
            _ => None,
        })
        .collect();
    assert_eq!(binds.len(), 3);
    assert_eq!(
        (binds[0].0, binds[0].1, binds[0].2),
        (
            "theta",
            RichTy::Value,
            &Rich::OrReturn(Box::new(Rich::Read { param: 1 }))
        )
    );
    assert_eq!(
        (binds[1].1, binds[1].2),
        (
            RichTy::Value,
            &Rich::OrReturn(Box::new(Rich::Get { param: 2 }))
        )
    );
    assert_eq!(
        binds[2].2,
        &Rich::List(vec![
            Rich::Bound(Symbol::new("theta")),
            Rich::Bound(Symbol::new("v"))
        ])
    );
}

/// A `fn` is read and carried unbuilt (the mid refuses it), an evaluated `const` is built: a body
/// that reaches them has no finding of its own.
fn reaches_the_items(got: Result<Items, FrontFailure>) {
    let items = got.unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        items.unbuilt.iter().all(|r| r.form != "const"),
        "{:?}",
        items.unbuilt
    );
    assert!(!items.consts.is_empty());
}

#[test]
fn wind_by_a_const_and_a_call_of_a_later_fn_pass_the_body_checks() {
    reaches_the_items(with_body(
        "let theta = s.read().wind(turns); let v = l.get() orelse return; \
         let r = twice(s.read() catch return, 1); let w = twice(v, r);",
    ));
}

#[test]
fn a_get_used_as_a_plain_value_is_q25802() {
    assert_eq!(codes(with_body("let r = twice(l.get(), 1);")), ["Q25802"]);
}

/// The text of the findings, to read the advice that a message gives.
fn finding_text(got: Result<Items, FrontFailure>) -> String {
    match got {
        Err(FrontFailure::User(ds)) => format!("{ds:?}"),
        other => panic!("want findings, got {other:?}"),
    }
}

/// `catch return` stands where `orelse return` stands (15.5, Release 7): the front end reads the
/// word on a reading and on a `get()`, each with the word of its operand (Q20324 checks that).
#[test]
fn catch_return_is_read() {
    reaches_the_items(with_body(
        "let a = s.read() catch return; let b = l.get() orelse return; let r = [a, b];",
    ));
    reaches_the_items(with_body(
        "let a = s.read() catch return; let b = twice(a, 1);",
    ));
}

/// The wrong one of the two words is Q20324, at the word; the value goes on as with the right
/// word, so the lines that use it print no "not built" over the finding.
#[test]
fn the_wrong_one_of_the_two_words_is_q20324() {
    assert_eq!(
        codes(with_body("let a = s.read() orelse return;")),
        ["Q20324"]
    );
    assert_eq!(
        codes(with_body("let a = l.get() catch return;")),
        ["Q20324"]
    );
    assert_eq!(
        codes(with_body(
            "let a = s.read() orelse return; let b = twice(a, 1);"
        )),
        ["Q20324"]
    );
    let read = finding_text(with_body("let a = s.read() orelse return;"));
    assert!(read.contains("can fail"), "{read}");
    assert!(read.contains("`catch`"), "{read}");
    let get = finding_text(with_body("let a = l.get() catch return;"));
    assert!(get.contains("can be absent"), "{get}");
    assert!(get.contains("`orelse`"), "{get}");
}

/// A reading advises `catch return` and a `get()` advises `orelse return` (Q25802).
#[test]
fn q25802_advises_the_word_of_the_operand() {
    let reading = finding_text(with_body("let r = twice(s.read(), 1);"));
    assert!(reading.contains("T ! Err"), "{reading}");
    assert!(reading.contains("add `catch return`"), "{reading}");
    assert!(!reading.contains("orelse return"), "{reading}");
    let get = finding_text(with_body("let r = twice(l.get(), 1);"));
    assert!(get.contains("add `orelse return`"), "{get}");
    assert!(!get.contains("catch return"), "{get}");
}

#[test]
fn a_call_with_the_wrong_count_of_arguments_is_r25301() {
    assert_eq!(codes(with_body("let r = twice(1);")), ["R25301"]);
}

#[test]
fn a_call_of_no_fn_and_a_wind_by_no_const_are_r20201() {
    assert_eq!(codes(with_body("let r = nowhere(1);")), ["R20201"]);
    assert_eq!(
        codes(with_body("let t = s.read().wind(missing);")),
        ["R20201"]
    );
}

#[test]
fn a_wind_by_a_const_that_is_no_integer_is_r25301() {
    assert_eq!(codes(with_body("let t = s.read().wind(gain);")), ["R25301"]);
}

#[test]
fn read_on_a_latest_and_orelse_on_a_plain_value_are_refused_by_name() {
    assert!(refused(with_body("let r = l.read();")).contains("read"));
    assert!(refused(with_body("let r = s.get();")).contains("get"));
    assert!(
        refused(with_body(
            "let a = s.read() catch return; let b = a orelse return;"
        ))
        .contains("orelse")
    );
}

/// A task of `blink` with the aggregate state `st` and the saturating face `sat` of ~1RD27YV.
fn pid_program(call: &str) -> Result<Items, FrontFailure> {
    let src = String::from_utf8(read(BLINKY)).expect("utf-8");
    let task = format!(
        "task blink(led: Pin[Output], s: Sensor<auto>, p: Saturating<Pwm3>) {{ \
         static st: PidState<V<fixed<i16, frac: 11>>> = .zero; \
         let i = s.read() catch return; let e = 1; {call} led.set(true); }}"
    );
    let src = src.replace(BLINK_TASK, &task).replace(
        "run blink(board.led) ",
        "run blink(board.led, board.led, board.led) ",
    );
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items)
}

#[test]
fn a_pid_call_takes_values_a_state_reference_and_the_saturation_face() {
    let items = pid_program("let v = std.control.pid(i - i, cfg, &st, p.sat);");
    // `cfg` is declared by no file: the one finding is that name.
    assert_eq!(codes(items), ["R20201"]);
    // the optional reference `r` makes five arguments
    let items = pid_program("let v = std.control.pid(i - i, i, &st, p.sat, i);").expect("typed");
    assert!(matches!(
        items.tasks[0].body[2],
        Stmt::Bind {
            ty: RichTy::Value,
            ..
        }
    ));
}

#[test]
fn a_pid_call_with_the_wrong_count_a_missing_state_or_an_unknown_std_name_is_refused() {
    assert_eq!(
        codes(pid_program("let v = std.control.pid(i, i, &st);")),
        ["R25301"]
    );
    assert_eq!(
        codes(pid_program("let v = std.control.pid(i, i, &nope, p.sat);")),
        ["R20201"]
    );
    let why = refused(pid_program("let v = std.control.nothing(i);"));
    assert!(why.contains("nothing"), "{why}");
}

#[test]
fn a_reading_compares_by_its_ends_with_a_quantity_and_the_branch_is_typed() {
    // quartzite 10.1, 12.1: `.hi` and `.lo` are plain values, so the comparison is a `bool`.
    let items = program(
        "let v = s.read() catch return; \
         if v.hi > 31.2V { on = true; } else if v.lo < 30.5V { on = false; }",
        "",
    );
    // the program reaches the end of its items (no `const` or `fn` here: it is built)
    let items = items.expect("typed");
    let Stmt::Branch { cond, els, .. } = &items.tasks[0].body[1] else {
        panic!("want a branch, got {:?}", items.tasks[0].body[1]);
    };
    let hi = Rich::Field {
        of: Box::new(Rich::Bound(Symbol::new("v"))),
        name: Symbol::new("hi"),
    };
    let Rich::Cmp { op, l, r } = cond else {
        panic!("want a comparison, got {cond:?}");
    };
    assert_eq!(op.as_str(), ">");
    assert_eq!(**l, hi);
    let Rich::Quantity { value, unit } = &**r else {
        panic!("want a quantity, got {r:?}");
    };
    assert_eq!(unit.as_str(), "V");
    assert_eq!(value, &Exact::from_decimal("31.2").expect("exact"));
    assert!(matches!(&els[0], Stmt::Branch { .. }));
}

#[test]
fn a_reading_used_as_a_bool_is_r25406_and_a_bad_end_or_unit_is_refused() {
    assert_eq!(
        codes(program(
            "let v = s.read() catch return; if v > 3V { on = true; }",
            ""
        )),
        ["R25406"]
    );
    assert_eq!(
        codes(program(
            "let v = s.read() catch return; if v.mid > 3V { on = true; }",
            ""
        )),
        ["R25301"]
    );
    assert_eq!(
        codes(program(
            "let v = s.read() catch return; if v.hi > 3furlong { on = true; }",
            ""
        )),
        ["R25313"]
    );
}

const PID_CFG: &str = "const cfg: PidCfg<A<fixed<i16, frac: 11>>, V<fixed<i16, frac: 11>>> = \
    PidCfg(kp: 0.8[V/A], ki: 1200[V/(A*s)], kd: 0[V*s/A], d_filter: .identity, \
    aw: back_calc(0.5Hz), limits: -12V..=12V);";

/// `pid_program` with the configuration `cfg` of the ESC declared after the task.
fn pid_with_cfg(e: &str) -> Result<Items, FrontFailure> {
    let src = String::from_utf8(read(BLINKY)).expect("utf-8");
    let task = format!(
        "task blink(led: Pin[Output], s: Sensor<auto>, p: Saturating<Pwm3>) {{ \
         static st: PidState<V<fixed<i16, frac: 11>>> = .zero; \
         let a = s.read() catch return; let b = s.read() catch return; \
         let v = std.control.pid({e}, cfg, &st, p.sat); led.set(true); }} {PID_CFG}"
    );
    let src = src.replace(BLINK_TASK, &task).replace(
        "run blink(board.led) ",
        "run blink(board.led, board.led, board.led) ",
    );
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items)
}

#[test]
fn a_pid_error_that_is_a_difference_of_two_q_values_is_taken() {
    // lithos 4.12, N14-L446: `Q` is 16 bits, the error word 17: one value, a difference or a sum
    // of two fit, a double difference or a third operand does not.
    for e in ["a", "a - b", "a + b", "a - a"] {
        let got = pid_with_cfg(e);
        assert!(got.is_ok(), "{e}: {:?}", got.err());
    }
}

#[test]
fn a_pid_error_wider_than_the_error_word_is_r25001_naming_the_interval_and_the_word() {
    for (e, interval) in [
        ("2 * (a - b)", "-131070..=131070"),
        ("a - b - a", "-98302..=98303"),
        ("(a - b) * 3", "-196605..=196605"),
    ] {
        match pid_with_cfg(e) {
            Err(FrontFailure::User(ds)) => {
                assert_eq!(ds.len(), 1, "{e}: {ds:?}");
                assert_eq!(ds[0].code().to_string(), "R25001", "{e}");
                let text = format!("{:?}", ds[0]);
                assert!(
                    text.contains(interval) && text.contains("17 bits"),
                    "{e}: want {interval} and the word in {text}"
                );
            }
            other => panic!("{e}: want R25001, got {:?}", other.map(|_| ())),
        }
    }
}

/// Blinky with a `shared cnt: <decl>` item, its task replaced by `blink(led: Pin[Output], n: shared u8)`
/// whose body is `body`, and the run line passing `cnt` (21.1, N14-L466).
fn shared_program(decl: &str, body: &str) -> Result<Items, FrontFailure> {
    let src = String::from_utf8(read(BLINKY)).expect("utf-8");
    let task = format!(
        "shared cnt: {decl} = 0; \
         task blink(led: Pin[Output], n: shared u8) {{ static on: bool = false; {body} led.set(on); }}"
    );
    let src = src
        .replace(BLINK_TASK, &task)
        .replace("run blink(board.led) ", "run blink(board.led, cnt) ");
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items)
}

#[test]
fn a_write_to_a_shared_param_is_a_typed_statement_and_other_touches_are_q34101() {
    let items = shared_program("u8", "n.write(5);").unwrap_or_else(|e| panic!("{e:?}"));
    let t = &items.tasks[0];
    assert!(matches!(&t.params[1].ty, ParamTy::Shared(s) if s.as_str() == "u8"));
    assert!(
        t.body
            .iter()
            .any(|s| matches!(s, Stmt::SharedWrite { param: 1, .. }))
    );
    for body in ["n = 5;", "n +|= 1;", "on = n;"] {
        assert_eq!(
            codes(shared_program("u8", body)),
            ["Q34101"],
            "`{body}` touches the object outside a lock"
        );
    }
}

fn shared_reads(body: &[Stmt]) -> usize {
    body.iter()
        .map(|s| match s {
            Stmt::Let {
                value: Expr::Shared { param: 1, .. },
                ..
            } => 1,
            Stmt::Lock { body, .. } => shared_reads(body),
            _ => 0,
        })
        .sum()
}

#[test]
fn a_read_of_a_shared_param_is_a_typed_value_outside_a_lock() {
    let items =
        shared_program("u8", "let v = n.read(); n.write(v);").unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(shared_reads(&items.tasks[0].body), 1);
}

#[test]
fn a_read_of_a_shared_param_is_a_typed_value_inside_a_lock() {
    let got = shared_program("u8", "lock n { let v = n.read(); n = v; }");
    let items = got.unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(shared_reads(&items.tasks[0].body), 1);
}

#[test]
fn a_read_of_a_shared_param_takes_part_in_a_comparison() {
    let got = shared_program("u8", "if n.read() < 3 { n.write(1); }");
    assert!(got.is_ok(), "{:?}", got.map(|_| ()));
}

#[test]
fn a_read_with_an_argument_or_as_a_statement_is_refused_by_name() {
    assert!(refused(shared_program("u8", "let v = n.read(1);")).contains("no arguments"));
    assert!(refused(shared_program("u8", "n.read();")).contains("let v = n.read();"));
}

#[test]
fn a_shared_param_binds_only_an_object_of_its_own_type_and_a_write_is_typed() {
    assert_eq!(codes(shared_program("u16", "n.write(5);")), ["R25301"]);
    assert_eq!(codes(shared_program("u8", "n.write(300);")), ["R25001"]);
}

fn lock_stmts(items: &Items) -> Vec<&Stmt> {
    items.tasks[0]
        .body
        .iter()
        .filter(|s| matches!(s, Stmt::Lock { param: 1, .. }))
        .collect()
}

#[test]
fn a_lock_opens_the_shared_param_to_a_store_and_a_saturating_sum() {
    for body in [
        "lock n { n = 5; }",
        "lock n budget 5us { n +|= 1; }",
        "lock n { n -|= 1; }",
    ] {
        let items = shared_program("u8", body).unwrap_or_else(|e| panic!("`{body}`: {e:?}"));
        assert_eq!(lock_stmts(&items).len(), 1, "`{body}`");
    }
}

#[test]
fn a_lock_budget_is_carried_in_seconds() {
    let items = shared_program("u8", "lock n budget 5us { n = 5; }").expect("builds");
    let Stmt::Lock { budget_s, .. } = lock_stmts(&items)[0] else {
        panic!("lock")
    };
    assert_eq!(*budget_s, Some(Exact::ratio(5, 1_000_000).expect("ratio")));
}

#[test]
fn a_lock_without_a_budget_carries_none() {
    let items = shared_program("u8", "lock n { n = 5; }").expect("builds");
    let Stmt::Lock { budget_s, .. } = lock_stmts(&items)[0] else {
        panic!("lock")
    };
    assert_eq!(*budget_s, None);
}

#[test]
fn a_touch_outside_or_after_the_lock_is_q34101_and_the_note_names_the_object() {
    for body in ["n +|= 1;", "lock n { n = 5; } n = 6;"] {
        let got = shared_program("u8", body);
        assert_eq!(codes(got.clone()), ["Q34101"], "`{body}`");
        let Err(FrontFailure::User(ds)) = got else {
            panic!("findings")
        };
        let text = format!("{:?}", ds[0]);
        assert!(text.contains("`cnt`") && text.contains("`n`"), "{text}");
    }
}

#[test]
fn a_lock_that_is_not_one_shared_param_with_a_typed_body_is_refused() {
    for body in [
        "lock led { n = 1; }",
        "lock (n, n) { n = 1; }",
        "lock n { lock n { n = 1; } }",
    ] {
        assert!(
            refused(shared_program("u8", body)).contains("lock"),
            "`{body}`"
        );
    }
    assert_eq!(
        codes(shared_program("u8", "lock n { n = 300; }")),
        ["R25001"]
    );
}

#[test]
fn return_ends_a_release_and_takes_no_value() {
    // N14-L472: `return;` is a statement of a task, alone or in an arm.
    let items = program(
        "let v = l.get() orelse return; if v.vel > 100 { return; } return;",
        "",
    )
    .expect("typed");
    let body = &items.tasks[0].body;
    assert!(matches!(body.get(2), Some(Stmt::Return { .. })), "{body:?}");
    let Some(Stmt::Branch { then, .. }) = body.get(1) else {
        panic!("want a branch, got {body:?}");
    };
    assert!(matches!(then.as_slice(), [Stmt::Return { .. }]));
    let why = refused(program("return 3;", ""));
    assert!(why.contains("`return;` with no value"), "{why}");
}

#[test]
fn a_named_const_and_a_field_are_operands_of_a_comparison() {
    // N14-L472: the operand is kept by name; the lowering resolves a `const` and a field.
    let items = program(
        "let v = l.get() orelse return; let h = s.read() catch return; \
         if h.hi < v_trip { return; } if v.vel >= limit { return; }",
        "const v_trip = 1.2V; const limit = 100;",
    )
    .expect("typed");
    let body = &items.tasks[0].body;
    let Some(Stmt::Branch { cond, .. }) = body.get(2) else {
        panic!("want a branch, got {body:?}");
    };
    let Rich::Cmp { r, .. } = cond else {
        panic!("want a comparison, got {cond:?}");
    };
    assert_eq!(**r, Rich::Bound(Symbol::new("v_trip")));
    assert_eq!(
        codes(program(
            "let v = l.get() orelse return; if v.vel > nowhere { return; }",
            ""
        )),
        ["R20201"]
    );
}

#[test]
fn and_joins_two_bool_operands_in_an_initialiser_a_store_and_a_condition() {
    // N14-L476: `and` on `bool`s is ordinary logic (precedence table, boolean-and group).
    let items = program(
        "let both = on and not on; on = both and on; if on and both { return; }",
        "",
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    let body = &items.tasks[0].body;
    let Some(Stmt::Let { value, .. }) = body.first() else {
        panic!("want a let, got {body:?}");
    };
    assert!(matches!(value, Expr::And(..)), "{value:?}");
    let Some(Stmt::Assign { value, .. }) = body.get(1) else {
        panic!("want an assign, got {body:?}");
    };
    assert!(matches!(value, Expr::And(..)), "{value:?}");
    let Some(Stmt::If { cond, .. }) = body.get(2) else {
        panic!("want an if, got {body:?}");
    };
    assert!(matches!(cond, Expr::And(..)), "{cond:?}");
}

#[test]
fn and_on_a_number_is_r25301_and_mixing_with_or_stays_r10205() {
    assert_eq!(codes(program("on = 1 and on;", "")), ["R25301"]);
    // `a and b or c` has no precedence relation: the existing precedence rule answers first.
    assert_eq!(codes(program("on = on and on or on;", "")), ["R10205"]);
}

#[test]
fn or_joins_two_bool_operands_in_an_initialiser_a_store_and_a_condition() {
    // N14-L477: `or` on `bool`s is ordinary logic (precedence table, boolean-or group).
    let items = program(
        "let either = on or not on; on = either or on; if on or either { return; }",
        "",
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    let body = &items.tasks[0].body;
    let Some(Stmt::Let { value, .. }) = body.first() else {
        panic!("want a let, got {body:?}");
    };
    assert!(matches!(value, Expr::Or(..)), "{value:?}");
    let Some(Stmt::Assign { value, .. }) = body.get(1) else {
        panic!("want an assign, got {body:?}");
    };
    assert!(matches!(value, Expr::Or(..)), "{value:?}");
    let Some(Stmt::If { cond, .. }) = body.get(2) else {
        panic!("want an if, got {body:?}");
    };
    assert!(matches!(cond, Expr::Or(..)), "{cond:?}");
}

#[test]
fn or_chains_left_to_right_and_a_number_operand_is_r25301() {
    let items = program("on = on or on or not on;", "").unwrap_or_else(|e| panic!("{e:?}"));
    let Some(Stmt::Assign { value, .. }) = items.tasks[0].body.first() else {
        panic!("want an assign");
    };
    let Expr::Or(left, _) = value else {
        panic!("want an or, got {value:?}");
    };
    assert!(matches!(**left, Expr::Or(..)), "{left:?}");
    assert_eq!(codes(program("on = 1 or on;", "")), ["R25301"]);
    // `a or b and c` has no precedence relation either.
    assert_eq!(codes(program("on = on or on and on;", "")), ["R10205"]);
}

#[test]
fn hyst_within_orelse_and_const_writes_stay_refused_by_name() {
    for (body, word) in [
        (
            "static m: bool hyst(on: 1 < 2, off: 1 > 2) = false;",
            "hyst",
        ),
        ("let v = l.get() within 2ms orelse return;", "within"),
    ] {
        let why = refused(program(body, ""));
        assert!(why.contains(word), "`{body}`: {why}");
    }
}

#[test]
fn and_over_a_handle_value_comparison_is_not_built() {
    let why = refused(program(
        "let v = l.get() orelse return; if v.vel > 100 and on { return; }",
        "",
    ));
    assert!(why.contains("form: \"and\""), "{why}");
}

/// Blinky with its task parameter spelled `ty`.
fn with_led_type(ty: &str) -> Result<Items, FrontFailure> {
    let src = String::from_utf8(read(BLINKY)).expect("utf-8");
    assert!(src.contains(BLINK_TASK));
    let src = src.replace(BLINK_TASK, &BLINK_TASK.replace("Pin[Output]", ty));
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items)
}

#[test]
fn a_pin_with_or_without_a_name_in_the_type_reads_as_an_output_parameter() {
    for ty in ["Pin[Output]", "Pin<PA5>[Output]"] {
        let items = with_led_type(ty).unwrap_or_else(|e| panic!("{ty}: {e:?}"));
        assert_eq!(items.tasks[0].params[0].ty, ParamTy::Output, "{ty}");
    }
}

#[test]
fn the_old_pin_spellings_are_names_that_are_no_type() {
    for ty in ["Output", "Output<PA5>", "Input"] {
        assert_eq!(codes(with_led_type(ty)), ["R20201"], "{ty}");
    }
}

/// The program of one side of a conformance case, checked.
fn case_side(case: &str, side: &str) -> Result<Items, FrontFailure> {
    let src = read(&format!("conformance/quartzite/{case}/{side}/src/main.qz"));
    let (facts, board) = world();
    let files = [File {
        path: "src/main.qz",
        bytes: &src,
    }];
    check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items)
}

#[test]
fn the_pin_type_conformance_cases_accept_the_new_spelling_and_refuse_the_old() {
    for case in [
        "R20201_name_unresolved__output_bare",
        "R20201_name_unresolved__output_with_pin_name",
    ] {
        let ok = case_side(case, "accept").unwrap_or_else(|e| panic!("{case} accept: {e:?}"));
        assert_eq!(ok.tasks[0].params[0].ty, ParamTy::Output, "{case}");
        assert_eq!(codes(case_side(case, "refuse")), ["R20201"], "{case}");
    }
}

/// Blinky whose task takes `ty` and only reads it (an input pin has no `.set`).
fn with_input_type(ty: &str) -> Result<Items, FrontFailure> {
    let src = String::from_utf8(read(BLINKY)).expect("utf-8");
    let task = format!("task blink(led: {ty}) {{ static on: bool = false; on = not on; }}");
    let src = src.replace(BLINK_TASK, &task);
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items)
}

#[test]
fn a_pin_input_parameter_with_or_without_a_name_reads_as_an_input_pin() {
    for ty in ["Pin[Input]", "Pin<PA5>[Input]"] {
        let items = with_input_type(ty).unwrap_or_else(|e| panic!("{ty}: {e:?}"));
        assert_eq!(items.tasks[0].params[0].ty.spelling(), "Pin[Input]", "{ty}");
    }
}

#[test]
fn a_pin_name_in_the_bracket_form_that_the_board_does_not_wire_is_refused() {
    for ty in ["Pin<PB9>[Input]", "Pin<PB9>[Output]"] {
        assert_eq!(codes(with_led_type(ty)), ["R20201"], "{ty}");
    }
}

#[test]
fn a_pin_name_in_lower_or_mixed_case_is_unresolved_and_the_message_names_the_upper_case_pin() {
    for ty in ["Pin<pa5>[Input]", "Pin<Pa5>[Input]", "Pin<pa5>[Output]"] {
        let Err(FrontFailure::User(ds)) = with_input_type(ty) else {
            panic!("{ty}: want findings");
        };
        assert_eq!(ds.len(), 1, "{ty}");
        assert_eq!(ds[0].code().to_string(), "R20201", "{ty}");
        let text = regolith_diag::render_text(&ds[0], regolith_diag::Registry::builtin())
            .expect("renders");
        assert!(text.contains("`PA5`"), "{ty}: {text}");
    }
    assert!(with_input_type("Pin<PA5>[Input]").is_ok());
}

#[test]
fn an_input_pin_has_no_set() {
    let why = refused(with_led_type("Pin[Input]"));
    assert!(why.contains("set"), "{why}");
}

#[test]
fn a_pin_state_other_than_input_or_output_is_refused() {
    for ty in ["Pin[Floating]", "Pin<PA5>[Analog]", "Pin[Input | Output]"] {
        let why = refused(with_input_type(ty));
        assert!(why.contains("Pin"), "{ty}: {why}");
    }
}

#[test]
fn the_input_pin_conformance_case_accepts_and_refuses_by_pin_name() {
    let case = "R20201_name_unresolved__input_pin_unknown";
    let ok = case_side(case, "accept").unwrap_or_else(|e| panic!("{case} accept: {e:?}"));
    assert_eq!(ok.tasks[0].params[0].ty.spelling(), "Pin[Input]");
    assert_eq!(codes(case_side(case, "refuse")), ["R20201"]);
}
