//! The PWM claim cases and the `fn` body cases of the quartzite corpus (quartzite 5.1a, 3.1, 7.1,
//! 8.1), run on the board of `examples/bldc_esc`: each case fragment follows that firmware's
//! preamble in a scratch copy of the workspace, and `qz check` refuses the `refuse` side at the
//! stated place and accepts the other.

use std::path::{Path, PathBuf};
use std::process::Command;

use quartzite_corpus::repo_root;

const CASES: [&str; 26] = [
    "Q43001_claimed_twice",
    "Q43003_resource_complementary_pair_split",
    "Q43003_resource_complementary_pair_split__two_timer_channels",
    "Q43005_linear_value_used_twice__pwm3_channel_twice",
    "Q43015_dead_time_missing",
    "Q43016_pwm_rate_unrepresentable",
    "Q43017_dead_time_unrepresentable",
    "R20201_name_unresolved__gate_net_in_no_role",
    "Q43018_sample_time_not_in_facet",
    "Q43018_sample_time_not_in_facet__continuous_claim",
    "Q03501_pin_role_unavailable__sense_chain_other_converter",
    "Q03501_pin_role_unavailable__sense_chain_other_channel",
    "Q43001_claimed_twice__sense_channel_twice",
    "Q03301_route_none__adc_trigger_no_route",
    "Q03306_vector_unknown__adc_trigger_event_unknown",
    "Q07009_hardware_absent__timer_without_encoder",
    "Q07009_hardware_absent__counter_too_narrow",
    "Q03301_route_none__duty_commit_other_timer",
    "R26324_eps_unaccounted__variant_within_nothing",
    "R26327_widening_unretirable__closed_derived",
    "R26327_widening_unretirable__bench_scope_undeclared",
    "R26327_widening_unretirable__bench_scope_rig",
    "R26328_widening_zero__zero_band",
    "Q25513_duty_out_of_range",
    "Q25513_duty_out_of_range__run_time_interval",
    "Q25513_duty_out_of_range__run_time_interval_u8",
];

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Removes a scratch directory left by an earlier run.
fn clean(dir: &Path) {
    if dir.exists() {
        std::fs::remove_dir_all(dir).expect("the scratch directory is removed");
    }
}

