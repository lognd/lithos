//! The quartzite spelling refusals Q103xx (stage 1) and Q203xx (stage 2): each full case of
//! `conformance/quartzite` is run through `qz check` on both sides, in a scratch copy of the
//! `examples/bldc_esc` workspace. The refuse side is refused with the case code at the stated place
//! and with its words; the accept side exits 0. Cases whose emitter is not built are in `PENDING`
//! and run by an ignored test (red-until); the stub cases are skipped.

use std::path::{Path, PathBuf};
use std::process::Command;

use quartzite_corpus::repo_root;

/// Cases whose refuse and accept sides both hold today.
const RUN: [&str; 3] = [
    "Q10321_spelling_deleted_policy_entry",
    "Q20324_spelling_orelse_or_catch__latest_get",
    "Q20324_spelling_orelse_or_catch__sensor_read",
];

/// Cases whose refuse side holds today and whose accept side is not built: the accept program
/// calls a fn, and `qz check` lowers every call, which is not built (exit 3). Only the refuse
/// side is asserted; `needs` names the ticket for the accept side.
const REFUSE_ONLY: [(&str, &str); 5] = [
    (
        "Q34123_error_dropped_on_return",
        "emitter ticket ~1506M2J: accept side (a call is not lowered)",
    ),
    (
        "Q34123_error_dropped_on_return__arm_over_plain_error",
        "emitter ticket ~1506M2J: accept side (a call is not lowered)",
    ),
    (
        "Q34123_error_dropped_on_return__error_arm",
        "emitter ticket ~1506M2J: accept side (a call is not lowered)",
    ),
    (
        "Q34123_error_dropped_on_return__named_arm",
        "emitter ticket ~1506M2J: accept side (a call is not lowered)",
    ),
    (
        "Q34123_error_dropped_on_return__rest_arm",
        "emitter ticket ~1506M2J: accept side (a call is not lowered)",
    ),
];

