//! The PWM take cases of the quartzite corpus (quartzite 5.1a), run on the board of
//! `examples/bldc_esc`: each case fragment follows that firmware's preamble in a scratch copy of
//! the workspace, and `qz check` refuses the `refuse` side at the stated place and accepts the
//! other.

use std::path::{Path, PathBuf};
use std::process::Command;

use cuprite_board::compile_board;
use cuprite_front::Source;
use quartzite_corpus::repo_root;

const CASES: [&str; 8] = [
    "Q43001_resource_taken_twice",
    "Q43003_resource_complementary_pair_split",
    "Q43003_resource_complementary_pair_split__two_timer_channels",
    "Q43005_linear_value_used_twice__pwm3_channel_twice",
    "Q43015_dead_time_missing",
    "Q43016_pwm_rate_unrepresentable",
    "Q43017_dead_time_unrepresentable",
    "R20201_name_unresolved__gate_net_in_no_role",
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
    let _ = std::fs::remove_dir_all(ws.join(".lithos"));
    // The prelude holds functions, which are not built.
    std::fs::remove_file(ws.join("firmware/prelude.qz")).expect("the prelude");
    let texts: Vec<(String, String)> = std::fs::read_dir(ws.join("pkgs"))
        .expect("pkgs")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|n| ws.join("pkgs").join(n).join("facets.cupp").is_file())
        .map(|n| {
            let text = read(&ws.join("pkgs").join(&n).join("facets.cupp"));
            (n, text)
        })
        .collect();
    let packages: Vec<(&str, Source<'_>)> = texts
        .iter()
        .map(|(n, text)| (n.as_str(), Source { path: n, text }))
        .collect();
    let board = read(&ws.join("board/esc_a.cup"));
    let source = Source {
        path: "board/esc_a.cup",
        text: &board,
    };
    let c = compile_board(source, &packages).expect("the board compiles");
    let run = ws.join(".lithos/run/board/cuprite");
    std::fs::create_dir_all(&run).expect("mkdir");
    std::fs::write(
        run.join("esc_a@r1.board_netlist.lart"),
        regolith_carry::print(&c.carry),
    )
    .expect("write");
    ws
}

/// The `use`, `policy` and `runtime` items of the shipped firmware and its reset-cause `let`.
fn preamble(firmware: &str) -> String {
    let end = firmware.find("let cause").expect("the first let");
    format!("{}let cause = board.reset_cause;\n", &firmware[..end])
}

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

#[test]
fn the_pwm_take_cases_refuse_and_accept() {
    let ws = workspace("cases");
    let preamble = preamble(&read(&ws.join("firmware/esc.qz")));
    let offset = preamble.lines().count();
    let mut failures = Vec::new();
    for name in CASES {
        let case = repo_root().join("conformance/quartzite").join(name);
        let expect = read(&case.join("expect.toml"));
        let code = strings(&expect, "code").remove(0);
        let at = strings(&expect, "at").remove(0);
        let mut parts = at.rsplitn(3, ':');
        let col = parts.next().expect("a column");
        let line: usize = parts.next().and_then(|l| l.parse().ok()).expect("a line");
        let side = |s: &str| format!("{preamble}{}", read(&case.join(s).join("src/main.qz")));

        let (status, out) = check(&ws, &side("refuse"));
        let place = format!("--> firmware/esc.qz:{}:{col}\n", line + offset);
        let mut wanted = vec![code.clone(), place];
        wanted.extend(strings(&expect, "message_contains"));
        if status == Some(0) || wanted.iter().any(|w| !out.contains(w.as_str())) {
            failures.push(format!(
                "{name} refuse: want {wanted:?}, got {status:?}\n{out}"
            ));
        }
        let (status, out) = check(&ws, &side("accept"));
        if status != Some(0) {
            failures.push(format!("{name} accept: got {status:?}\n{out}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    clean(&ws);
}

/// The takes of the shipped firmware's first six `let` lines on tim1 build into an image: the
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
