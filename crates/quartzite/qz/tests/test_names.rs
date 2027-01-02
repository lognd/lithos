//! The name checks of a member's test sources (quartzite 28.4, decision N14-L469), run
//! through the binary on a scratch copy of `examples/blinky`. `qz check` and `qz test` refuse the
//! same unresolved names with a registered code and the place; `qz test` makes the check before its
//! `not built` exit. Nothing under `examples/` is written.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use quartzite_corpus as corpus;

const TEST: &str = "blinky/tests/blink_toggles.qz";

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap_or_else(|e| panic!("{}: {e}", to.display()));
    for e in std::fs::read_dir(from).unwrap_or_else(|e| panic!("{}: {e}", from.display())) {
        let e = e.expect("a directory entry");
        let dst = to.join(e.file_name());
        if e.file_type().expect("a file type").is_dir() {
            copy_dir(&e.path(), &dst);
        } else {
            std::fs::copy(e.path(), &dst).unwrap_or_else(|x| panic!("{}: {x}", dst.display()));
        }
    }
}

fn scratch(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir()
        .join(format!(
            "qz_names_{name}_{}_{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ))
        .join("ws");
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("clear");
    }
    copy_dir(&corpus::repo_root().join("examples/blinky"), &dir);
    if dir.join(".lithos").exists() {
        std::fs::remove_dir_all(dir.join(".lithos")).expect("clear");
    }
    let to = dir.join("derived/cuprite/sensor_board@b.board_netlist.lart");
    std::fs::create_dir_all(to.parent().expect("a parent")).expect("mkdir");
    let from = corpus::repo_root()
        .join("conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart");
    std::fs::copy(from, to).expect("the netlist fixture");
    dir
}

/// Write the test file whole.
fn put_test(ws: &Path, text: &str) {
    std::fs::write(ws.join(TEST), text).expect("write the test file");
}

fn qz(ws: &Path, verb: &str) -> (i32, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg(verb)
        .current_dir(ws)
        .env_remove("QZ_TEST_INJECT")
        .output()
        .unwrap_or_else(|e| panic!("spawn qz: {e}"));
    (
        o.status.code().expect("an exit code"),
        format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ),
    )
}

const PROBE: &str =
    "use cuprite:sensor_board@b.board_netlist as board;\nprobe led_rises: board.led.rose();\n";

fn test_with(body: &str) -> String {
    format!("{PROBE}\ntest t for blinky runs [sim] {{\n{body}}}\n")
}

/// Each refused body gives the code, the name and the place in both verbs.
#[test]
fn an_unresolved_name_is_refused_by_check_and_by_test_with_its_place() {
    let cases = [
        (
            "an unknown board net",
            "    drive board.no_such_net: 3.3V;\n    expect e: count(led_rises) in 0..=9;\n",
            "R20201 name_unresolved",
            "no_such_net",
            "blink_toggles.qz:5:11",
        ),
        (
            "an unknown task parameter",
            "    drive blink.nothing: 1;\n    expect e: count(led_rises) in 0..=9;\n",
            "R20201 name_unresolved",
            "nothing",
            "blink_toggles.qz:5:11",
        ),
        (
            "an unknown world",
            "    world nowhere;\n    expect e: count(led_rises) in 0..=9;\n",
            "R20201 name_unresolved",
            "nowhere",
            "blink_toggles.qz:5:11",
        ),
        (
            "an expect on nothing declared",
            "    expect e: nonsense == 1;\n",
            "R20201 name_unresolved",
            "nonsense",
            "blink_toggles.qz:5:15",
        ),
        (
            "an expect on program state",
            "    expect e: blink.on == 1;\n",
            "Q18212 expect_inside_program",
            "blink.on",
            "blink_toggles.qz:5:15",
        ),
    ];
    for (what, body, code, name, place) in cases {
        for (verb, exit) in [("check", 1), ("test", 1)] {
            let ws = scratch("refuse");
            put_test(&ws, &test_with(body));
            let (got, out) = qz(&ws, verb);
            assert_eq!(got, exit, "{what} ({verb}): {out}");
            assert!(out.contains(code), "{what} ({verb}): {out}");
            assert!(out.contains(name), "{what} ({verb}): {out}");
            assert!(out.contains(place), "{what} ({verb}): {out}");
        }
    }
}

#[test]
fn a_resolving_test_checks_and_qz_test_still_exits_3_not_built() {
    let ws = scratch("accept");
    put_test(
        &ws,
        &test_with("    duration 2s;\n    expect e: count(led_rises) in 2..=3;\n"),
    );
    let (got, out) = qz(&ws, "check");
    assert_eq!(got, 0, "{out}");
    let (got, out) = qz(&ws, "test");
    assert_eq!(got, 3, "{out}");
    assert!(out.contains("not built"), "{out}");
}