/// `(case dir, needs)`: the case is written, its emitter is not built or does not yet agree.
/// No refuse side exits 0 today (no fail-open gap): each is refused with another code or is not
/// built (exit 3). Q10323 is refused with its code at 2:72; the case states 2:96 (the value).
const PENDING: [(&str, &str); 69] = [
    // observed: refuse Q10301 at the case position (holds)
    //           accept not built `fn`
    (
        "Q10301_spelling_outcome_none_member",
        "emitter ticket unfiled: Q10301 accept side (fn items are not built)",
    ),
    // observed: refuse R10207 operator_whitespace_asymmetric at 12:34
    //           accept not built `first`
    (
        "Q10302_spelling_chain_mark_question",
        "emitter ticket unfiled: Q10302",
    ),
    // observed: refuse not built `:`
    //           accept not built `:`
    (
        "Q10303_spelling_pipeline_stage_method_arg",
        "emitter ticket unfiled: Q10303",
    ),
    // observed: refuse not built `[`
    //           accept ok
    (
        "Q10304_spelling_unit_product_dot",
        "emitter ticket unfiled: Q10304",
    ),
    // observed: refuse not built `u16`
    //           accept not built `wrapping`
    (
        "Q10308_spelling_wrap_store_mode",
        "emitter ticket unfiled: Q10308",
    ),
    // observed: refuse not built `wait_ready`
    //           accept not built `wait_ready`
    (
        "Q10309_spelling_poll_timeout",
        "emitter ticket unfiled: Q10309",
    ),
    // observed: refuse not built `on`
    //           accept R20201 name_unresolved at 13:1
    (
        "Q10310_spelling_run_on_event",
        "emitter ticket unfiled: Q10310",
    ),
    // observed: refuse R10204 keyword_foreign at 13:1
    //           accept R20201 name_unresolved at 13:1
    (
        "Q10311_spelling_arrow_kind_word",
        "emitter ticket unfiled: Q10311",
    ),
    // observed: refuse not built `release.panic_sites`
    //           accept ok
    (
        "Q10312_spelling_panic_sites_policy",
        "emitter ticket unfiled: Q10312",
    ),
    // observed: refuse R10207 operator_whitespace_asymmetric at 15:14
    //           accept not built `anytime`
    (
        "Q10313_spelling_absent_converges_word",
        "emitter ticket unfiled: Q10313",
    ),
    // observed: refuse not built `await_until`
    //           accept not built `await`
    (
        "Q10314_spelling_await_until",
        "emitter ticket unfiled: Q10314",
    ),
    // observed: refuse R10102 reserved_word_as_name at 11:23
    //           accept not built `atomic`
    (
        "Q10315_spelling_body_within_for_budget",
        "emitter ticket unfiled: Q10315",
    ),
    // observed: refuse not built `fn`
    //           accept not built `fn`
    ("Q10316_spelling_match_vs", "emitter ticket unfiled: Q10316"),
    // observed: refuse not built `fn`
    //           accept not built `fn`
    (
        "Q10317_spelling_divmod_operator",
        "emitter ticket unfiled: Q10317",
    ),
    // observed: refuse not built `error`
    //           accept not built `error`
    (
        "Q10318_spelling_inferred_set_lone_bang",
        "emitter ticket unfiled: Q10318",
    ),
    // observed: refuse R20201 name_unresolved at 11:1
    //           accept R20201 name_unresolved at 11:1
    (
        "Q10320_spelling_empty_type_never",
        "emitter ticket unfiled: Q10320",
    ),
    // observed: refuse not built `reset`
    //           accept Q37202 decision_watchdog_missing at 11:1
    (
        "Q10322_spelling_panic_policy_reset",
        "emitter ticket unfiled: Q10322",
    ),
    // observed: refuse Q10323 spelling_lint_level_warn at 2:72
    //           accept ok
    (
        "Q10323_spelling_lint_level_warn",
        "emitter ticket unfiled: Q10323",
    ),
    // observed: refuse not built `pick`
    //           accept not built `pick`
    (
        "Q10324_spelling_outcome_bang_question",
        "emitter ticket unfiled: Q10324",
    ),
    // observed: refuse not built `:`
    //           accept not built `:`
    (
        "Q10325_spelling_pipeline_stage_field_arg",
        "emitter ticket unfiled: Q10325",
    ),
    // observed: refuse not built `type`
    //           accept not built `type`
    (
        "Q10326_spelling_tf_at_sample_rate",
        "emitter ticket unfiled: Q10326",
    ),
    // observed: refuse not built `budget`
    //           accept not built `budget`
    (
        "Q10327_spelling_absent_softfloat_none",
        "emitter ticket unfiled: Q10327",
    ),
    // observed: refuse R20201 name_unresolved at 11:1
    //           accept R20201 name_unresolved at 11:1
    (
        "Q10328_spelling_same_bits_operator",
        "emitter ticket unfiled: Q10328",
    ),
    // observed: refuse not built `keep_sensor`
    //           accept R20201 name_unresolved at 11:1
    (
        "Q10329_spelling_inferred_arg_dotdot",
        "emitter ticket unfiled: Q10329",
    ),
    // observed: refuse not built `assume_timing`
    //           accept Q37202 decision_watchdog_missing at 13:1
    (
        "Q10331_spelling_waiver_assume_timing",
        "emitter ticket unfiled: Q10331",
    ),
    // observed: refuse not built `sensor`
    //           accept not built `sensor`
    (
        "Q10332_spelling_waiver_dc",
        "emitter ticket unfiled: Q10332",
    ),
    // observed: refuse not built `fuses`
    //           accept not built `fuses`
    (
        "Q10334_spelling_waiver_hv_only",
        "emitter ticket unfiled: Q10334",
    ),
    // observed: refuse not built `measured`
    //           accept Q37202 decision_watchdog_missing at 11:1
    (
        "Q10336_spelling_waiver_measured",
        "emitter ticket unfiled: Q10336",
    ),
    // observed: refuse not built `give_up`
    //           accept R20201 name_unresolved at 11:1
    (
        "Q10338_spelling_optional_noreturn",
        "emitter ticket unfiled: Q10338",
    ),
    // observed: refuse not built `ident`
    //           accept ok
    (
        "Q10339_spelling_bang_noreturn",
        "emitter ticket unfiled: Q10339",
    ),
    // observed: refuse not built `give_up`
    //           accept R20201 name_unresolved at 11:1
    (
        "Q10340_spelling_noreturn_outcome",
        "emitter ticket unfiled: Q10340",
    ),
    // observed: refuse not built `var`
    //           accept Q37209 decision_task_deadline_missing at 12:1
    (
        "Q10341_spelling_top_level_var",
        "emitter ticket unfiled: Q10341",
    ),
    // observed: refuse not built `state`
    //           accept Q37209 decision_task_deadline_missing at 12:1
    (
        "Q10342_spelling_top_level_state",
        "emitter ticket unfiled: Q10342",
    ),
    // observed: refuse not built `type`
    //           accept not built `type`
    (
        "Q10344_spelling_tf_fs_parameter",
        "emitter ticket unfiled: Q10344",
    ),
    // observed: refuse Q37209 decision_task_deadline_missing at 13:1
    //           accept Q37209 decision_task_deadline_missing at 13:1
    (
        "Q10349_graph_query_retired",
        "emitter ticket unfiled: Q10349",
    ),
    // observed: refuse not built `priority`
    //           accept Q37209 decision_task_deadline_missing at 12:1
    ("Q10350_numeric_priority", "emitter ticket unfiled: Q10350"),
    // observed: refuse not built `pass`
    //           accept not built `pass`
    (
        "Q20301_spelling_as_outcome_conversion",
        "emitter ticket unfiled: Q20301",
    ),
    // observed: refuse R25313 unit_unknown at 11:15
    //           accept R25313 unit_unknown at 11:15
    (
        "Q20302_spelling_kelvin_as_delta",
        "emitter ticket unfiled: Q20302",
    ),
    // observed: refuse not built `static`
    //           accept ok
    (
        "Q20303_spelling_static_immutable",
        "emitter ticket unfiled: Q20303",
    ),
    // observed: refuse not built `:`
    //           accept R10201 syntax_unexpected at 12:27
    (
        "Q20304_spelling_set_bits_update",
        "emitter ticket unfiled: Q20304",
    ),
    // observed: refuse not built `flags`
    //           accept not built `flags`
    ("Q20305_spelling_flag_has", "emitter ticket unfiled: Q20305"),
    // observed: refuse not built `:`
    //           accept not built `:`
    (
        "Q20306_spelling_from_bits",
        "emitter ticket unfiled: Q20306",
    ),
    // observed: refuse R10201 syntax_unexpected at 11:1
    //           accept not built `A`
    (
        "Q20307_spelling_sensor_shared_mux",
        "emitter ticket unfiled: Q20307",
    ),
    // observed: refuse R25313 unit_unknown at 11:16
    //           accept R25313 unit_unknown at 11:16
    (
        "Q20308_spelling_ohm_r_alias",
        "emitter ticket unfiled: Q20308",
    ),
    // observed: refuse R20201 name_unresolved at 11:1
    //           accept R20201 name_unresolved at 11:1
    (
        "Q20309_spelling_round_half_up",
        "emitter ticket unfiled: Q20309",
    ),
    // observed: refuse not built `pass`
    //           accept not built `pass`
    (
        "Q20310_spelling_as_option_conversion",
        "emitter ticket unfiled: Q20310",
    ),
    // observed: refuse not built `flags`
    //           accept not built `flags`
    (
        "Q20314_spelling_flag_set_bits",
        "emitter ticket unfiled: Q20314",
    ),
    // observed: refuse R10103 unit_bare_si_prefix at 11:16
    //           accept R25313 unit_unknown at 11:16
    (
        "Q20315_spelling_ohm_rkm_code",
        "emitter ticket unfiled: Q20315",
    ),
    // observed: refuse not built `type`
    //           accept not built `type`
    (
        "Q20316_spelling_tf_uppercase_type",
        "emitter ticket unfiled: Q20316",
    ),
    (
        "Q20324_spelling_orelse_or_catch",
        "emitter ticket unfiled: Q20324 (fn, event, queue items are not built)",
    ),
    (
        "Q20324_spelling_orelse_or_catch__await_within",
        "emitter ticket unfiled: Q20324 (fn, event, queue items are not built)",
    ),
    (
        "Q20324_spelling_orelse_or_catch__block",
        "emitter ticket unfiled: Q20324 (fn, event, queue items are not built)",
    ),
    (
        "Q20324_spelling_orelse_or_catch__block_optional",
        "emitter ticket unfiled: Q20324 (fn, event, queue items are not built)",
    ),
    (
        "Q20324_spelling_orelse_or_catch__call_within",
        "emitter ticket unfiled: Q20324 (fn, event, queue items are not built)",
    ),
    (
        "Q20324_spelling_orelse_or_catch__catch_on_optional",
        "emitter ticket unfiled: Q20324 (fn, event, queue items are not built)",
    ),
    (
        "Q20324_spelling_orelse_or_catch__chain",
        "emitter ticket unfiled: Q20324 (fn, event, queue items are not built)",
    ),
    (
        "Q20324_spelling_orelse_or_catch__chain_optional",
        "emitter ticket unfiled: Q20324 (fn, event, queue items are not built)",
    ),
    (
        "Q20324_spelling_orelse_or_catch__continue",
        "emitter ticket unfiled: Q20324 (fn, event, queue items are not built)",
    ),
    (
        "Q20324_spelling_orelse_or_catch__continue_optional",
        "emitter ticket unfiled: Q20324 (fn, event, queue items are not built)",
    ),
    (
        "Q20324_spelling_orelse_or_catch__queue_push",
        "emitter ticket unfiled: Q20324 (fn, event, queue items are not built)",
    ),
    (
        "Q20324_spelling_orelse_or_catch__return",
        "emitter ticket unfiled: Q20324 (fn, event, queue items are not built)",
    ),
    (
        "Q20324_spelling_orelse_or_catch__return_optional",
        "emitter ticket unfiled: Q20324 (fn, event, queue items are not built)",
    ),
    (
        "Q20324_spelling_orelse_or_catch__within_block",
        "emitter ticket unfiled: Q20324 (fn, event, queue items are not built)",
    ),
    (
        "Q25815_outcome_op_on_non_outcome__after_block",
        "emitter ticket unfiled: Q25815 (after blocks are not built)",
    ),
    (
        "Q25818_absent_and_failed_joined",
        "emitter ticket unfiled: Q25818 (fn items are not built)",
    ),
    (
        "Q25818_absent_and_failed_joined__call",
        "emitter ticket unfiled: Q25818 (fn items are not built)",
    ),
    (
        "Q25818_absent_and_failed_joined__catch",
        "emitter ticket unfiled: Q25818 (fn items are not built)",
    ),
    (
        "Q25818_absent_and_failed_joined__within",
        "emitter ticket unfiled: Q25818 (fn items are not built)",
    ),
    (
        "Q34123_error_dropped_on_return__interrupt",
        "emitter ticket ~1506M2J: Q34123 (`source` items and an interrupt `fn` body are not built)",
    ),
];

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn clean(dir: &Path) {
    if dir.exists() {
        std::fs::remove_dir_all(dir).expect("the scratch directory is removed");
    }
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("mkdir");
    for e in std::fs::read_dir(from).expect("a directory") {
        let p = e.expect("an entry").path();
        let dst = to.join(p.file_name().expect("a name"));
        if p.is_dir() {
            copy_dir(&p, &dst);
        } else {
            std::fs::copy(&p, &dst).expect("copy");
        }
    }
}