/// Drop the member test files of a scratch ESC whose prelude is gone.
fn clean_tests(ws: &Path) {
    clean(&ws.join("firmware/tests"));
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

/// A scratch copy of the ESC workspace with the netlist of its board written.
fn workspace(tag: &str) -> PathBuf {
    let ws = std::env::temp_dir().join(format!("qz_pwm_{}_{tag}", std::process::id()));
    clean(&ws);
    copy_dir(&repo_root().join("examples/bldc_esc"), &ws);
    clean(&ws.join(".lithos"));
    // The prelude holds functions, which are not built.
    std::fs::remove_file(ws.join("firmware/prelude.qz")).expect("the prelude");
    // The test file names `refs`, which the prelude declares: it goes with it.
    clean_tests(&ws);
    let run = ws.join(".lithos/run/board/cuprite");
    std::fs::create_dir_all(&run).expect("mkdir");
    // The netlist of `board/esc_a.cup`, which `examples.rs` holds equal to what it compiles to.
    std::fs::copy(
        repo_root().join("conformance/quartzite/_fixtures/bldc_esc/board_netlist.lart"),
        run.join("esc_a@r1.board_netlist.lart"),
    )
    .expect("the netlist");
    ws
}

/// The `use`, `policy` and `runtime` items of the shipped firmware and its reset-cause `let`.
fn preamble(firmware: &str) -> String {
    let end = firmware.find("let cause").expect("the first let");
    format!("{}let cause = board.reset_cause;\n", &firmware[..end])
}

fn check(ws: &Path, firmware: &str) -> (Option<i32>, String) {
    check_with(ws, firmware, "")
}

/// `check` in a workspace whose root manifest ends with `manifest_tail` (a side's
/// `bench_scopes.toml`, decision N14-L504); the shipped manifest comes back after the run.
fn check_with(ws: &Path, firmware: &str, manifest_tail: &str) -> (Option<i32>, String) {
    std::fs::write(ws.join("firmware/esc.qz"), firmware).expect("write");
    let manifest = ws.join("lithos.toml");
    let shipped = read(&manifest);
    std::fs::write(&manifest, format!("{shipped}\n{manifest_tail}")).expect("write");
    let got = run_check(ws);
    std::fs::write(&manifest, shipped).expect("write");
    got
}

/// `qz check` in `ws`: the exit code and the output.
fn run_check(ws: &Path) -> (Option<i32>, String) {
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

/// The `fn` body cases of the numerics rulings D16..D22 (quartzite 3.1, 7.1, 8.1; N14-Q295 to
/// N14-Q301): each fragment is one `fn` item and follows the preamble beside the shipped prelude.
const FN_CASES: [&str; 32] = [
    "quartzite/Q25511_pct_width_invalid",
    "quartzite/Q25512_pct_literal_unitless",
    "quartzite/Q25511_pct_width_invalid__zero_width",
    "quartzite/Q25511_pct_width_invalid__float_width",
    "quartzite/Q25511_pct_width_invalid__signed_i7",
    "lithos/R25009_fixed_precision_lost__pct_off_step",
    "lithos/R25001_narrowing_without_mode__pct_constant_over_range",
    "quartzite/Q25505_fixed_scales_mixed__pct_beside_fixed",
    "quartzite/Q25512_pct_literal_unitless__pct_into_constant",
    "quartzite/Q25304_int_runtime_slash__fixed_runtime_divisor",
    "lithos/R25009_fixed_precision_lost__inexact_constant_divisor",
    "lithos/R25301_kind_mismatch__body_sum_of_two_dimensions",
    "lithos/R25201_dimensionless_literal__body_bare_offset",
    "lithos/R25001_narrowing_without_mode__accumulate_no_range_word",
    "lithos/R25009_fixed_precision_lost__return_of_product",
    "lithos/R25001_narrowing_without_mode__constructor_field",
    "lithos/R25401_uncertainty_dropped__fn_auto_into_plain_result",
    "lithos/R25401_uncertainty_dropped__ferr_alone_is_not_a_bound",
    "quartzite/Q45302_index_may_be_out_of_range",
    "quartzite/Q25505_fixed_scales_mixed__max_operands",
    "lithos/R25001_narrowing_without_mode__sin_into_i16",
    "lithos/R25001_narrowing_without_mode__pid_error_too_wide",
    "lithos/R25009_fixed_precision_lost__decimal_product_returned",
    "lithos/R25009_fixed_precision_lost__decimal_product_stored",
    "quartzite/Q25514_pct_range_invalid",
    "quartzite/Q25514_pct_range_invalid__empty_interval",
    "quartzite/Q25514_pct_range_invalid__past_the_width",
    "quartzite/Q25514_pct_range_invalid__u8_off_the_step",
    "quartzite/Q25514_pct_range_invalid__u8_past_the_width",
    "quartzite/Q25505_fixed_scales_mixed__pct_u8_beside_u16",
    "lithos/R25001_narrowing_without_mode__pct_into_duty",
    "lithos/R25001_narrowing_without_mode__pct_into_narrower_range",
];

#[test]
fn the_pwm_take_cases_refuse_and_accept() {
    let ws = workspace("cases");
    let failures = run_cases(&ws, &CASES.map(|n| format!("quartzite/{n}")));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    clean(&ws);
}

#[test]
fn the_fn_body_cases_refuse_and_accept() {
    let ws = workspace("fn_cases");
    // The fragments are `fn` items: the shipped prelude stays beside them.
    std::fs::copy(
        repo_root().join("examples/bldc_esc/firmware/prelude.qz"),
        ws.join("firmware/prelude.qz"),
    )
    .expect("the prelude");
    let failures = run_cases(&ws, &FN_CASES.map(str::to_owned));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    clean(&ws);
}

/// The shared-object write cases (quartzite 21.1, N14-L466): a `shared T` parameter is touched only
/// by `write`, and it binds an object declared `T`.
const SHARED_CASES: [&str; 8] = [
    "quartzite/Q34134_shared_rmw_split",
    "quartzite/Q34101_shared_access_outside_lock",
    "quartzite/Q34101_shared_access_outside_lock__masked_region",
    "quartzite/Q34101_shared_access_outside_lock__lock_closed",
    "quartzite/Q34101_shared_access_outside_lock__bare_assign",
    "quartzite/Q34101_shared_access_outside_lock__bare_value",
    "lithos/R25301_kind_mismatch__shared_param_other_type",
    "lithos/R25001_narrowing_without_mode__shared_write_literal",
];

#[test]
fn the_shared_write_cases_refuse_and_accept() {
    let ws = workspace("shared_cases");
    let failures = run_cases(&ws, &SHARED_CASES.map(str::to_owned));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    clean(&ws);
}

/// An accepted shared write builds: the report names the writer and the ceiling, which is the level
/// of the dispatch context that runs the task (21.1). The `lock` form (N14-L467) reports the same.
#[test]
fn a_shared_write_builds_and_its_writer_and_ceiling_are_reported() {
    for (ws, case) in [
        (
            "shared_build",
            "Q34101_shared_access_outside_lock__bare_assign",
        ),
        ("shared_lock_build", "Q34101_shared_access_outside_lock"),
    ] {
        build_shared_case(ws, case);
    }
}

/// Writes the `side` (`accept` or `refuse`) of the case `case` into the workspace `ws`, after the
/// preamble, which gets one counted waiver for the unchecked startup identity (a build is not a
/// check).
fn write_side(ws: &Path, case: &str, side: &str) {
    let shipped = read(&ws.join("firmware/esc.qz"));
    let case = repo_root().join(format!("conformance/quartzite/{case}/{side}"));
    std::fs::write(
        ws.join("firmware/esc.qz"),
        format!(
            "{}{}",
            preamble(&shipped).replace(
                "startup.identity: check,",
                "startup.identity: unchecked assumed(because: \"test\", expires: \"2099-01-01\"),",
            ).replace("waivers: 0 }", "waivers: 1 }"),
            read(&case.join("src/main.qz"))
        ),
    )
    .expect("write");
    count_one_waiver(ws);
}

/// The manifest counts the one waiver `write_side` gave the preamble.
fn count_one_waiver(ws: &Path) {
    let manifest = read(&ws.join("lithos.toml")).replace("waivers = 0", "waivers = 1");
    std::fs::write(ws.join("lithos.toml"), manifest).expect("write");
}

/// `qz build` of the `side` of the case `case` in the workspace `ws`: the exit code and the output.
fn build_side(ws: &Path, case: &str, side: &str) -> (Option<i32>, String) {
    write_side(ws, case, side);
    let out = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg("build")
        .current_dir(ws)
        .output()
        .expect("qz runs");
    let all = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned();
    (out.status.code(), all)
}

/// A lock body that a more urgent context can split is one masked region (21.1, N14-L468): the
/// build prints its raise and its estimate; a `budget` the estimate exceeds is
/// `Q64501 budget_estimate_exceeded`, at the `lock`.
#[test]
fn a_lock_region_is_priced_and_a_budget_it_exceeds_is_refused() {
    let ws = workspace("lock_region");
    for case in [
        "Q64501_budget_estimate_exceeded",
        "Q34101_shared_access_outside_lock__masked_region",
    ] {
        let (status, all) = build_side(&ws, case, "accept");
        assert_eq!(status, Some(0), "{case}: {all}");
        assert!(
            all.contains("lock ntasks in ctx.tally: masked at BASEPRI ")
                && all.contains("budget 0.000005 s, estimate ")
                && all.contains(
                    " cycles at 170000000 Hz (lir x thumbv7em cycle rows, estimated; not a bound)"
                ),
            "{case}: {all}"
        );
        // `urgent` is the most urgent context: nothing preempts it, its lock is elided
        assert!(!all.contains("lock ntasks in ctx.urgent"), "{case}: {all}");
    }
    let (status, all) = build_side(&ws, "Q64501_budget_estimate_exceeded", "refuse");
    let offset = preamble(&read(&ws.join("firmware/esc.qz"))).lines().count();
    let place = format!("--> firmware/esc.qz:{}:5\n", 3 + offset);
    assert_ne!(status, Some(0), "{all}");
    for w in [
        "Q64501",
        "lock ntasks in ctx.tally",
        "exceeds budget",
        place.as_str(),
    ] {
        assert!(all.contains(w), "want {w}: {all}");
    }
    clean(&ws);
}

fn build_shared_case(name: &str, case: &str) {
    let ws = workspace(name);
    let (status, all) = build_side(&ws, case, "accept");
    assert_eq!(status, Some(0), "{all}");
    assert!(
        all.contains("shared ntasks: 1 bytes, .bss, one access, writers: tally, ceiling: level 2"),
        "{all}"
    );
    clean(&ws);
}

/// Runs the cases `<product>/<name>` of `conformance/` in the scratch workspace `ws`: the
/// refuse side is refused at its stated place with its words, the accept side is accepted.
/// Returns what went wrong.
fn run_cases(ws: &Path, names: &[String]) -> Vec<String> {
    let preamble = preamble(&read(&ws.join("firmware/esc.qz")));
    let offset = preamble.lines().count();
    let mut failures = Vec::new();
    for name in names {
        let case = repo_root().join("conformance").join(name);
        let expect = read(&case.join("expect.toml"));
        let code = strings(&expect, "code").remove(0);
        let at = strings(&expect, "at").remove(0);
        let mut parts = at.rsplitn(3, ':');
        let col = parts.next().expect("a column");
        let line: usize = parts.next().and_then(|l| l.parse().ok()).expect("a line");
        let side = |s: &str| format!("{preamble}{}", read(&case.join(s).join("src/main.qz")));

        let tail = |s: &str| {
            std::fs::read_to_string(case.join(s).join("bench_scopes.toml")).unwrap_or_default()
        };
        let (status, out) = check_with(ws, &side("refuse"), &tail("refuse"));
        let place = format!("--> firmware/esc.qz:{}:{col}\n", line + offset);
        let mut wanted = vec![code.clone(), place];
        wanted.extend(strings(&expect, "message_contains"));
        if status == Some(0) || wanted.iter().any(|w| !out.contains(w.as_str())) {
            failures.push(format!(
                "{name} refuse: want {wanted:?}, got {status:?}\n{out}"
            ));
        }
        let (status, out) = check_with(ws, &side("accept"), &tail("accept"));
        if status != Some(0) {
            failures.push(format!("{name} accept: got {status:?}\n{out}"));
        }
    }
    failures
}

/// The fact cases (decision N14-L465): the side's `profile/stm32g474.qzf` replaces the part facet
/// of the ESC workspace, and its `src/main.qz` (the `use` and `policy` lines) is followed by the
/// shipped `runtime` block and `let cause` line.
const FACT_CASES: [&str; 2] = [
    "quartzite/Q07119_fact_revision_id_missing",
    "quartzite/Q07119_fact_revision_id_missing__input_settle",
];

const PART_FACET: &str = "pkgs/lib.st/stm32g474.qzf";

/// The lines of `text`, line ends normalised.
fn lines_of(text: &str) -> Vec<&str> {
    text.lines().collect()
}

/// The side's profile (when it has one) replaces the part facet in `ws` for the run.
fn install_profile(ws: &Path, case: &Path, side: &str) {
    let profile = case.join(side).join("profile/stm32g474.qzf");
    if profile.exists() {
        std::fs::write(ws.join(PART_FACET), read(&profile)).expect("write");
    }
}

/// The side's `use` and `policy` lines followed by the shipped `runtime` block and cause `let`.
fn fact_program(ws: &Path, case: &Path, side: &str) -> String {
    let main = read(&case.join(side).join("src/main.qz"));
    let full = read(&ws.join("firmware/esc.qz"));
    let rest = &full[full.find("runtime {").expect("the runtime block")..];
    let rest = &rest[..rest.find("let cause").expect("the cause let")];
    format!("{main}{rest}let cause = board.reset_cause;\n")
}

/// The side `side` of a fact case checked in `ws` (its profile in place of the part facet).
fn check_fact_side(ws: &Path, case: &Path, side: &str) -> (Option<i32>, String) {
    install_profile(ws, case, side);
    check(ws, &fact_program(ws, case, side))
}

/// The shipped facet and firmware come back after a side was checked.
fn restore_shipped(ws: &Path, facet: &str, firmware: &str) {
    std::fs::write(ws.join(PART_FACET), facet).expect("restore");
    std::fs::write(ws.join("firmware/esc.qz"), firmware).expect("restore");
}

#[test]
fn the_fact_cases_refuse_and_accept() {
    let ws = workspace("fact_cases");
    let mut failures = Vec::new();
    for name in FACT_CASES {
        let case = repo_root().join("conformance").join(name);
        let expect = read(&case.join("expect.toml"));
        let code = strings(&expect, "code").remove(0);
        let at = strings(&expect, "at").remove(0);
        let mut parts = at.rsplitn(3, ':');
        let col = parts.next().expect("a column");
        let line = parts.next().expect("a line");
        // A refuse profile is the shipped facet with exactly one line removed.
        let shipped = read(&ws.join(PART_FACET));
        let profile = read(&case.join("refuse/profile/stm32g474.qzf"));
        let (a, b) = (lines_of(&shipped), lines_of(&profile));
        let removed: Vec<_> = a.iter().filter(|l| !b.contains(l)).collect();
        if a.len() != b.len() + 1 || removed.len() != 1 {
            failures.push(format!("{name}: profile is not the facet less one line"));
        }
        let firmware = read(&ws.join("firmware/esc.qz"));
        let (status, out) = check_fact_side(&ws, &case, "refuse");
        restore_shipped(&ws, &shipped, &firmware);
        let mut wanted = vec![code, format!("--> firmware/esc.qz:{line}:{col}\n")];
        wanted.extend(strings(&expect, "message_contains"));
        if status == Some(0) || wanted.iter().any(|w| !out.contains(w.as_str())) {
            failures.push(format!(
                "{name} refuse: want {wanted:?}, got {status:?}\n{out}"
            ));
        }
        let (status, out) = check_fact_side(&ws, &case, "accept");
        restore_shipped(&ws, &shipped, &firmware);
        if status != Some(0) {
            failures.push(format!("{name} accept: got {status:?}\n{out}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    clean(&ws);
}

/// The claims of the shipped firmware's first six `let` lines on tim1 build into an image: the
/// timer and its ports are held, and the report states what was solved (5.1a rule 1).
#[test]
fn the_shipped_takes_build_and_are_reported() {
    let ws = workspace("build");
    let shipped = read(&ws.join("firmware/esc.qz"));
    // The scratch program's one assumption raises both waiver ceilings.
    let manifest = read(&ws.join("lithos.toml")).replace("waivers = 0", "waivers = 1");
    std::fs::write(ws.join("lithos.toml"), manifest).expect("write");
    let takes: Vec<&str> = shipped
        .lines()
        .filter(|l| {
            l.starts_with("let tim1") || l.contains("= tim1.ch(") || l.starts_with("let pwm")
        })
        .collect();
    std::fs::write(
        ws.join("firmware/esc.qz"),
        // The identity read of the shipped policy line is not built.
        format!("{}{}\n", preamble(&shipped), takes.join("\n"))
            .replace(
                "startup.identity: check,",
                "startup.identity: unchecked assumed(because: \"test\", expires: \"2099-01-01\"),",
            )
            .replace("waivers: 0 }", "waivers: 1 }"),
    )
    .expect("write");
    let out = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg("build")
        .current_dir(&ws)
        .output()
        .expect("qz runs");
    let all = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned();
    assert!(out.status.success(), "{all}");
    assert!(
        all.contains("pwm tim1: 20000 Hz center, prescaler 0, reload 4250, dead time")
            && all.contains("(17 ticks), compare resolution 1/4250, 0% and 100% held"),
        "{all}"
    );
    clean(&ws);
}

/// The encoder count of the shipped firmware builds: the timer is put in encoder mode with the
/// reload `per_rev - 1`, the two pins take their alternate function, and the report says so
/// (12.1).
#[test]
fn the_tim3_count_builds_and_is_reported() {
    let ws = workspace("count");
    let shipped = read(&ws.join("firmware/esc.qz"));
    let manifest = read(&ws.join("lithos.toml")).replace("waivers = 0", "waivers = 1");
    std::fs::write(ws.join("lithos.toml"), manifest).expect("write");
    let count = shipped
        .lines()
        .find(|l| l.starts_with("let enc"))
        .expect("the count");
    std::fs::write(
        ws.join("firmware/esc.qz"),
        format!("{}{count}\n", preamble(&shipped))
            .replace(
                "startup.identity: check,",
                "startup.identity: unchecked assumed(because: \"test\", expires: \"2099-01-01\"),",
            )
            .replace("waivers: 0 }", "waivers: 1 }"),
    )
    .expect("write");
    let out = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg("build")
        .current_dir(&ws)
        .output()
        .expect("qz runs");
    let all = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned();
    assert!(out.status.success(), "{all}");
    assert!(
        all.contains("count tim3: encoder on enc_a and enc_b, 4096 counts per revolution, reload 4095, angle exact"),
        "{all}"
    );
    clean(&ws);
}

/// The first `adc1` claim of the shipped firmware builds after the timer it triggers from: the
/// converter is brought up, calibrated, given its sample time and route, and armed, and the
/// report states the route and the times (5.1a rule 8).
#[test]
fn the_adc1_take_builds_and_is_reported() {
    let ws = workspace("adc1");
    let shipped = read(&ws.join("firmware/esc.qz"));
    let manifest = read(&ws.join("lithos.toml")).replace("waivers = 0", "waivers = 1");
    std::fs::write(ws.join("lithos.toml"), manifest).expect("write");
    let takes: Vec<&str> = shipped
        .lines()
        .filter(|l| l.starts_with("let tim1") || l.starts_with("let adc") || l.contains(".sense("))
        .collect();
    assert_eq!(takes.len(), 6, "{takes:?}");
    std::fs::write(
        ws.join("firmware/esc.qz"),
        format!("{}{}\n", preamble(&shipped), takes.join("\n"))
            .replace(
                "startup.identity: check,",
                "startup.identity: unchecked assumed(because: \"test\", expires: \"2099-01-01\"),",
            )
            .replace("waivers: 0 }", "waivers: 1 }"),
    )
    .expect("write");
    let out = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg("build")
        .current_dir(&ws)
        .output()
        .expect("qz runs");
    let all = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned();
    assert!(out.status.success(), "{all}");
    // 24.5 cycles of the 49 MHz converter clock are 0.5 us; sample plus 12.5 is 37 cycles.
    assert!(
        all.contains("adc adc1: trigger tim1.update, sample time 0.0000005 s (code 3)")
            && all.contains("conversion 37/49000000 s")
            && !all.contains("offset 0 s"),
        "{all}"
    );
    // The free-running converter states the age bound of a read of its one channel: (1 + 1) * 37 / 49 MHz
    // less the sample time (rule 8); the three channel reads are reported with their chains.
    assert!(
        all.contains("adc adc2: continuous, sample time 0.0000005 s (code 3)")
            && all.contains("a read is at most 99/98000000 s old (1 channel)"),
        "{all}"
    );
    for line in [
        "sense i_a: adc1.ch(1) on mcu.pa0, result JDR1, bandwidth 2000 Hz, alias margin 20 dB",
        "sense i_b: adc1.ch(2) on mcu.pa1, result JDR2",
        "sense v_bus: adc2.ch(3) on mcu.pa6, result DR.RDATA",
    ] {
        assert!(all.contains(line), "{line}: {all}");
    }
    // The board carry's H rows not run are listed beside the toolchain's own (D8).
    for row in [
        "sense_chain.i_a.h1",
        "sense_chain.i_b.h4",
        "sense_chain.v_bus.h3",
    ] {
        assert!(all.lines().any(|l| l == row), "{row}: {all}");
    }
    assert!(!all.contains("sense_chain.v_bus.h1"), "{all}");
    injected_group_is_programmed(&ws);
    clean(&ws);
}

/// The two channels of the triggered `adc1` claim are the converter's injected group (D11, quartzite
/// 12.2): JSQR holds the length, the two channels and the route's selectors, and the regular
/// sequence register SQR1 (0x30) is written by the free-running `adc2` only, never by `adc1`.
fn injected_group_is_programmed(ws: &Path) {
    let dir = ws.join("derived/quartzite");
    let lir = std::fs::read_dir(&dir)
        .expect("derived")
        .flat_map(|e| std::fs::read_dir(e.expect("program").path()).expect("stem dir"))
        .map(|e| e.expect("file").path())
        .find(|p| p.extension().is_some_and(|x| x == "lir"))
        .expect("the lir file");
    let text = read(&lir);
    let touches = |addr: u64| {
        text.lines().any(|l| {
            l.contains(&format!("{addr:#x}"))
                || l.contains(&format!("{addr:#X}"))
                || l.contains(&addr.to_string())
        })
    };
    let near: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("5000") || l.contains("13421"))
        .collect();
    assert!(touches(0x5000_004C), "adc1 JSQR is written: {near:#?}");
    assert!(!touches(0x5000_0030), "adc1 SQR1 is not written: {near:#?}");
    assert!(touches(0x5000_0130), "adc2 SQR1 is written: {near:#?}");
}

/// The sample times the facet states for a converter (cuprite `adc.t_sample_options`, in ADC
/// clock cycles) are the `cycles` of the `sample` record the claim reads (N14-Q288).
#[test]
fn the_sample_record_cycles_are_the_facet_sample_options() {
    let root = repo_root().join("examples/bldc_esc/pkgs/lib.st");
    let cycles = |text: &str, key: &str| -> Vec<String> {
        let at = text.find(key).unwrap_or_else(|| panic!("no `{key}`"));
        let list = &text[at..];
        let list = &list[list.find('[').expect("a list") + 1..];
        list[..list.find(']').expect("a list end")]
            .split(',')
            .map(|c| c.trim().to_owned())
            .collect()
    };
    let facet = cycles(&read(&root.join("facets.cupp")), "t_sample_options");
    let record = cycles(&read(&root.join("adc_v2.qzp")), "sample {");
    assert_eq!(facet.len(), 8, "{facet:?}");
    assert_eq!(facet, record);
}

/// An event run builds (quartzite 22.2): `adc1.eos -> run ..` is released by the converter's end of
/// sequence interrupt, not by the tick, so its 50 us route period is no tick count (ticket ~4JFPNC2).
#[test]
fn an_adc_event_run_builds_with_the_converter_vector_and_no_tick_release() {
    let ws = workspace("event");
    let shipped = read(&ws.join("firmware/esc.qz"));
    let manifest = read(&ws.join("lithos.toml")).replace("waivers = 0", "waivers = 1");
    std::fs::write(ws.join("lithos.toml"), manifest).expect("write");
    let takes: Vec<&str> = shipped
        .lines()
        .filter(|l| l.starts_with("let tim1") || l.starts_with("let adc") || l.contains(".sense("))
        .collect();
    std::fs::write(
        ws.join("firmware/esc.qz"),
        format!(
            "{}{}\ntask probe() {{ }}\nadc1.eos -> run probe() deadline 40us budget 18us;\n\
             watchdog board.iwdg every 250ms startup 1.5s window 50% {{ watch probe; }}\n",
            preamble(&shipped),
            takes.join("\n")
        )
        .replace(
            "startup.identity: check,",
            "startup.identity: unchecked assumed(because: \"test\", expires: \"2099-01-01\"),",
        )
        .replace("waivers: 0 }", "waivers: 1 }"),
    )
    .expect("write");
    let out = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg("build")
        .current_dir(&ws)
        .output()
        .expect("qz runs");
    let all = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned();
    assert!(out.status.success(), "{all}");
    clean(&ws);
}

/// The serial claim cases (quartzite 19.1, ticket ~WFBPH7Q). The part facet of the ESC workspace
/// gets the serial fixtures laid over it: `usart1` with its gate and kernel clock, the `usart1`
/// alternate functions of `pa9` and `pa10`, and the `uart` clock of the solved run state. The
/// chip rows are not verified against a datasheet.
const SERIAL_CASES: [&str; 3] = [
    "quartzite/Q06101_clock_baud_unreachable",
    "quartzite/Q07206_decision_uart_frame_missing",
    "quartzite/Q07211_decision_tx_queue_missing",
];

#[test]
fn the_serial_take_cases_refuse_and_accept() {
    let ws = workspace("serial_cases");
    let serial = repo_root().join("conformance/quartzite/_fixtures/serial");
    for f in ["usart_v2.qzp", "rcc_g4.qzp"] {
        std::fs::copy(serial.join(f), ws.join("pkgs/lib.st").join(f)).expect("the fixture");
    }
    let facet = ws.join(PART_FACET);
    let text = read(&facet)
        .replace(
            "pa9: { port: gpioa, bit: 9, af: { tim1.ch2: 6 } }",
            "pa9: { port: gpioa, bit: 9, af: { tim1.ch2: 6, usart1.tx: 7 } }",
        )
        .replace(
            "pa10: { port: gpioa, bit: 10, af: { tim1.ch3: 6 } }",
            "pa10: { port: gpioa, bit: 10, af: { tim1.ch3: 6, usart1.rx: 7 } }",
        )
        .replace("timer: 170MHz,", "timer: 170MHz, uart: 170MHz,")
        .replace(
            "peripheral usart1: USART_V2 @ 0x4001_3800 { }",
            "peripheral usart1: USART_V2 @ 0x4001_3800 { gate: rcc.APB2ENR.USART1EN; kernel: uart; }",
        );
    std::fs::write(facet, text).expect("write");
    let failures = run_cases(&ws, &SERIAL_CASES.map(str::to_owned));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    clean(&ws);
}

/// The I2C claim cases (quartzite 19.1, N14-L471). The ESC workspace gets the I2C timing fixtures
/// laid over its part facet and an `i2c_bus` line in the board's values. The chip rows are
/// fixtures, not verified against RM0440.
/// This checkout, by the manifest of this crate: `repo_root` of the corpus crate is fixed at its build.
fn here() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn i2c_workspace(tag: &str, bus: Option<&str>) -> PathBuf {
    let ws = workspace(tag);
    let fixture = here().join("conformance/quartzite/_fixtures/serial/rcc_g4.qzp");
    std::fs::copy(&fixture, ws.join("pkgs/lib.st/rcc_g4.qzp")).expect("the fixture");
    std::fs::copy(
        here().join("conformance/quartzite/_fixtures/i2c/i2c_v2.qzp"),
        ws.join("pkgs/lib.st/i2c_v2.qzp"),
    )
    .expect("the fixture");
    let facet = ws.join(PART_FACET);
    let text = read(&facet)
        .replace("timer: 170MHz,", "timer: 170MHz, i2c: 170MHz,")
        .replace(
            "peripheral i2c1: I2C_V2 @ 0x4000_5400 { }",
            "peripheral i2c1: I2C_V2 @ 0x4000_5400 { gate: rcc.APB1ENR1.I2C1EN; kernel: i2c; }",
        );
    std::fs::write(facet, text).expect("write");
    if let Some(bus) = bus {
        let net = ws.join(".lithos/run/board/cuprite/esc_a@r1.board_netlist.lart");
        // The values gain the bus line and the carry is sealed again, so its hashes hold.
        let mut carry = regolith_carry::parse(
            read(&net).as_bytes(),
            regolith_carry::KindRegistry::builtin(),
            &[regolith_carry::PROFILE_V1],
        )
        .expect("the netlist");
        let mut values = carry.values().expect("values").clone();
        values.insert(
            "i2c_bus",
            regolith_carry::Value::parse(bus).expect("the bus"),
        );
        carry.set_section(regolith_carry::SectionName::Values, Some(values));
        carry.seal();
        std::fs::write(net, regolith_carry::print(&carry)).expect("write");
    }
    ws
}

/// (case, board bus on the refuse side, board bus on the accept side).
const I2C_CASES: [(&str, Option<&str>, Option<&str>); 4] = [
    (
        "quartzite/Q07207_decision_i2c_speed_missing",
        Some("{ i2c1: { fall: 80ns, rise: 250ns } }"),
        Some("{ i2c1: { fall: 80ns, rise: 250ns } }"),
    ),
    (
        "quartzite/Q03517_elec_bus_rise_time",
        Some("{ i2c1: { fall: 80ns, rise: 400ns } }"),
        Some("{ i2c1: { fall: 80ns, rise: 400ns } }"),
    ),
    (
        "quartzite/Q07009_hardware_absent__i2c_pair_absent",
        Some("{ i2c1: { fall: 80ns, rise: 250ns } }"),
        Some("{ i2c1: { fall: 80ns, rise: 250ns } }"),
    ),
    (
        "quartzite/Q07009_hardware_absent__i2c_bus_unstated",
        None,
        Some("{ i2c1: { fall: 80ns, rise: 250ns } }"),
    ),
];

#[test]
fn the_i2c_cases_refuse_and_accept() {
    let mut failures = Vec::new();
    for (i, (name, refuse_bus, accept_bus)) in I2C_CASES.iter().enumerate() {
        let case = here().join("conformance").join(name);
        let expect = read(&case.join("expect.toml"));
        let code = strings(&expect, "code").remove(0);
        let at = strings(&expect, "at").remove(0);
        let col = at.rsplit(':').next().expect("a column").to_owned();
        for (side, bus) in [("refuse", refuse_bus), ("accept", accept_bus)] {
            let ws = i2c_workspace(&format!("i2c_case_{i}_{side}"), *bus);
            let preamble = preamble(&read(&ws.join("firmware/esc.qz")));
            let src = format!("{preamble}{}", read(&case.join(side).join("src/main.qz")));
            let (status, out) = check(&ws, &src);
            if side == "refuse" {
                let place = format!(
                    "--> firmware/esc.qz:{}:{col}\n",
                    1 + preamble.lines().count()
                );
                let mut wanted = vec![code.clone(), place];
                wanted.extend(strings(&expect, "message_contains"));
                if status == Some(0) || wanted.iter().any(|w| !out.contains(w.as_str())) {
                    failures.push(format!(
                        "{name} refuse: want {wanted:?}, got {status:?}\n{out}"
                    ));
                }
            } else if status != Some(0) {
                failures.push(format!("{name} accept: got {status:?}\n{out}"));
            }
            clean(&ws);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The SPI claim cases (quartzite 12.4, 19.1, N14-L494): the ESC workspace gets a gated `spi1` row with
/// a kernel clock and the SPI fixtures laid over its part facet. Chip rows are fixtures, not verified
/// against RM0440.
const SPI_CASES: [&str; 4] = [
    "quartzite/Q03512_elec_spi_clock_above_max__spi_claim",
    "quartzite/Q07009_hardware_absent__spi_no_divider",
    "quartzite/Q07009_hardware_absent__spi_max_unstated",
    "quartzite/Q07208_decision_spi_sck_missing__spi_claim",
];

#[test]
fn the_spi_cases_refuse_and_accept() {
    let ws = workspace("spi_cases");
    let spi = here().join("conformance/quartzite/_fixtures/spi");
    std::fs::copy(spi.join("rcc_g4.qzp"), ws.join("pkgs/lib.st/rcc_g4.qzp")).expect("the fixture");
    std::fs::copy(spi.join("spi_v2.qzp"), ws.join("pkgs/lib.st/spi_v2.qzp")).expect("the fixture");
    let facet = ws.join(PART_FACET);
    let text = read(&facet).replace("timer: 170MHz,", "timer: 170MHz, spi: 170MHz,");
    std::fs::write(
        facet,
        format!(
            "{text}\nperipheral spi1: SPI_V2 @ 0x4001_3000 {{ gate: rcc.APB2ENR.SPI1EN; kernel: spi; }}\n"
        ),
    )
    .expect("write");
    let failures = run_cases(&ws, &SPI_CASES.map(str::to_owned));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    clean(&ws);
}

/// The `and` and `or` cases (N14-L476, N14-L477): two `bool` operands; a number operand is `R25301`.
const AND_CASES: [&str; 2] = [
    "lithos/R25301_kind_mismatch__and_number_operand",
    "lithos/R25301_kind_mismatch__or_number_operand",
];

#[test]
fn the_and_and_or_cases_refuse_and_accept() {
    let ws = workspace("and_cases");
    let failures = run_cases(&ws, &AND_CASES.map(str::to_owned));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    clean(&ws);
}

/// The scalar `const` operand cases (N14-L480): a const keeps its kind and its exact value.
/// The last is the scalar duty on a single channel (N14-L491, speculative).
const CONST_CASES: [&str; 12] = [
    "lithos/R25301_kind_mismatch__const_operand_kind",
    "lithos/R25001_narrowing_without_mode__const_wider_than_target",
    "lithos/R25001_narrowing_without_mode__u32_into_u16",
    "lithos/R25001_narrowing_without_mode__u16_product_into_u16",
    "lithos/R25001_narrowing_without_mode__u32_to_i32",
    "lithos/R25001_narrowing_without_mode__int_range_state",
    "lithos/R25001_narrowing_without_mode__sat_add_keeps_left_type",
    "lithos/R25001_narrowing_without_mode__sat_mul_keeps_left_type",
    "lithos/R25001_narrowing_without_mode__scalar_duty_single_channel",
    "quartzite/Q25515_sat_product_past_63_bits",
    "quartzite/Q25515_sat_product_past_63_bits__compound_assign",
    "quartzite/Q25515_sat_product_past_63_bits__let_bound",
];

#[test]
fn the_const_operand_cases_refuse_and_accept() {
    let ws = workspace("const_cases");
    let failures = run_cases(&ws, &CONST_CASES.map(str::to_owned));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    clean(&ws);
}

/// The page `docs/using_qz.md` names what is built (ticket ~1W044E6): the `qz test` verb, each claim that
/// lowers and the two boolean forms; a name below is a thing a decision row says is built.
#[test]
fn the_using_page_names_what_is_built() {
    let page = read(&here().join("docs/using_qz.md"));
    for name in [
        "| `qz test` |",
        "usart<n>",
        "i2c<n>",
        "spi<n>",
        "tim<n>",
        "word of at most 9 bits",
        "`.idle_levels`",
        "A task `state` or `let` may have type `u32`",
        "`and`",
        "`or`",
        "`lock",
    ] {
        assert!(page.contains(name), "docs/using_qz.md does not name {name}");
    }
}
