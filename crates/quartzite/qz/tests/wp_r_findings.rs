//! The findings of WP-R (`docs/spec_review/04Y1TJR/findings.md`, ticket ~04Y1TJR), one test per
//! finding fixed by ticket ~EXHAJAM, each run against the `qz` binary on a scratch copy of
//! `examples/blinky`. Nothing under `examples/` or `conformance/` is written.
//!
//! Spec: lithos 10.1 (Exit codes and machine output, Outcomes without a code N14-L426 as amended
//! by N14-L429, N14-L427), 10.2 (`members`, `[package]` `name` and `products`; N14-L430), 3.2
//! Encoding; quartzite 20.0 (the baseline image, S1 to S6), 20.4 (`init:`, `idle:`, `stack:`,
//! `frames:`; N14-Q265), 20.1 rule 11 (`Q34018 context_resource_not_parameter`); lithos 2.4.6
//! (`R26003 subject_unresolved`, `R26004 carry_hand_edited`), 3.A (`R10214 other_language_word`).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use quartzite_corpus as corpus;

const SRC: &str = "blinky/blinky.qz";
const OUT: &str = "derived/quartzite/blinky";
const CARRY: &str = "derived/cuprite/sensor_board@b.board_netlist.lart";

/// Remove a tree; an absent one is fine, any other failure would taint the test.
fn remove_tree(path: &Path) {
    let removed = std::fs::remove_dir_all(path);
    let absent = matches!(&removed, Err(e) if e.kind() == std::io::ErrorKind::NotFound);
    assert!(
        removed.is_ok() || absent,
        "remove {}: {removed:?}",
        path.display()
    );
}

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

/// Stands in for `cup check`: the netlist the corpus authored, at the carry path.
fn put_netlist(ws: &Path) {
    remove_tree(&ws.join(".lithos"));
    let to = ws.join("derived/cuprite/sensor_board@b.board_netlist.lart");
    std::fs::create_dir_all(to.parent().expect("a parent")).expect("mkdir");
    let from = corpus::repo_root()
        .join("conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart");
    std::fs::copy(from, to).expect("the netlist fixture");
}