/// A scratch copy of the ESC workspace with the netlist of its board written, and no prelude.
fn workspace(tag: &str) -> PathBuf {
    let ws = std::env::temp_dir().join(format!("qz_spelling_{}_{tag}", std::process::id()));
    clean(&ws);
    copy_dir(&repo_root().join("examples/bldc_esc"), &ws);
    clean(&ws.join(".lithos"));
    std::fs::remove_file(ws.join("firmware/prelude.qz")).expect("the prelude");
    clean(&ws.join("firmware/tests"));
    let run = ws.join(".lithos/run/board/cuprite");
    std::fs::create_dir_all(&run).expect("mkdir");
    std::fs::copy(
        repo_root().join("conformance/quartzite/_fixtures/bldc_esc/board_netlist.lart"),
        run.join("esc_a@r1.board_netlist.lart"),
    )
    .expect("the netlist");
    ws
}

/// The lines of the shipped firmware that go before the case: a case that states its own `policy`
/// or `runtime` item follows the lines before that item (the `use`, or the `use` and `policy`); any
/// other case follows the `use`, `policy` and `runtime` items and the reset-cause `let`.
fn head_of(firmware: &str, src: &str) -> String {
    let own = |key: &str| src.lines().any(|l| l.starts_with(key));
    let stop = if own("policy ") {
        "policy "
    } else if own("runtime ") {
        "runtime "
    } else {
        "let cause"
    };
    let end = firmware.find(stop).expect("the shipped item");
    let head = &firmware[..end];
    if stop == "let cause" && src.contains("(ia") {
        // a case that runs a task on the board sensor `ia`: the shipped lines to the first task
        // `ia` of the shipped firmware is a triggered take, which `every` cannot run (Q31105); the
        // case's `ia` is the free-running channel of `vbus`.
        let task = firmware.find("task current").expect("the first task");
        let free =
            "let ia = adc2.ch(3).sense(from: board.v_bus, bandwidth: 5kHz, alias_margin: 20dB);";
        let mut out = String::new();
        for l in firmware[..task].split_inclusive('\n') {
            if l.starts_with("let ia = ") {
                out.push_str(free);
                out.push('\n');
            } else if !l.starts_with("let vbus = ") && !l.starts_with("let ib = ") {
                out.push_str(l);
            }
        }
        out
    } else if stop == "let cause" {
        format!("{head}let cause = board.reset_cause;\n")
    } else {
        head.to_owned()
    }
}

/// What follows a case that states its own `policy` (the shipped `runtime` block) or `runtime`
/// item: the reset-cause `let`, which a program must read (`Q37203 decision_reset_cause_unread`).
fn tail_of(firmware: &str, src: &str) -> String {
    let own = |key: &str| src.lines().any(|l| l.starts_with(key));
    let cause = "let cause = board.reset_cause;\n";
    if !own("policy ") && !own("runtime ") && !own("watchdog ") {
        // a task that runs `every` is watched (21.4): the watchdog line of the shipped firmware
        let tasks: Vec<&str> = src
            .lines()
            .filter(|l| l.starts_with("run ") && l.contains(" every "))
            .filter_map(|l| l["run ".len()..].split('(').next())
            .collect();
        if !tasks.is_empty() {
            let watch: String = tasks.iter().flat_map(|t| [" watch ", t, ";"]).collect();
            return format!(
                "watchdog board.iwdg every 250ms startup 1.5s window 50% {{{watch} }}\n"
            );
        }
    }
    if own("policy ") {
        let rt = firmware.find("runtime {").expect("the runtime block");
        let end = firmware.find("let cause").expect("the cause let");
        format!("{}{cause}", &firmware[rt..end])
    } else if own("runtime ") {
        cause.to_owned()
    } else {
        String::new()
    }
}