/// A fresh copy of `examples/blinky` under `<temp>/<unique>/ws`, unique to this test and run.
fn scratch(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir()
        .join(format!(
            "qz_wpr_{name}_{}_{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ))
        .join("ws");
    remove_tree(&dir);
    copy_dir(&corpus::repo_root().join("examples/blinky"), &dir);
    put_netlist(&dir);
    dir
}

struct Run {
    stdout: String,
    stderr: String,
    exit: i32,
}

impl Run {
    fn all(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
}

impl std::fmt::Debug for Run {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "exit {}\n--- stdout\n{}--- stderr\n{}",
            self.exit, self.stdout, self.stderr
        )
    }
}

fn qz_os(cwd: &Path, args: &[std::ffi::OsString]) -> Run {
    let o = Command::new(env!("CARGO_BIN_EXE_qz"))
        .args(args)
        .current_dir(cwd)
        .env_remove("QZ_TEST_INJECT")
        .output()
        .unwrap_or_else(|e| panic!("spawn qz: {e}"));
    Run {
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
        exit: o.status.code().expect("an exit code"),
    }
}

fn qz(cwd: &Path, args: &[&str]) -> Run {
    let a: Vec<std::ffi::OsString> = args.iter().map(std::ffi::OsString::from).collect();
    qz_os(cwd, &a)
}

fn read(ws: &Path, rel: &str) -> String {
    std::fs::read_to_string(ws.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn write(ws: &Path, rel: &str, text: &str) {
    let p = ws.join(rel);
    std::fs::create_dir_all(p.parent().expect("a parent")).expect("mkdir");
    std::fs::write(&p, text).unwrap_or_else(|e| panic!("{rel}: {e}"));
}

/// Replaces `old` (which must occur) by `new` in the workspace file `rel`.
fn edit(ws: &Path, rel: &str, old: &str, new: &str) {
    let s = read(ws, rel);
    assert!(s.contains(old), "{rel}: no `{old}`");
    write(ws, rel, &s.replacen(old, new, 1));
}

/// The `<code> <slug>` heads of a text run, in order.
fn heads(r: &Run) -> Vec<String> {
    r.stdout
        .lines()
        .filter(|l| {
            l.len() > 7
                && l.as_bytes()[0].is_ascii_uppercase()
                && l.as_bytes()[1..6].iter().all(u8::is_ascii_digit)
                && l.as_bytes()[6] == b' '
        })
        .map(|l| l.split(':').next().unwrap_or("").to_owned())
        .collect()
}

/// A written member manifest; the example carries none (N14-L435).
const MEMBER: &str =
    "[package]\nname     = \"blinky\"\nversion  = \"0.1.0\"\nproducts = [\"quartzite\"]\n";

fn assert_no_panic(r: &Run) {
    assert!(!r.all().contains("panicked"), "{r:?}");
    assert!(!r.all().contains("overflow"), "{r:?}");
}

/// R1 (S1): deleting `init:` built an image that zeroes no `.bss`, exit 0. The runtime state of
/// an `every` task lives in `.bss`, so `zero(.bss)` is an entry the program needs:
/// `Q34401 runtime_entry_missing` naming `init`, from `check` and from `build`, and no file.
#[test]
fn r1_a_program_without_init_is_q34401_and_builds_nothing() {
    let ws = scratch("r1");
    edit(
        &ws,
        SRC,
        "    init: [zero(.bss), copy(.data, from: flash)],\n",
        "",
    );
    for verb in ["check", "build"] {
        let r = qz(&ws, &[verb]);
        assert_eq!(r.exit, 1, "{verb}: {r:?}");
        assert_eq!(
            heads(&r),
            vec!["Q34401 runtime_entry_missing"],
            "{verb}: {r:?}"
        );
        assert!(
            r.stdout.contains("`init`"),
            "{verb}: names the entry: {r:?}"
        );
        assert!(
            r.stdout.contains("zero(.bss)"),
            "{verb}: says what to write: {r:?}"
        );
    }
    assert!(!ws.join(OUT).exists(), "a refused build wrote");
}

/// C1 (S1): an argument that is not Unicode panicked in `std::env::args`, exit 101. It is
/// `M00104 argument_unresolved`, exit 1, no panic text (N14-L426).
#[test]
fn c1_an_argument_that_is_not_unicode_is_m00104() {
    let ws = scratch("c1");
    #[cfg(windows)]
    let bad: std::ffi::OsString = {
        use std::os::windows::ffi::OsStringExt;
        std::ffi::OsString::from_wide(&[u16::from(b'x'), 0xD800])
    };
    #[cfg(unix)]
    let bad: std::ffi::OsString = {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(vec![b'x', 0xFF])
    };
    let r = qz_os(&ws, &["check".into(), bad]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert_eq!(heads(&r), vec!["M00104 argument_unresolved"], "{r:?}");
    assert!(r.stdout.contains("not Unicode"), "{r:?}");
    assert_no_panic(&r);
}

/// R3 (S2), E10: deleting `idle:`, `stack:`, `frames:` or `vectors:` passed `check` and failed
/// `build` as a tool defect (or with unfilled arguments). Each is `Q34401 runtime_entry_missing`
/// naming the entry, from `check` and from `build` alike, with every argument filled.
#[test]
fn r3_each_missing_image_entry_is_q34401_from_check_and_build() {
    for (entry, line) in [
        ("idle", "    idle: wfi,\n"),
        ("stack", "    stack: board.sram1[0x7000..0x8000],\n"),
        ("frames", "    frames: board.sram1.static,\n"),
        ("vectors", "    vectors: board.image.app,\n"),
    ] {
        let ws = scratch(&format!("r3_{entry}"));
        edit(&ws, SRC, line, "");
        for verb in ["check", "build"] {
            let r = qz(&ws, &[verb]);
            assert_eq!(r.exit, 1, "{entry} {verb}: {r:?}");
            assert_eq!(
                heads(&r),
                vec!["Q34401 runtime_entry_missing"],
                "{entry} {verb}: {r:?}"
            );
            assert!(
                r.stdout.contains(&format!("`{entry}`")),
                "{entry} {verb}: names the entry: {r:?}"
            );
            assert!(
                !r.stdout.contains("<n>") && !r.stdout.contains("<what it takes>"),
                "{entry} {verb}: unfilled argument: {r:?}"
            );
        }
    }
}

/// R2 (S2): a member outside the workspace root was read and built. It is refused as the
/// user's manifest error at the member's string, exit 1.
#[test]
fn r2_a_member_outside_the_root_is_refused() {
    let ws = scratch("r2");
    copy_dir(&ws.join("blinky"), &ws.join("../outside/blinky"));
    edit(
        &ws,
        "lithos.toml",
        "members = [\"board\", \"blinky\"]",
        "members = [\"board\", \"../outside/blinky\"]",
    );
    let r = qz(&ws, &["build"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert_eq!(heads(&r), vec!["M00125 manifest_incomplete"], "{r:?}");
    assert!(r.stdout.contains("lithos.toml:6:"), "at the member: {r:?}");
    assert!(r.stdout.contains("inside the workspace"), "{r:?}");
    assert!(!ws.join("derived/quartzite").exists(), "{r:?}");
}

/// R4 (S2): a package name with `/` wrote a nested tree; `../../../evil` was a tool defect.
/// A name outside the 10.2 grammar (dotted lower snake segments) is the user's error, exit 1.
#[test]
fn r4_a_package_name_outside_the_grammar_is_refused() {
    for bad in ["a/b", "../../../evil", "Blinky"] {
        let ws = scratch("r4");
        write(&ws, "blinky/lithos.toml", MEMBER);
        edit(
            &ws,
            "blinky/lithos.toml",
            "name     = \"blinky\"",
            &format!("name     = \"{bad}\""),
        );
        let r = qz(&ws, &["build"]);
        assert_eq!(r.exit, 1, "{bad}: {r:?}");
        assert_eq!(
            heads(&r),
            vec!["M00125 manifest_incomplete"],
            "{bad}: {r:?}"
        );
        assert!(r.stdout.contains("blinky/lithos.toml:2:"), "{bad}: {r:?}");
        assert!(r.stdout.contains("lower snake"), "{bad}: {r:?}");
        assert!(!ws.join("derived/quartzite").exists(), "{bad}: {r:?}");
    }
}

/// R6 (S2): a source under any `tests/` directory was set aside unchecked; only the member's
/// own `tests/` holds test sources (N14-L420). `blinky/src/tests/more.qz` is a program source.
#[test]
fn r6_only_the_members_own_tests_directory_is_set_aside() {
    let ws = scratch("r6");
    write(
        &ws,
        "blinky/src/tests/more.qz",
        "task blonk(x: Pin[Output]) { nosuch.set(true); }\n",
    );
    for verb in ["check", "build"] {
        let r = qz(&ws, &[verb]);
        assert_ne!(r.exit, 0, "{verb}: {r:?}");
        assert!(
            r.all().contains("blinky/src/tests/more.qz"),
            "{verb}: {r:?}"
        );
    }
    assert!(!ws.join(OUT).exists(), "a refused build wrote");
}

/// R7 (S2): a failed write left a new ELF beside a stale annotation. A build whose write fails
/// replaces none of the three files (lithos 10.1, Outcomes without a code (2)).
#[test]
fn r7_a_failed_write_leaves_every_earlier_artifact_whole() {
    let ws = scratch("r7");
    assert_eq!(qz(&ws, &["build"]).exit, 0);
    let elf = std::fs::read(ws.join(OUT).join("@default.elf")).expect("elf");
    let lir = std::fs::read(ws.join(OUT).join("@default.lir")).expect("lir");
    edit(&ws, SRC, "every 500ms", "every 250ms");
    let ann = ws.join(OUT).join("@default.annotation.json");
    std::fs::remove_file(&ann).expect("rm annotation");
    std::fs::create_dir(&ann).expect("a directory where the annotation belongs");
    let r = qz(&ws, &["build"]);
    assert_eq!(r.exit, 2, "{r:?}");
    assert!(r.stderr.contains("qz: io: "), "{r:?}");
    assert_eq!(
        std::fs::read(ws.join(OUT).join("@default.elf")).expect("elf"),
        elf,
        "the ELF was replaced"
    );
    assert_eq!(
        std::fs::read(ws.join(OUT).join("@default.lir")).expect("lir"),
        lir,
        "the LIR was replaced"
    );
    let left: Vec<String> = std::fs::read_dir(ws.join(OUT))
        .expect("dir")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        left.iter().all(|n| !n.starts_with('.')),
        "a temporary was left: {left:?}"
    );
}

/// R7 on a fresh workspace: no file of the set is written when one fails.
#[test]
fn r7_a_failed_first_write_writes_no_file() {
    let ws = scratch("r7_fresh");
    std::fs::create_dir_all(ws.join(OUT).join("@default.annotation.json")).expect("mkdir");
    let r = qz(&ws, &["build"]);
    assert_eq!(r.exit, 2, "{r:?}");
    assert!(!ws.join(OUT).join("@default.elf").exists(), "{r:?}");
    assert!(!ws.join(OUT).join("@default.lir").exists(), "{r:?}");
}

/// R5 (S2): user errors reported as tool defects. A byte outside the lexical table in the
/// program source (not UTF-8, a BOM) is `R10101 lexical_invalid`, as in a `tests/` source.
#[test]
fn r5_a_lexical_error_in_the_program_source_is_r10101() {
    for (what, bytes) in [
        ("not UTF-8", b"\xFF".as_slice()),
        ("BOM", b"\xEF\xBB\xBF".as_slice()),
    ] {
        let ws = scratch("r5_lex");
        let mut src = std::fs::read(ws.join(SRC)).expect("src");
        let mut b = bytes.to_vec();
        b.append(&mut src);
        std::fs::write(ws.join(SRC), b).expect("write");
        let r = qz(&ws, &["check"]);
        assert_eq!(r.exit, 1, "{what}: {r:?}");
        assert_eq!(heads(&r), vec!["R10101 lexical_invalid"], "{what}: {r:?}");
        assert!(r.stdout.contains("blinky/blinky.qz:1:1"), "{what}: {r:?}");
    }
}

/// R5: `members` naming one directory twice, and `products` naming no product, are the user's
/// manifest errors (exit 1), not "two quartzite members" or "no quartzite member" defects.
#[test]
fn r5_manifest_value_errors_are_the_users() {
    let ws = scratch("r5_twice");
    edit(
        &ws,
        "lithos.toml",
        "members = [\"board\", \"blinky\"]",
        "members = [\"board\", \"blinky\", \"blinky\"]",
    );
    let r = qz(&ws, &["check"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert_eq!(heads(&r), vec!["M00125 manifest_incomplete"], "{r:?}");
    assert!(r.stdout.contains("twice"), "{r:?}");

    let ws = scratch("r5_qz");
    write(&ws, "blinky/lithos.toml", MEMBER);
    edit(
        &ws,
        "blinky/lithos.toml",
        "products = [\"quartzite\"]",
        "products = [\"qz\"]",
    );
    let r = qz(&ws, &["check"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert_eq!(heads(&r), vec!["M00125 manifest_incomplete"], "{r:?}");
    assert!(r.stdout.contains("`quartzite`"), "names the product: {r:?}");
}

/// R5 and E15: a construct this toolchain does not build (`while`) is a plain refusal naming the
/// form, its place and what is read instead, never called a tool defect (N14-L429); exit 3.
#[test]
fn r5_e15_an_unbuilt_construct_is_a_plain_refusal() {
    let ws = scratch("e15");
    edit(&ws, SRC, "led.set(on); }", "while on { led.set(on); } }");
    for verb in ["check", "build"] {
        let r = qz(&ws, &[verb]);
        assert_eq!(r.exit, 3, "{verb}: {r:?}");
        let first = r.stderr.lines().next().unwrap_or("");
        assert!(
            first.starts_with("qz: not built: blinky/blinky.qz:"),
            "{verb}: {r:?}"
        );
        assert!(!r.stderr.contains("tool defect"), "{verb}: {r:?}");
        assert!(!r.stderr.contains("a defect"), "{verb}: {r:?}");
    }
}

/// R9 (S3): the refusal of the `use` line kept its form and lost its plain words. A program with
/// no `use` line (and not empty, which is coded, below) prints what this toolchain reads there.
#[test]
fn r9_a_refusal_prints_its_plain_words() {
    let ws = scratch("r9");
    write(&ws, SRC, "policy { ..std.policy }\n");
    let r = qz(&ws, &["check"]);
    assert_eq!(r.exit, 3, "{r:?}");
    assert!(r.stderr.contains("0 `use` lines"), "{r:?}");
    assert!(r.stderr.contains("board_netlist as <alias>"), "{r:?}");
}

/// C2 (S2): an inverted region overflowed in a debug build. It is refused, exit 1, the same in
/// every build profile.
#[test]
fn c2_an_inverted_region_is_refused_without_overflow() {
    let ws = scratch("c2");
    edit(
        &ws,
        "pkgs/lib.st/stm32g474.qzf",
        "region sram1: data[0x2000_0000..0x2001_4000]",
        "region sram1: data[0x2001_4000..0x2000_0000]",
    );
    let r = qz(&ws, &["build"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert_no_panic(&r);
}

/// E8 (W5): `R10214 other_language_word` printed no new spelling. Its fix-it is the new spelling
/// of the line as written.
#[test]
fn e8_a_retired_spelling_prints_its_new_spelling() {
    let ws = scratch("e8");
    edit(
        &ws,
        SRC,
        "tick: periodic(board.tim6, at: 1kHz),",
        "tick: board.tim6 at 1kHz periodic,",
    );
    let r = qz(&ws, &["check"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert_eq!(heads(&r), vec!["R10214 other_language_word"], "{r:?}");
    assert!(
        r.stdout
            .contains("= fix: tick: periodic(board.tim6, at: 1kHz)"),
        "{r:?}"
    );
}

/// E11 (W6): `Q34018` named the resource by its leaf. It names `board.led` and the parameter
/// `led` the task already has.
#[test]
fn e11_a_board_path_in_a_body_names_the_parameter_to_use() {
    let ws = scratch("e11");
    edit(&ws, SRC, "led.set(on); }", "board.led.set(on); }");
    let r = qz(&ws, &["check"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert_eq!(
        heads(&r),
        vec!["Q34018 context_resource_not_parameter"],
        "{r:?}"
    );
    assert!(r.stdout.contains("`board.led`"), "{r:?}");
    assert!(r.stdout.contains("= fix: write `led`"), "{r:?}");
}

/// E13 (W7): `R26004 carry_hand_edited` named `lithos adopt` and `lithos derive`, which this
/// toolchain does not ship. The fix restores the carry; the note says no line can be named.
#[test]
fn e13_a_hand_edited_carry_names_a_fix_this_toolchain_has() {
    let ws = scratch("e13");
    edit(
        &ws,
        CARRY,
        "class: mcu, facet_hash: sha256:a",
        "class: mcu, facet_hash: sha256:b",
    );
    let r = qz(&ws, &["check"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert_eq!(heads(&r), vec!["R26004 carry_hand_edited"], "{r:?}");
    let fix = r
        .stdout
        .lines()
        .find(|l| l.starts_with("  = fix: "))
        .unwrap_or_else(|| panic!("no fix line: {r:?}"));
    assert!(fix.contains("version control"), "{r:?}");
    assert!(
        !fix.contains("lithos adopt") && !fix.contains("lithos derive"),
        "{r:?}"
    );
    assert!(r.stdout.contains("cannot name the edited line"), "{r:?}");
}

/// E14 (W7, D2): a removed carry gave two `R26003` for one cause and no fix. One diagnostic, at
/// the first `use`, naming the other `use` and a fix this toolchain has.
#[test]
fn e14_a_missing_carry_is_one_diagnostic_with_a_fix() {
    let ws = scratch("e14");
    std::fs::remove_file(ws.join(CARRY)).expect("rm carry");
    let r = qz(&ws, &["check"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert_eq!(heads(&r), vec!["R26003 subject_unresolved"], "{r:?}");
    assert!(r.stdout.contains("blinky/blinky.qz:1:"), "{r:?}");
    assert!(r.stdout.contains("blinky/tests/blink_toggles.qz"), "{r:?}");
    let fix = r
        .stdout
        .lines()
        .find(|l| l.starts_with("  = fix: "))
        .unwrap_or_else(|| panic!("no fix line: {r:?}"));
    assert!(fix.contains("version control"), "{r:?}");
}

// ---- slice 3 close-out (ticket ~RKT54G3) ----

/// The `blinky.qz` lines a test removes or rewrites.
const FPU: &str = "    fpu: save_in_isr(false),\n";
const ROOT: &str = "watchdog board.iwdg every 250ms startup 1.5s { watch blink; }";
const POLICY_WAIVERS: &str = "waivers: 1 }";

/// 20.4: `fpu` is required on every core with an FPU whatever the program computes; the part's
/// `runtime_default` states one for the G474. A missing `fpu:` was defaulted silently, exit 0.
/// It is `Q34401 runtime_entry_missing` naming `fpu`, from `check` and `build`, and no file.
#[test]
fn closeout_a_missing_fpu_entry_is_q34401() {
    let ws = scratch("fpu");
    edit(&ws, SRC, FPU, "");
    for verb in ["check", "build"] {
        let r = qz(&ws, &[verb]);
        assert_eq!(r.exit, 1, "{verb}: {r:?}");
        assert_eq!(
            heads(&r),
            vec!["Q34401 runtime_entry_missing"],
            "{verb}: {r:?}"
        );
        assert!(r.stdout.contains("`fpu`"), "{verb}: names the entry: {r:?}");
        assert!(
            r.stdout.contains("save_in_isr"),
            "{verb}: says what to write: {r:?}"
        );
    }
    assert!(!ws.join(OUT).exists(), "a refused build wrote");
}

/// An empty program was refused as "not built", exit 3, as if it might be valid. It decides
/// nothing: `Q07216 decision_startup_identity_missing` (stage 0, the first open decision), exit
/// 1, with a note naming the `use` line a program starts with.
#[test]
fn closeout_an_empty_program_is_a_coded_error() {
    let ws = scratch("empty");
    write(&ws, SRC, "");
    let r = qz(&ws, &["check"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert_eq!(
        heads(&r),
        vec!["Q07216 decision_startup_identity_missing"],
        "{r:?}"
    );
    assert!(r.stdout.contains("blinky/blinky.qz:1:1"), "{r:?}");
    assert!(r.stdout.contains("board_netlist as board;"), "{r:?}");
    assert!(!r.stderr.contains("not built"), "{r:?}");
}

/// With no `watchdog` line the generated panic path, which resets by the watchdog it stops
/// kicking (29.5.5), waits forever: `panic: reset_system` and a budget timer built an image that
/// hangs on the first overrun, exit 0. It is a plain refusal from `check` and `build` (N14-L429),
/// naming `panic:` and the line to write; no file.
#[test]
fn closeout_a_panic_path_with_no_watchdog_is_refused() {
    let ws = scratch("nowdt");
    ceiling(&ws, "[policy]\nwaivers = 2\n");
    edit(&ws, SRC, ROOT, "");
    edit(
        &ws,
        SRC,
        POLICY_WAIVERS,
        "supervision.watchdog: optional assumed(because: \"bench\", expires: \"2027-06-30\"), waivers: 2 }",
    );
    edit(
        &ws,
        SRC,
        "panic: reset_after(blackbox)",
        "panic: reset_system",
    );
    for verb in ["check", "build"] {
        let r = qz(&ws, &[verb]);
        assert_eq!(r.exit, 3, "{verb}: {r:?}");
        assert!(r.stderr.contains("qz: not built: "), "{verb}: {r:?}");
        assert!(r.stderr.contains("reset_system"), "{verb}: {r:?}");
        assert!(r.stderr.contains("watchdog board.<w>"), "{verb}: {r:?}");
        assert!(!r.stderr.contains("tool defect"), "{verb}: {r:?}");
    }
    assert!(!ws.join(OUT).exists(), "a refused build wrote");
}

/// The `startup d` window of the `watchdog` line is not checked against `t_boot` (`Q34308` is not run); the
/// build names `startup_time` among the checks not run whenever the line writes one (29.5.5).
#[test]
fn closeout_an_unchecked_startup_window_is_named() {
    let ws = scratch("startup");
    let r = qz(&ws, &["build"]);
    assert_eq!(r.exit, 0, "{r:?}");
    assert!(
        r.stderr.lines().any(|l| l == "startup_time"),
        "the window is named: {r:?}"
    );
}

/// W4 (E6): a lone CR was "byte outside the lexical table". The note names `U+000D` and says it
/// is a CR not followed by LF.
#[test]
fn closeout_w4_a_lone_cr_is_named() {
    let ws = scratch("w4");
    edit(&ws, SRC, "led.set(on);", "led.set(on);\r");
    let r = qz(&ws, &["check"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert_eq!(heads(&r), vec!["R10101 lexical_invalid"], "{r:?}");
    assert!(r.stdout.contains("U+000D"), "{r:?}");
    assert!(r.stdout.contains("not followed by LF"), "{r:?}");
}

/// R8: `edition = "9.9"` was accepted. Toolchain 0.1.x accepts edition `"0.1"` only; another is
/// `M00113 toolchain_mismatch` printing the manifest's edition and the accepted set (10.2,
/// N14-L382), at the value; exit class 5 (10.1).
#[test]
fn closeout_r8_an_edition_the_toolchain_does_not_accept_is_m00113() {
    let ws = scratch("r8");
    edit(&ws, "lithos.toml", "edition = \"0.1\"", "edition = \"9.9\"");
    let r = qz(&ws, &["check"]);
    assert_eq!(r.exit, 5, "exit class 5 (10.1): {r:?}");
    assert_eq!(heads(&r), vec!["M00113 toolchain_mismatch"], "{r:?}");
    assert!(r.stdout.contains("lithos.toml:"), "{r:?}");
    assert!(r.stdout.contains("`9.9`"), "{r:?}");
    assert!(r.stdout.contains("`0.1`"), "{r:?}");
}

/// O2: `--format` written twice was accepted, last wins; `--format=json` was refused with every
/// flag listed. The first is `M00104` naming the flag; the second's fix is `--format json`.
#[test]
fn closeout_o2_format_twice_and_the_equals_form() {
    let ws = scratch("o2");
    let r = qz(&ws, &["check", "--format", "json", "--format", "text"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert!(r.all().contains("M00104"), "{r:?}");
    assert!(r.all().contains("twice"), "{r:?}");
    let r = qz(&ws, &["check", "--format=json"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert!(r.all().contains("`--format json`"), "{r:?}");
}

/// O3: `--workspace` at no directory said "missing `[workspace]`". The note says the directory
/// does not exist.
#[test]
fn closeout_o3_a_workspace_flag_at_no_directory_says_so() {
    let ws = scratch("o3");
    let gone = ws.join("no_such_dir");
    let r = qz(
        &ws,
        &["check", "--workspace", gone.to_str().expect("utf-8")],
    );
    assert_eq!(r.exit, 1, "{r:?}");
    assert!(r.stdout.contains("M00125"), "{r:?}");
    assert!(r.stdout.contains("does not exist"), "{r:?}");
}

/// O4: `Q88001 placement_no_region` printed no span. It spans the `runtime` block.
#[test]
fn closeout_o4_a_placement_with_no_region_has_a_span() {
    let ws = scratch("o4");
    edit(&ws, SRC, "sram1[0x7000..0x8000]", "sram1[0x7000..0x7000]");
    let r = qz(&ws, &["build"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert_eq!(heads(&r), vec!["Q88001 placement_no_region"], "{r:?}");
    assert!(r.stdout.contains("--> blinky/blinky.qz:"), "{r:?}");
}

// ---- the `[policy]` ceilings (lithos 10.2 Policy homes and precedence; N14-L356, N14-L438) ----

const WRITTEN: &str = "waivers: 1 }";

/// Replaces the `[policy]` table, the last one of the example's manifest, by `table`.
fn ceiling(ws: &Path, table: &str) {
    let p = ws.join("lithos.toml");
    let s = std::fs::read_to_string(&p).expect("readable");
    let (head, _) = s
        .split_once("[policy]")
        .expect("the example writes [policy]");
    std::fs::write(&p, format!("{head}{table}")).expect("writable");
}

#[test]
fn a_source_key_past_its_ceiling_is_m00128_at_the_entry() {
    // (manifest `[policy]`, source entries in place of `waivers: 1 }`, key, ceiling line)
    for (table, source, key, line) in [
        ("", "waivers: 1 }", "waivers", "waivers = 1"),
        (
            "[policy]\nwaivers = 0\n",
            "waivers: 1 }",
            "waivers",
            "waivers = 1",
        ),
        (
            "[policy]\nwaivers = 1\n",
            "waivers: 1, dep_waivers: 1 }",
            "dep_waivers",
            "dep_waivers = 1",
        ),
        (
            "[policy]\nwaivers = 1\n",
            "waivers: 1, retire_waivers: 2 }",
            "retire_waivers",
            "retire_waivers = 2",
        ),
        (
            "[policy]\nwaivers = 1\n",
            "waivers: 1, min_serials: 2 }",
            "min_serials",
            "min_serials = 2",
        ),
        (
            "[policy]\nwaivers = 1\n",
            "waivers: 1, retire_age_report: 100d }",
            "retire_age_report",
            "retire_age_report = \"100d\"",
        ),
    ] {
        let ws = scratch("m00128");
        ceiling(&ws, table);
        edit(&ws, SRC, WRITTEN, source);
        for verb in ["check", "build"] {
            let r = qz(&ws, &[verb]);
            assert_eq!(r.exit, 1, "{key} {verb}: {r:?}");
            assert_eq!(
                heads(&r),
                vec!["M00128 policy_exceeds_workspace"],
                "{key} {verb}: {r:?}"
            );
            assert!(r.stdout.contains("blinky/blinky.qz:"), "{key}: {r:?}");
            assert!(r.stdout.contains(line), "{key}: the line to edit: {r:?}");
            assert!(r.stdout.contains("[policy]"), "{key}: {r:?}");
        }
        assert!(!ws.join(OUT).exists(), "{key}: a refused build wrote");
    }
}

#[test]
fn a_source_key_at_or_under_its_ceiling_is_accepted() {
    let ws = scratch("tighter");
    ceiling(&ws, "[policy]\nwaivers = 5\ndep_waivers = 1\n");
    edit(
        &ws,
        SRC,
        WRITTEN,
        "waivers: 1, dep_waivers: 0, min_serials: 4, retire_age_report: 30d }",
    );
    let r = qz(&ws, &["check"]);
    assert_eq!(r.exit, 0, "{r:?}");
}

#[test]
fn an_unwritten_waivers_key_takes_the_workspace_value() {
    let ws = scratch("inherit");
    edit(&ws, SRC, WRITTEN, "}");
    let r = qz(&ws, &["check"]);
    assert_eq!(r.exit, 0, "{r:?}");
    ceiling(&ws, "");
    let r = qz(&ws, &["check"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert_eq!(heads(&r), vec!["R26344 waiver_ceiling_exceeded"], "{r:?}");
    assert!(r.stdout.contains("[policy]"), "where to raise it: {r:?}");
}