/// `qz check` of `firmware` in `ws`: the exit code and the output.
fn check(ws: &Path, firmware: &str) -> (Option<i32>, String) {
    std::fs::write(ws.join("firmware/esc.qz"), firmware).expect("write");
    let out = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg("check")
        .current_dir(ws)
        .output()
        .expect("qz runs");
    let all = [out.stdout, out.stderr].concat();
    (
        out.status.code(),
        String::from_utf8_lossy(&all).into_owned(),
    )
}

/// The value of `key = "..."` or the strings of `key = [..]` in an `expect.toml`.
fn strings(expect: &str, key: &str) -> Vec<String> {
    let line = expect
        .lines()
        .find(|l| l.starts_with(&format!("{key} = ")))
        .unwrap_or_else(|| panic!("no `{key}` in {expect}"));
    line.split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// The shipped prelude is beside item-only cases (no `task`, no `run`).
fn set_prelude(ws: &Path, src: &str) {
    let at = ws.join("firmware/prelude.qz");
    if !src.contains("task ") && !src.contains("runtime ") && !src.contains("policy ") {
        let shipped = repo_root().join("examples/bldc_esc/firmware/prelude.qz");
        std::fs::copy(shipped, at).expect("the prelude");
    } else if at.exists() {
        std::fs::remove_file(at).expect("rm");
    }
}

/// Runs one case in `ws`; returns what went wrong.
fn run_case(ws: &Path, name: &str, accept: bool) -> Vec<String> {
    let case = repo_root().join("conformance/quartzite").join(name);
    let expect = read(&case.join("expect.toml"));
    let code = strings(&expect, "code").remove(0);
    let at = strings(&expect, "at").remove(0);
    let mut parts = at.rsplitn(3, ':');
    let col = parts.next().expect("a column");
    let line: usize = parts.next().and_then(|l| l.parse().ok()).expect("a line");
    let refuse = read(&case.join("refuse/src/main.qz"));
    set_prelude(ws, &refuse);
    let shipped = read(&repo_root().join("examples/bldc_esc/firmware/esc.qz"));
    let head = head_of(&shipped, &refuse);
    let tail = tail_of(&shipped, &refuse);
    let side = |s: &str| format!("{head}{}{tail}", read(&case.join(s).join("src/main.qz")));
    let mut failures = Vec::new();
    let (status, out) = check(ws, &side("refuse"));
    let place = format!(
        "--> firmware/esc.qz:{}:{col}\n",
        line + head.lines().count()
    );
    let mut wanted = vec![code, place];
    wanted.extend(strings(&expect, "message_contains"));
    if status == Some(0) || wanted.iter().any(|w| !out.contains(w.as_str())) {
        failures.push(format!(
            "{name} refuse: want {wanted:?}, got {status:?}\n{out}"
        ));
    }
    if !accept {
        return failures;
    }
    let (status, out) = check(ws, &side("accept"));
    if status != Some(0) {
        failures.push(format!("{name} accept: got {status:?}\n{out}"));
    }
    failures
}

fn run_all(tag: &str, names: &[&str], accept: bool) -> Vec<String> {
    let ws = workspace(tag);
    let failures: Vec<String> = names
        .iter()
        .flat_map(|n| run_case(&ws, n, accept))
        .collect();
    clean(&ws);
    failures
}

#[test]
fn spelling_run_cases() {
    let failures = run_all("run", &RUN, true);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn spelling_refuse_only_cases() {
    let names: Vec<&str> = REFUSE_ONLY.iter().map(|(n, _)| *n).collect();
    let failures = run_all("refuse_only", &names, false);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
#[ignore = "red-until: emitter not built (see PENDING needs)"]
fn spelling_pending_cases() {
    let names: Vec<&str> = PENDING.iter().map(|(n, _)| *n).collect();
    let failures = run_all("pending", &names, true);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Every pending case is a full case of a registered code.
#[test]
fn spelling_pending_are_well_formed() {
    let codes = include_str!("../../../../docs/spec/CODES.md");
    let rows = PENDING
        .iter()
        .chain(REFUSE_ONLY.iter())
        .copied()
        .chain(RUN.iter().map(|n| (*n, "")));
    for (name, needs) in rows {
        let case = repo_root().join("conformance/quartzite").join(name);
        assert!(case.join("refuse/src").is_dir(), "{name}: no refuse/src");
        assert!(case.join("accept/src").is_dir(), "{name}: no accept/src");
        let expect = read(&case.join("expect.toml"));
        assert!(!expect.contains("status = \"stub\""), "{name}: a stub");
        let (code, slug) = (
            strings(&expect, "code").remove(0),
            strings(&expect, "slug").remove(0),
        );
        assert!(
            codes.contains(&format!("`{code} {slug}`")),
            "{name}: {code} {slug} not in CODES.md"
        );
        assert!(
            needs.is_empty()
                || needs.starts_with("emitter ticket unfiled: ")
                || needs.starts_with("emitter ticket ~"),
            "{name}: {needs}"
        );
    }
}

/// The shipped firmware head that precedes `item`.
fn none_head(item: &str) -> String {
    let shipped = read(&repo_root().join("examples/bldc_esc/firmware/esc.qz"));
    head_of(&shipped, item)
}

/// `qz check` of `item` after `head`: the status and the output.
fn none_program(tag: &str, head: &str, item: &str) -> (Option<i32>, String) {
    let ws = workspace(tag);
    set_prelude(&ws, item);
    let run = check(&ws, &format!("{head}{item}"));
    clean(&ws);
    run
}

/// The `--> firmware/esc.qz:line:col` of the first byte of `needle` in `item`, `before` lines in.
fn none_place(item: &str, needle: &str, before: usize) -> String {
    let line = item.lines().position(|l| l.contains(needle)).expect("line");
    let col = item
        .lines()
        .nth(line)
        .and_then(|l| l.find(needle))
        .expect("col");
    format!("--> firmware/esc.qz:{}:{}\n", line + before + 1, col + 1)
}

fn assert_none_refused(tag: &str, item: &str, needle: &str) {
    let head = none_head(item);
    let (status, out) = none_program(tag, &head, item);
    let place = none_place(item, needle, head.lines().count());
    assert_ne!(status, Some(0), "{out}");
    assert!(out.contains("Q10301 spelling_outcome_none_member"), "{out}");
    assert!(out.contains(&place), "want {place}\n{out}");
    assert!(!out.contains("no such member"), "{out}");
}

/// `error.none` in a fn body is `Q10301 spelling_outcome_none_member` at stage 1.
#[test]
fn error_none_expression_in_a_fn_body_is_q10301() {
    let item = "error LookupError = Missing;\nfn find(k: u8) -> ?u8!Missing {\n    if k == 0 { return error.none; }\n    k\n}\n";
    assert_none_refused("expr", item, "none;");
}

/// `error.none =>` as a match pattern is `Q10301 spelling_outcome_none_member` at stage 1.
#[test]
fn error_none_match_pattern_is_q10301() {
    let item = "error LookupError = Missing;\nfn find(k: u8) -> u8 {\n    match lookup(k) { error.none => 0, ok(v) => v, _ => 1 }\n}\n";
    assert_none_refused("pattern", item, "none =>");
}

/// The shipped firmware with `from` written as `to` on the first match at `line` (1-based);
/// returns the program and the 1-based column of the word.
fn swap_word(line: usize, from: &str, to: &str) -> (String, usize) {
    let shipped = read(&repo_root().join("examples/bldc_esc/firmware/esc.qz"));
    let mut out = String::new();
    let mut col = 0;
    for (i, l) in shipped.split_inclusive('\n').enumerate() {
        if i + 1 == line {
            let at = l
                .find(from)
                .unwrap_or_else(|| panic!("`{from}` not on line {line}"));
            col = at + 1;
            out.push_str(&l[..at]);
            out.push_str(to);
            out.push_str(&l[at + from.len()..]);
        } else {
            out.push_str(l);
        }
    }
    (out, col)
}

/// In `examples/bldc_esc` the wrong word on line 28, 29 or 35 prints one `Q20324` finding at the
/// word and exits 1; the lines that use the value print no "not built" over it.
#[test]
fn the_wrong_word_in_the_esc_example_is_one_q20324_at_the_word() {
    let ws = workspace("esc_wrong_word");
    let cases = [
        (28, "orelse", "catch", "can be absent"),
        (29, "catch", "orelse", "can fail"),
        (35, "catch", "orelse", "can fail"),
    ];
    let mut failures = Vec::new();
    for (line, right, wrong, words) in cases {
        let (src, col) = swap_word(line, right, wrong);
        let (status, out) = check(&ws, &src);
        let place = format!("--> firmware/esc.qz:{line}:{col}\n");
        let one = out.matches("Q20324 spelling_orelse_or_catch").count() == 1;
        if status != Some(1) || !one || !out.contains(&place) || !out.contains(words) {
            failures.push(format!(
                "line {line}: want one Q20324 at {place}, got {status:?}\n{out}"
            ));
        }
        if out.contains("not built") {
            failures.push(format!(
                "line {line}: a \"not built\" hides the finding\n{out}"
            ));
        }
    }
    clean(&ws);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The shipped firmware, with each word as written, has no `Q20324`.
#[test]
fn the_right_words_in_the_esc_example_print_no_q20324() {
    let ws = workspace("esc_right_word");
    let shipped = read(&repo_root().join("examples/bldc_esc/firmware/esc.qz"));
    let (_, out) = check(&ws, &shipped);
    clean(&ws);
    assert!(!out.contains("Q20324"), "{out}");
}
