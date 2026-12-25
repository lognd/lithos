//! The committed example projects keep the template layout (lithos 14.5.2, decision N14-L435):
//! one workspace manifest, one manifest per vendored package and none per member; each states in
//! its README what `qz` does with it.

use std::path::{Path, PathBuf};
use std::process::Command;

use cuprite_board::compile_board;
use cuprite_front::Source;
use quartzite_corpus as corpus;

fn examples() -> PathBuf {
    corpus::repo_root().join("examples")
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.expect("a directory entry").path())
        .collect()
}

/// Every `lithos.toml` under `dir`, relative to `root`.
fn manifests(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    for p in entries(dir) {
        if p.is_dir() {
            manifests(root, &p, out);
        } else if p.ends_with("lithos.toml") {
            let rel = p.strip_prefix(root).expect("under root");
            out.push(rel.to_path_buf());
        }
    }
}

#[test]
fn an_example_has_one_root_manifest_and_one_per_package() {
    for project in entries(&examples()) {
        assert!(project.join("README.md").is_file(), "{}", project.display());
        let mut found = Vec::new();
        manifests(&project, &project, &mut found);
        found.sort();
        let mut want = vec![PathBuf::from("lithos.toml")];
        for pkg in entries(&project.join("pkgs")) {
            let name = pkg.file_name().expect("a name").to_string_lossy();
            want.push(Path::new("pkgs").join(&*name).join("lithos.toml"));
        }
        want.sort();
        assert_eq!(found, want, "{}", project.display());
    }
}

/// The facet files of `bldc_esc` are the cuprite fixture packages and its firmware fact files
/// the quartzite G474 fixtures (N14-Q246), byte for byte.
#[test]
fn the_esc_packages_equal_the_conformance_fixtures() {
    let fixtures = corpus::repo_root().join("conformance/cuprite/_fixtures/pkgs");
    let facts = corpus::repo_root().join("conformance/quartzite/_fixtures/g4");
    for pkg in entries(&examples().join("bldc_esc/pkgs")) {
        let name = pkg.file_name().expect("a name");
        for f in entries(&pkg) {
            if f.ends_with("lithos.toml") {
                continue;
            }
            let file = f.file_name().expect("a name");
            let other = if f.extension().is_some_and(|x| x == "cupp") {
                fixtures.join(name).join(file)
            } else {
                facts.join(file)
            };
            assert_eq!(
                std::fs::read(&f).expect("readable"),
                std::fs::read(&other).unwrap_or_else(|e| panic!("{}: {e}", other.display())),
                "{}",
                f.display()
            );
        }
    }
}

/// A scratch directory no other test of this process shares. Tests run in parallel threads of one
/// process, so the process id alone does not separate them: two tests that pick one tag (as
/// `apogee_u32_conv` was picked by a test and by a loop row) clear and fill one directory while a
/// `qz` child of the other holds files in it, which on Windows is os error 32 (sharing violation)
/// in `clear_dir`. A counter makes every call distinct whatever tag it is given, and the clock
/// reading keeps a later process that reuses this process id (Windows reuses ids quickly, and
/// nextest runs one process per test) off a directory an earlier, panicked test left behind.
fn scratch_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    std::env::temp_dir().join(format!("qz_{tag}_{}_{ns}_{n}", std::process::id()))
}

#[test]
fn a_scratch_dir_is_never_handed_out_twice_for_one_tag() {
    let a = scratch_dir("same");
    let b = scratch_dir("same");
    assert_ne!(a, b);
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("mkdir");
    for p in entries(from) {
        let dst = to.join(p.file_name().expect("a name"));
        if p.is_dir() {
            copy_dir(&p, &dst);
        } else {
            std::fs::copy(&p, &dst).expect("copy");
        }
    }
}

// frob:accept SYS013 because="the test forms the netlist with cuprite-board as the board compiler does and hands it to qz as a file; qz carries no library edge to cuprite outside tests; drop when the carry flow is declared"
/// The `BoardNetlist@1` text the cuprite compiler forms from `board` over the packages of `ws`.
fn netlist_of(ws: &Path, board: &str) -> Vec<u8> {
    let texts: Vec<(String, String)> = entries(&ws.join("pkgs"))
        .iter()
        .map(|p| {
            p.file_name()
                .expect("a name")
                .to_string_lossy()
                .into_owned()
        })
        .filter(|n| ws.join("pkgs").join(n).join("facets.cupp").is_file())
        .map(|n| {
            let text = std::fs::read_to_string(ws.join(format!("pkgs/{n}/facets.cupp")))
                .expect("a facet file");
            (n, text)
        })
        .collect();
    let packages: Vec<(&str, Source<'_>)> = texts
        .iter()
        .map(|(n, text)| (n.as_str(), Source { path: n, text }))
        .collect();
    let source = Source {
        path: "board/esc_a.cup",
        text: board,
    };
    let c = compile_board(source, &packages).expect("the board compiles");
    regolith_carry::print(&c.carry)
}

/// With the netlist formed from its board, `qz check` finds the MCU and its facts: the board
/// states the boot record and `lib.arm` is in `[dependencies]`. What it stops at is a construct
/// this toolchain has not built.
#[test]
fn the_esc_firmware_is_bound_to_the_netlist_of_its_board() {
    let ws = scratch_dir("esc");
    clear_dir(&ws);
    copy_dir(&examples().join("bldc_esc"), &ws);
    clear_dir(&ws.join(".lithos"));
    let read =
        |rel: &str| std::fs::read_to_string(ws.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    let netlist = netlist_of(&ws, &read("board/esc_a.cup"));
    let boot = "boot: { mcu: { debug: swd, mode: flash, reset: mcu.nrst } }";
    let netlist_text = String::from_utf8_lossy(netlist.as_ref());
    assert!(netlist_text.contains(boot), "{netlist_text}");
    // The PWM cases read this copy instead of compiling the board again.
    let copy =
        corpus::repo_root().join("conformance/quartzite/_fixtures/bldc_esc/board_netlist.lart");
    let copy = std::fs::read_to_string(copy).expect("the netlist fixture");
    assert_eq!(netlist_text, copy, "the netlist fixture is stale");
    let run = ws.join(".lithos/run/board/cuprite");
    std::fs::create_dir_all(&run).expect("mkdir");
    std::fs::write(run.join("esc_a@r1.board_netlist.lart"), netlist).expect("write");
    let out = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg("check")
        .current_dir(&ws)
        .output()
        .expect("qz runs");
    let all = [out.stdout, out.stderr].concat();
    let all = String::from_utf8_lossy(&all);
    assert!(!all.contains("Q07009"), "{all}");
    assert_eq!(out.status.code(), Some(0), "{all}");
    let built = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg("build")
        .current_dir(&ws)
        .output()
        .expect("qz runs");
    let built_code = built.status.code();
    let built = [built.stdout, built.stderr].concat();
    let built = String::from_utf8_lossy(&built);
    // Ticket ~CMA8V6B (no spec change: the instruction rows are fixture text): the architecture file has the `smull` and `smlal` rows, so the
    // whole program is built to an image: exit 0.
    assert_eq!(built_code, Some(0), "{built}");
    // Ticket ~8BBB3TS: the `shared refs` of prelude.qz is built (4 bytes, one access, no writer), so
    // `qz build` stops at the first task body: the typed fns are built (N14-L452) and the encoder
    // `enc` is bound (N14-L453); the `Latest<DqRef>` view `r` is bound (N14-L454); the `&ResetCause` `cause` is held (16.2, N14-L455: bound and never read, not latched);
    // the call of `clarke_park` takes two readings and the held angle (N14-L457);
    // the call of `std.control.pid` is lowered inline (N14-L459) with its error `rf.id - i.d`,
    // a field of a held reference and of a call result (N14-L460, ticket ~55ZFQ0T); `qz build` stops at
    // the duty write: a `Duty3` to the `Saturating<Pwm3>` group is lowered (N14-L461, ticket ~A48ERTN);
    // the list `[vd, vq]` of `inv_park` and the aggregate parameter of `svm` are passed element by
    // element and field by field (N14-L462, ticket ~8HZAMAE), so every task body is lowered and the
    // build stopped in the backend at the missing `smull` row (Q07009 hardware_absent); ~CMA8V6B adds the rows.
    assert!(
        all.contains("shared refs: 4 bytes, .bss, one access, writers: none"),
        "{all}"
    );
    assert!(
        !all.contains("carried, not lowered: fn, layout, plant, shared"),
        "{all}"
    );
    assert!(
        all.contains("reset cause: not latched (bound, never read)"),
        "{all}"
    );
    assert!(!built.contains("Q07009"), "{built}");
    assert!(
        built.contains("build: 0 error, 0 report; exit 0"),
        "{built}"
    );
    assert!(
        ws.join("derived/quartzite/firmware/@default.elf").is_file(),
        "no image"
    );
    assert!(!built.contains("is a handle"), "{built}");
    assert!(!built.contains("`shared` is not built"), "{built}");
    // The front reads both files and every task body of the program, the `.hi` and `.lo` comparisons
    // of `regen` (~QNF1KGZ), the `adc1.eos -> run` line, and the claim items. The mid builds the
    // event run (22.2) and carries the `plant` as not lowered; it stops at the first item an image
    // needs and no lowering holds yet.
    // Step 2a (N14-L448): the front types the fn bodies and the two `fixed<i32, frac: 31>` constants.
    // Step 2b (N14-L449): the constants are evaluated to their mantissas and the typed fns are
    // carried (no body calls them yet). Ticket ~8BBB3TS builds the `shared` (see below).
    assert!(!all.contains("`fixed`"), "{all}");
}

/// What the `bldc_esc` README says: `qz check` reads the manifest and stops, exit 1, at the
/// board netlist carry no tool of this toolchain writes.
#[test]
fn qz_reads_the_esc_manifest_and_stops_at_the_missing_board_carry() {
    let out = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg("check")
        .current_dir(examples().join("bldc_esc"))
        .output()
        .expect("qz runs");
    let all = [out.stdout, out.stderr].concat();
    let all = String::from_utf8_lossy(&all);
    assert_eq!(out.status.code(), Some(1), "{all}");
    assert!(all.contains("R26003 subject_unresolved"), "{all}");
    assert!(all.contains("esc_a@r1.board_netlist"), "{all}");
}

/// The board of a source up to its first `test` block: its lines without comments, blank lines
/// and the `layout:` line.
fn board_lines(path: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .take_while(|l| !l.starts_with("test "))
        .map(|l| l.split("//").next().unwrap_or_default().trim_end())
        .filter(|l| !l.is_empty() && !l.trim_start().starts_with("layout:"))
        .map(str::to_owned)
        .collect()
}

/// The `blinky` board is the v0 listing of cuprite 7.19 in the current spellings; only its
/// `layout` line differs, because the example carries no layout file.
#[test]
fn the_blinky_board_is_the_spec_listing() {
    let spec =
        corpus::repo_root().join("conformance/cuprite/_examples/valid/7_19_sensor_board.cup");
    assert_eq!(
        board_lines(&examples().join("blinky/board/sensor_board.cup")),
        board_lines(&spec)
    );
}

/// The core clock comes from the MCU's `run` rows, whatever the modes are called (decision D5): four
/// modes with no mode named `run` give one clock; two distinct clocks are not built; a clock the
/// part's `clock_solved` entry does not state is refused.
#[test]
fn the_core_clock_is_read_from_the_run_state_rows() {
    let ws = scratch_dir("clock");
    if ws.exists() {
        std::fs::remove_dir_all(&ws).expect("clear the scratch copy");
    }
    copy_dir(&examples().join("bldc_esc"), &ws);
    if ws.join(".lithos").exists() {
        std::fs::remove_dir_all(ws.join(".lithos")).expect("clear the run dir");
    }
    std::fs::remove_file(ws.join("firmware/prelude.qz")).expect("the prelude");
    // The test file names `refs`, which the prelude declares: it goes with it.
    clean_tests(&ws);
    let shipped = std::fs::read_to_string(ws.join("firmware/esc.qz")).expect("the firmware");
    let end = shipped.find("let cause").expect("the first let");
    let program = format!(
        "{}let cause = board.reset_cause;\nlet tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center);\n",
        &shipped[..end]
    );
    std::fs::write(ws.join("firmware/esc.qz"), program).expect("write");
    let board = std::fs::read_to_string(ws.join("board/esc_a.cup")).expect("the board");
    let all_modes = "power_mode drive(f_pwm: 20kHz, align: .center, modulation: .svm) brake coast fault_safe { mcu: run(sysclk: 170MHz), drv: active }";
    assert!(board.contains(all_modes));
    let check = |board: &str| {
        let run = ws.join(".lithos/run/board/cuprite");
        std::fs::create_dir_all(&run).expect("mkdir");
        std::fs::write(
            run.join("esc_a@r1.board_netlist.lart"),
            netlist_of(&ws, board),
        )
        .expect("write");
        let out = Command::new(env!("CARGO_BIN_EXE_qz"))
            .arg("check")
            .current_dir(&ws)
            .output()
            .expect("qz runs");
        let all = [out.stdout, out.stderr].concat();
        (
            out.status.code(),
            String::from_utf8_lossy(&all).into_owned(),
        )
    };
    let (code, out) = check(&board);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("pwm tim1: 20000 Hz center, prescaler 0, reload 4250"),
        "{out}"
    );
    let two = board.replace(
        all_modes,
        "power_mode drive(f_pwm: 20kHz, align: .center, modulation: .svm) brake { mcu: run(sysclk: 170MHz), drv: active }\n    power_mode coast fault_safe { mcu: run(sysclk: 160MHz), drv: active }",
    );
    let (code, out) = check(&two);
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains("two or more run core clocks"), "{out}");
    let (code, out) = check(&board.replace("sysclk: 170MHz", "sysclk: 160MHz"));
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("Q07121"), "{out}");
}

/// Remove a directory; one that is not there is already clear.
/// Drop the member test files of a scratch ESC whose prelude is gone.
fn clean_tests(ws: &Path) {
    clear_dir(&ws.join("firmware/tests"));
}

fn clear_dir(dir: &Path) {
    if dir.exists() {
        std::fs::remove_dir_all(dir).unwrap_or_else(|e| {
            // No retry: nothing in `qz` or this file holds a handle after the child exits, so a
            // sharing violation (Windows os error 32) is an outside scanner or a live child and
            // must be seen, not hidden.
            panic!("clear_dir: {}: {e}", dir.display())
        });
    }
}

/// A copy of the ESC with only `regen`: no prelude, no `current`; the identity check is the shipped `check`
/// (the boot reads the revision id and the strap pins, quartzite 16.2). `regen` reads `vbus` and branches on `.hi` and `.lo` (D12, ~7723AJF).
fn regen_only(name: &str, facets: impl Fn(String) -> String) -> PathBuf {
    let ws = scratch_dir(name);
    clear_dir(&ws);
    copy_dir(&examples().join("bldc_esc"), &ws);
    clear_dir(&ws.join(".lithos"));
    std::fs::remove_file(ws.join("firmware/prelude.qz")).expect("the prelude");
    // The test file names `refs`, which the prelude declares: it goes with it.
    clean_tests(&ws);
    let shipped = std::fs::read_to_string(ws.join("firmware/esc.qz")).expect("the firmware");
    let at = |s: &str| shipped.find(s).unwrap_or_else(|| panic!("`{s}` in esc.qz"));
    let policy =
        "policy { ..std.policy, startup.identity: check, pins.unused: pull_down, waivers: 0 }\n";
    let head = &shipped[shipped.find('\n').expect("a first line") + 1..at("task current(")];
    let head = &head[head.find('\n').expect("a policy line") + 1..];
    let first = &shipped[..=shipped.find('\n').expect("a first line")];
    let program = format!(
        "{first}{policy}{head}{}{}supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% {{ leaf regen; }}\n",
        &shipped[at("task regen(")..at("adc1.eos -> run")],
        &shipped[at("run regen(")..at("supervise root")],
    );
    std::fs::write(ws.join("firmware/esc.qz"), program).expect("write");
    let manifest = std::fs::read_to_string(ws.join("lithos.toml")).expect("the manifest");
    std::fs::write(ws.join("lithos.toml"), manifest).expect("write");
    let part = ws.join("pkgs/lib.st/facets.cupp");
    let text = std::fs::read_to_string(&part).expect("the facets");
    std::fs::write(&part, facets(text)).expect("write");
    let board = std::fs::read_to_string(ws.join("board/esc_a.cup")).expect("the board");
    let run = ws.join(".lithos/run/board/cuprite");
    std::fs::create_dir_all(&run).expect("mkdir");
    std::fs::write(
        run.join("esc_a@r1.board_netlist.lart"),
        netlist_of(&ws, &board),
    )
    .expect("write");
    ws
}

fn qz_build(ws: &Path) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg("build")
        .current_dir(ws)
        .output()
        .expect("qz runs");
    let all = [out.stdout, out.stderr].concat();
    (
        out.status.code(),
        String::from_utf8_lossy(&all).into_owned(),
    )
}

#[test]
fn a_regen_task_reading_the_bus_sensor_builds() {
    let ws = regen_only("regen", |t| t);
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("sense v_bus: adc2.ch(3)"), "{out}");
    assert!(out.contains("commit regen: brake.duty"), "{out}");
}

/// A part with no converter reference gives the chains no transfer map; the reading is refused as
/// not built, naming the field of the carry (D12, N14-Q290).
#[test]
fn a_chain_with_no_map_is_not_built_by_name() {
    let ws = regen_only("regen_nomap", |t| {
        let lines: Vec<&str> = t
            .lines()
            .filter(|l| !l.trim_start().starts_with("vref:"))
            .collect();
        assert_eq!(lines.len() + 1, t.lines().count(), "one vref line");
        lines.join("\n")
    });
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains("sense_chain.v_bus.map"), "{out}");
}

/// Rewrites the first line of the part facet of `ws` that starts with `key`.
fn edit_part_line(ws: &Path, key: &str, new: &str) {
    let part = ws.join("pkgs/lib.st/stm32g474.qzf");
    let text = std::fs::read_to_string(&part).expect("the part facet");
    let lines: Vec<String> = text
        .lines()
        .map(|l| {
            if l.starts_with(key) {
                new.to_owned()
            } else {
                l.to_owned()
            }
        })
        .collect();
    assert_ne!(lines.join("\n"), text.trim_end(), "`{key}` is in the facet");
    std::fs::write(&part, lines.join("\n") + "\n").expect("write");
}

/// A readable revision id is read and checked, so the report has no `board only` line.
#[test]
fn a_readable_revision_id_prints_no_board_only_line() {
    let ws = regen_only("id_readable", |t| t);
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    assert!(!out.contains("identity:"), "{out}");
}

/// `revision_id: unreadable(..)` under `startup.identity: check` reads the board identity only and
/// the report says so (quartzite 16.2, decision N14-L465).
#[test]
fn an_unreadable_revision_id_reports_board_only() {
    let ws = regen_only("id_unreadable", |t| t);
    edit_part_line(
        &ws,
        "revision_id",
        r#"revision_id: unreadable(source: "fixture: the part has no readable revision register");"#,
    );
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.lines()
            .any(|l| l == "identity: board only (revision id unreadable)"),
        "{out}"
    );
    clear_dir(&ws);
}

// frob:accept SYS013 because="the test forms the netlist with cuprite-board as `cup check` does and hands it to qz as a file; qz carries no library edge to cuprite outside tests; drop when the carry flow is declared"
/// What `cup check` does for the one board of a stress example: every `.cupp` file of every
/// vendored package and the board file compile, and the netlist is written where `qz` reads it.
fn cup_check(ws: &Path) {
    fn cupp(dir: &Path, out: &mut Vec<PathBuf>) {
        for p in entries(dir) {
            if p.is_dir() {
                cupp(&p, out);
            } else if p.extension().is_some_and(|x| x == "cupp") {
                out.push(p);
            }
        }
    }
    let mut texts: Vec<(String, String, String)> = Vec::new();
    for pkg in entries(&ws.join("pkgs")) {
        let name = pkg
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        let mut files = Vec::new();
        cupp(&pkg, &mut files);
        files.sort();
        for f in files {
            let rel = f.strip_prefix(ws).expect("under ws");
            let path = rel.display().to_string();
            let text = std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("{path}: {e}"));
            texts.push((name.clone(), path, text));
        }
    }
    let packages: Vec<(&str, Source<'_>)> = texts
        .iter()
        .map(|(n, path, text)| (n.as_str(), Source { path, text }))
        .collect();
    let boards: Vec<PathBuf> = entries(&ws.join("board"))
        .into_iter()
        .filter(|p| p.extension().is_some_and(|x| x == "cup"))
        .collect();
    assert_eq!(boards.len(), 1, "one board file");
    let text = std::fs::read_to_string(&boards[0]).expect("the board");
    let source = Source {
        path: "board/example.cup",
        text: &text,
    };
    let c = compile_board(source, &packages).unwrap_or_else(|e| panic!("cup check refused: {e:?}"));
    let run = ws.join(".lithos/run/board/cuprite");
    std::fs::create_dir_all(&run).expect("mkdir");
    let file = format!("{}@{}.board_netlist.lart", c.board, c.rev);
    std::fs::write(run.join(file), regolith_carry::print(&c.carry)).expect("write");
}

/// A scratch copy of the stress example `name` with `cup check` done: the commands of its README
/// run there, never inside `examples/`.
fn stress_copy(name: &str) -> PathBuf {
    stress_copy_as(name, name)
}

/// [`stress_copy`] into a directory named for `tag`, so parallel tests of one example do not meet.
fn stress_copy_as(name: &str, tag: &str) -> PathBuf {
    let ws = scratch_dir(tag);
    clear_dir(&ws);
    copy_dir(&examples().join(name), &ws);
    clear_dir(&ws.join(".lithos"));
    cup_check(&ws);
    ws
}

fn qz_check(ws: &Path) -> (Option<i32>, String) {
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

/// What the README of a stress example states and no more: `qz check` ends exit 0 on its report
/// lines, `qz build` ends exit 0, writes the image and says it is not a release input.
fn stress_example(name: &str, check_lines: &[&str]) {
    let ws = stress_copy(name);
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("check: 0 error, 0 report; exit 0"), "{out}");
    for line in check_lines {
        assert!(out.contains(line), "`{line}` in {out}");
    }
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("build: 0 error, 0 report; exit 0"), "{out}");
    assert!(out.contains("not a release input:"), "{out}");
    let elf = ws.join("derived/quartzite/firmware/@default.elf");
    let len = std::fs::metadata(&elf).expect("no image").len();
    assert!(len > 0, "an empty image");
    clear_dir(&ws);
}

/// `examples/quad_fc` (README): `cup check` and `qz check` exit 0, `qz build` exit 0 with the
/// image. The firmware is the built subset; nothing here claims the flight controller works.
#[test]
fn the_quad_fc_example_checks_and_builds_as_its_readme_states() {
    stress_example(
        "quad_fc",
        &[
            "pwm tim1: 400 Hz center, prescaler 3, reload 53125",
            "shared mode: 4 bytes, .bss, one access, writers: guard, ceiling: level 3",
            "carried, not lowered: layout",
            "pwm.duty -> tim1.ch(1, 2, 3)",
            "m4.duty -> tim1.ch(4)",
        ],
    );
}

/// `examples/apogee_fc` (README): the same three exit codes and the image.
#[test]
fn the_apogee_fc_example_checks_and_builds_as_its_readme_states() {
    stress_example("apogee_fc", &["carried, not lowered: layout"]);
}

/// `examples/grow_node` (README): `qz check` ends `carried, not lowered: layout`, `qz build` exit 0
/// with the image.
#[test]
fn the_grow_node_example_checks_and_builds_as_its_readme_states() {
    stress_example("grow_node", &["carried, not lowered: layout"]);
}

/// Replaces `from` by `to` (once) in the file `rel` of `ws`.
fn edit_source(ws: &Path, rel: &str, from: &str, to: &str) {
    let path = ws.join(rel);
    let text = std::fs::read_to_string(&path).expect("the source");
    assert_eq!(text.matches(from).count(), 1, "`{from}` once in {rel}");
    std::fs::write(&path, text.replace(from, to)).expect("write");
}

/// Motor 4 given a `Duty3` instead of the scalar duty the example writes: a single `Pwm` takes a
/// scalar duty (N14-L480 option A, speculative), not three channels' worth.
fn drive_m4_with_a_duty3(ws: &Path) {
    edit_source(
        ws,
        "firmware/fc.qz",
        "    m4.duty(mix4(ur, up)) commit at tim1.update;",
        "    m4.duty(mix3(ur, up)) commit at tim1.update;",
    );
}

/// The shared mode word at 16 bits: the backend stores widths 8 and 32 only.
fn mode_u16(ws: &Path) {
    edit_source(
        ws,
        "firmware/prelude.qz",
        "shared mode: i32 = 0;",
        "shared mode: u16 = 0;",
    );
    edit_source(ws, "firmware/fc.qz", "md: shared i32", "md: shared u16");
}

const DUTY_REFUSAL: &str = "a scalar duty on a single channel is one plain ratio";
const STORE_REFUSAL: &str = "store of a width other than 8 or 32 bits";

/// R1: a `Duty3` written to a single `Pwm` is refused by `qz check` as by `qz build`, with the words
/// of a scalar duty on a single channel and not of a group. The shipped example writes the scalar
/// duty `mix4(..)` to motor 4 and builds.
#[test]
fn check_refuses_a_duty3_on_a_single_pwm_as_build_does() {
    let ws = stress_copy_as("quad_fc", "r1_duty");
    drive_m4_with_a_duty3(&ws);
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains(DUTY_REFUSAL), "{out}");
    assert!(!out.contains("group of 1 channel"), "{out}");
    let (bcode, bout) = qz_build(&ws);
    assert_eq!(bcode, Some(3), "{bout}");
    assert!(bout.contains(DUTY_REFUSAL), "{bout}");
}

/// R1: a 16-bit shared word is refused by `qz check` as by `qz build`.
#[test]
fn check_refuses_a_16_bit_shared_store_as_build_does() {
    let ws = stress_copy_as("quad_fc", "r1_u16");
    mode_u16(&ws);
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains(STORE_REFUSAL), "{out}");
    let (bcode, bout) = qz_build(&ws);
    assert_eq!(bcode, Some(3), "{bout}");
    assert!(bout.contains(STORE_REFUSAL), "{bout}");
}

/// R1: one `qz check` reports every refusal lowering finds, the `Duty3` on a single channel in two tasks, and the build still stops at the first.
#[test]
fn check_reports_every_lowering_refusal_in_one_pass() {
    let ws = stress_copy_as("quad_fc", "r1_both");
    drive_m4_with_a_duty3(&ws);
    edit_source(
        &ws,
        "firmware/fc.qz",
        "task status(led: Pin[Output]) {",
        "task spare(m: Pwm) { m.duty(mix3(0V, 0V)) commit at tim1.update; }\ntask status(led: Pin[Output]) {",
    );
    edit_source(
        &ws,
        "firmware/fc.qz",
        "run status(board.led0)",
        "run spare(m4) every 5ms deadline 5ms budget 20us;\nrun status(board.led0)",
    );
    edit_source(
        &ws,
        "firmware/fc.qz",
        "leaf status; }",
        "leaf status; leaf spare; }",
    );
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains(DUTY_REFUSAL), "{out}");
    assert_eq!(out.matches("not built: ").count(), 2, "{out}");
    let (bcode, bout) = qz_build(&ws);
    assert_eq!(bcode, Some(3), "{bout}");
    assert_eq!(bout.matches("not built: ").count(), 1, "{bout}");
}

/// R1: a sense chain with no transfer map is refused by `qz check` by name, as by `qz build`.
#[test]
fn check_refuses_a_chain_with_no_map_by_name_as_build_does() {
    let ws = regen_only("regen_nomap_check", |t| {
        t.lines()
            .filter(|l| !l.trim_start().starts_with("vref:"))
            .collect::<Vec<_>>()
            .join("\n")
    });
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains("sense_chain.v_bus.map"), "{out}");
}

/// A variant of `examples/apogee_fc` (N14-L476, N14-L477): the `flight` task keeps a `bool` that is
/// set once `ticks` has counted past a threshold and a fix was read, written with `and` or with
/// `or`. Each checks and builds like the shipped example; `and` mixed with `or` is the existing
/// `R10205`, and a form still outside the subset (`hyst`) stays refused by name (exit 3).
#[test]
fn an_apogee_fc_variant_with_and_or_builds_and_mixing_or_hyst_stay_refused() {
    let edit = |ws: &Path, tail: &str| {
        edit_source(
            ws,
            "firmware/apogee.qz",
            "    static ticks: u16 = 0;",
            "    static ticks: u16 = 0;\n    static live: bool = false;",
        );
        edit_source(
            ws,
            "firmware/apogee.qz",
            "    ticks = (ticks + 1).to(u16, .sat);",
            &format!("    ticks = (ticks + 1).to(u16, .sat);\n    {tail}"),
        );
    };
    for (name, op) in [("apogee_and", "and"), ("apogee_or", "or")] {
        let ws = stress_copy_as("apogee_fc", name);
        edit(&ws, &format!("live = ticks > 100 {op} live;"));
        let (code, out) = qz_check(&ws);
        assert_eq!(code, Some(0), "{op}: {out}");
        let (code, out) = qz_build(&ws);
        assert_eq!(code, Some(0), "{op}: {out}");
        assert!(
            out.contains("build: 0 error, 0 report; exit 0"),
            "{op}: {out}"
        );
        clear_dir(&ws);
    }
    let ws = stress_copy_as("apogee_fc", "apogee_mixed");
    edit(&ws, "live = live and live or live;");
    let (code, out) = qz_check(&ws);
    assert!(code != Some(0) && out.contains("R10205"), "{code:?}\n{out}");
    clear_dir(&ws);
    let ws = stress_copy_as("apogee_fc", "apogee_hyst");
    edit(&ws, "live = live;");
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    static live: bool = false;",
        "    static live: bool = false;\n    static m: bool hyst(on: 1 < 2, off: 1 > 2) = false;",
    );
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains("hyst"), "{out}");
    clear_dir(&ws);
}

/// A variant of `examples/apogee_fc` (N14-L480): the `flight` task names an integer `const`, a
/// `fixed` `const` and a `bool` `const` as operands. It checks and builds like the shipped example;
/// a `const` with a unit (`5ms`) stays refused by name (exit 3 is not asked: it is a user finding).
#[test]
fn an_apogee_fc_variant_with_scalar_consts_builds() {
    let ws = stress_copy_as("apogee_fc", "apogee_const");
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "task flight(f: Latest<Fix>) {",
        "const lim: u16 = 100;\nconst arm_on: bool = true;\nconst half: fixed<i16, frac: 8> = (1 / 2).to(fixed<i16, frac: 8>, .round);\n\ntask flight(f: Latest<Fix>) {",
    );
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    static ticks: u16 = 0;",
        "    static ticks: u16 = 0;\n    static live: bool = false;\n    static mark: u16 = 0;\n    static w: fixed<i16, frac: 8> = 0.0;",
    );
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    ticks = (ticks + 1).to(u16, .sat);",
        "    ticks = (ticks + 1).to(u16, .sat);\n    live = ticks > lim and arm_on;\n    mark = lim;\n    w = half;",
    );
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("build: 0 error, 0 report; exit 0"), "{out}");
    clear_dir(&ws);
}

/// A `const` with a unit is no scalar operand: the task body refuses it, not silently reads it.
#[test]
fn an_apogee_fc_variant_with_a_unit_const_operand_is_refused() {
    let ws = stress_copy_as("apogee_fc", "apogee_unit_const");
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "task flight(f: Latest<Fix>) {",
        "const lim: u16 = 100;\nconst span_t: time = 5ms;\n\ntask flight(f: Latest<Fix>) {",
    );
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    ticks = (ticks + 1).to(u16, .sat);",
        "    ticks = (ticks + 1).to(u16, .sat);\n    ticks = span_t;",
    );
    let (code, out) = qz_check(&ws);
    assert_ne!(code, Some(0), "{out}");
    assert!(out.contains("span_t"), "{out}");
    clear_dir(&ws);
}

/// A `u32` task `state` and `let` (split 1 of the `u32` work, N14-L484): declared, initialised past
/// `i32::MAX` and copied. Nothing is computed on it yet.
#[test]
fn an_apogee_fc_variant_with_u32_state_copies_and_builds() {
    let ws = stress_copy_as("apogee_fc", "apogee_u32");
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    static ticks: u16 = 0;",
        "    static ticks: u16 = 0;\n    static big: u32 = 4_000_000_000;\n    static seen: u32 = 0;",
    );
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    ticks = (ticks + 1).to(u16, .sat);",
        "    ticks = (ticks + 1).to(u16, .sat);\n    let m: u32 = big;\n    seen = m;",
    );
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    // 4_000_000_000 is 0xEE6B2800: the initialised word of `big`, little endian
    let image =
        std::fs::read(ws.join("derived/quartzite/firmware/@default.elf")).expect("the image");
    assert!(
        image.windows(4).any(|w| w == [0x00, 0x28, 0x6b, 0xee]),
        "the word of `big` is not in the image"
    );
    clear_dir(&ws);
}

/// A conversion of a `u32`, `-`, and a compare it cannot make, are refused by name.
#[test]
fn a_u32_in_a_compare_arithmetic_or_conversion_is_refused_by_name() {
    for (tag, stmt) in [
        ("cmp_neg", "    live = big > -1;"),
        ("cmp_i32", "    let n: i32 = 0;\n    live = big > n;"),
        ("neg", "    seen = -big;"),
        ("conv", "    ticks = big.to(u16, .sat);"),
        ("lit", "    live = ticks > 5_000_000_000;"),
    ] {
        let ws = stress_copy_as("apogee_fc", &format!("apogee_u32_{tag}"));
        edit_source(
            &ws,
            "firmware/apogee.qz",
            "    static ticks: u16 = 0;",
            "    static ticks: u16 = 0;\n    static big: u32 = 4_000_000_000;\n    static seen: u32 = 0;\n    static live: bool = false;",
        );
        edit_source(
            &ws,
            "firmware/apogee.qz",
            "    ticks = (ticks + 1).to(u16, .sat);",
            &format!("    ticks = (ticks + 1).to(u16, .sat);\n{stmt}"),
        );
        let (code, out) = qz_check(&ws);
        assert_eq!(code, Some(3), "{tag}: {out}");
        assert!(out.contains("not built"), "{tag}: {out}");
        assert!(
            out.contains("u32") || tag == "lit" || tag.starts_with("cmp"),
            "{tag}: {out}"
        );
        clear_dir(&ws);
    }
}

/// A compare of `u32` values is unsigned (N14-L485): states, a `let` and literals past `i32::MAX`.
#[test]
fn an_apogee_fc_variant_with_u32_compares_builds() {
    let ws = stress_copy_as("apogee_fc", "apogee_u32_cmp");
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    static ticks: u16 = 0;",
        "    static ticks: u16 = 0;\n    static big: u32 = 4_000_000_000;\n    static seen: u32 = 0;\n    static live: bool = false;",
    );
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    ticks = (ticks + 1).to(u16, .sat);",
        "    ticks = (ticks + 1).to(u16, .sat);\n    let m: u32 = big;\n    live = big > seen and m >= 3_000_000_000 and ticks < big and seen != 5;",
    );
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    clear_dir(&ws);
}

/// `u32` is read for a task `state` and `let` only: `shared`, `fixed` and a unit still refuse it.
#[test]
fn u32_outside_a_task_state_and_let_stays_refused() {
    for (tag, decl) in [
        ("fixed", "    static big: fixed<u32, frac: 4> = 0.0;"),
        ("pct", "    static big: pct<u32> = 0;"),
    ] {
        let ws = stress_copy_as("apogee_fc", &format!("apogee_u32o_{tag}"));
        edit_source(
            &ws,
            "firmware/apogee.qz",
            "    static ticks: u16 = 0;",
            &format!("    static ticks: u16 = 0;\n{decl}"),
        );
        let (code, out) = qz_check(&ws);
        assert_ne!(code, Some(0), "{tag}: {out}");
        clear_dir(&ws);
    }
}

/// A sum or product whose exact interval fits `u32` is built and stored (N14-L486); one beyond
/// `i32` and `u32` stays refused by name.
#[test]
fn an_apogee_fc_variant_with_an_exact_u32_product_builds() {
    let ws = stress_copy_as("apogee_fc", "apogee_u32_mul");
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    static ticks: u16 = 0;",
        "    static ticks: u16 = 0;\n    static area: u32 = 0;\n    static hot: bool = false;",
    );
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    ticks = (ticks + 1).to(u16, .sat);",
        "    ticks = (ticks + 1).to(u16, .sat);\n    area = ticks * ticks;\n    hot = ticks * ticks > 4_000_000_000;",
    );
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    clear_dir(&ws);
}

/// A result outside both `i32` and `u32` is refused by name: no 64-bit intermediate.
#[test]
fn a_u32_result_beyond_32_bits_is_refused_by_name() {
    for (tag, stmt) in [
        ("sum", "    seen = big + big;"),
        ("mul", "    seen = big * 2;"),
        ("sub", "    seen = big - 1;"),
        ("wide", "    seen = ticks * big;"),
    ] {
        let ws = stress_copy_as("apogee_fc", &format!("apogee_u32w_{tag}"));
        edit_source(
            &ws,
            "firmware/apogee.qz",
            "    static ticks: u16 = 0;",
            "    static ticks: u16 = 0;\n    static big: u32 = 4_000_000_000;\n    static seen: u32 = 0;",
        );
        edit_source(
            &ws,
            "firmware/apogee.qz",
            "    ticks = (ticks + 1).to(u16, .sat);",
            &format!("    ticks = (ticks + 1).to(u16, .sat);\n{stmt}"),
        );
        let (code, out) = qz_check(&ws);
        assert_eq!(code, Some(3), "{tag}: {out}");
        assert!(out.contains("not built"), "{tag}: {out}");
        clear_dir(&ws);
    }
}

/// `.to(u32|i32, .sat|.wrap)` between the two 32-bit words builds (N14-L487).
#[test]
fn an_apogee_fc_variant_with_u32_i32_conversions_builds() {
    let ws = stress_copy_as("apogee_fc", "apogee_u32_conv");
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    static ticks: u16 = 0;",
        "    static ticks: u16 = 0;\n    static big: u32 = 4_000_000_000;\n    static seen: u32 = 0;\n    static sgn: i32 = -7;\n    static back: i32 = 0;",
    );
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    ticks = (ticks + 1).to(u16, .sat);",
        "    ticks = (ticks + 1).to(u16, .sat);\n    seen = sgn.to(u32, .sat);\n    seen = sgn.to(u32, .wrap);\n    back = big.to(i32, .sat);\n    back = big.to(i32, .wrap);",
    );
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    clear_dir(&ws);
}

/// Every other conversion of a `u32` is refused by name, and a narrowing one needs a word.
#[test]
fn a_u32_conversion_beyond_the_two_words_is_refused() {
    for (tag, stmt, want) in [
        ("u16", "    ticks = big.to(u16, .sat);", 3),
        ("check", "    back = big.to(i32, .check);", 3),
        ("scale", "    back = big.to(fixed<i32, frac: -4>, .sat);", 3),
        ("nomode", "    back = big.to(i32);", 1),
    ] {
        let ws = stress_copy_as("apogee_fc", &format!("apogee_u32cv_{tag}"));
        edit_source(
            &ws,
            "firmware/apogee.qz",
            "    static ticks: u16 = 0;",
            "    static ticks: u16 = 0;\n    static big: u32 = 4_000_000_000;\n    static back: i32 = 0;",
        );
        edit_source(
            &ws,
            "firmware/apogee.qz",
            "    ticks = (ticks + 1).to(u16, .sat);",
            &format!("    ticks = (ticks + 1).to(u16, .sat);\n{stmt}"),
        );
        let (code, out) = qz_check(&ws);
        assert_eq!(code, Some(want), "{tag}: {out}");
        clear_dir(&ws);
    }
}

/// A `state` of `int<a..=b>` holds that interval, and `.to(int<a..=b>, .sat)` stores into it (N14-L488).
#[test]
fn an_apogee_fc_variant_with_an_int_range_state_builds() {
    let ws = stress_copy_as("apogee_fc", "apogee_intr");
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    static ticks: u16 = 0;",
        "    static ticks: u16 = 0;\n    static lvl: int<0..=9> = 3;\n    static off: int<-5..=5> = -2;",
    );
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    ticks = (ticks + 1).to(u16, .sat);",
        "    ticks = (ticks + 1).to(u16, .sat);\n    lvl = (lvl + 1).to(int<0..=9>, .sat);\n    off = lvl - 4;",
    );
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    clear_dir(&ws);
}

/// An `int<a..=b>` that is not whole literals in order, or past 32 bits, is refused by name, and a
/// value outside the interval needs a word.
#[test]
fn a_bad_int_range_is_refused() {
    for (tag, decl, stmt, want, text) in [
        ("init", "int<0..=9> = 12", "", 1, "R25001"),
        ("store", "int<0..=9> = 3", "lvl = ticks;", 1, "R25001"),
        ("empty", "int<5..=2> = 3", "", 3, "not built"),
        ("named", "int<0..=top> = 3", "", 3, "not built"),
        ("wide", "int<0..=5000000000> = 3", "", 3, "not built"),
    ] {
        let ws = stress_copy_as("apogee_fc", &format!("apogee_intb_{tag}"));
        edit_source(
            &ws,
            "firmware/apogee.qz",
            "    static ticks: u16 = 0;",
            &format!("    static ticks: u16 = 0;\n    static lvl: {decl};"),
        );
        edit_source(
            &ws,
            "firmware/apogee.qz",
            "    ticks = (ticks + 1).to(u16, .sat);",
            &format!("    ticks = (ticks + 1).to(u16, .sat);\n    {stmt}"),
        );
        let (code, out) = qz_check(&ws);
        let (_, built) = qz_build(&ws);
        assert_eq!(code, Some(want), "{tag}: {out}");
        assert!(
            format!("{out}{built}").contains(text),
            "{tag}: {out}{built}"
        );
        clear_dir(&ws);
    }
}

/// `+| -| +% -%` and their compound assignments on a state yield the left operand's type (N14-L489).
#[test]
fn an_apogee_fc_variant_with_saturating_and_wrapping_operators_builds() {
    let ws = stress_copy_as("apogee_fc", "apogee_satwrap");
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    static ticks: u16 = 0;",
        "    static ticks: u16 = 0;\n    static pos: u8 = 250;\n    static lap: u16 = 65535;\n    static low: i8 = -100;",
    );
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    ticks = (ticks + 1).to(u16, .sat);",
        "    ticks = (ticks + 1).to(u16, .sat);\n    pos = pos +| 10;\n    pos +|= 3;\n    lap = lap +% ticks;\n    lap +%= 1;\n    low -|= 100;\n    low = low -% 100;\n    pos = ticks.to(u8, .sat) -| pos;",
    );
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    clear_dir(&ws);
}

/// A literal left operand, a wrap into a non-machine width and a result past 32 bits are refused
/// by name.
#[test]
fn a_bad_saturating_or_wrapping_operator_is_refused() {
    for (tag, stmt) in [
        ("lit", "    lap = 5 +| lap;"),
        ("width", "    lvl +%= 1;"),
        ("wide", "    big +|= big;"),
        ("store", "    pos = lap +| 1;"),
    ] {
        let ws = stress_copy_as("apogee_fc", &format!("apogee_swb_{tag}"));
        edit_source(
            &ws,
            "firmware/apogee.qz",
            "    static ticks: u16 = 0;",
            "    static ticks: u16 = 0;\n    static pos: u8 = 250;\n    static lap: u16 = 0;\n    static lvl: int<0..=9> = 0;\n    static big: u32 = 0;",
        );
        edit_source(
            &ws,
            "firmware/apogee.qz",
            "    ticks = (ticks + 1).to(u16, .sat);",
            &format!("    ticks = (ticks + 1).to(u16, .sat);\n{stmt}"),
        );
        let (code, out) = qz_check(&ws);
        let (_, built) = qz_build(&ws);
        let all = format!("{out}{built}");
        if tag == "store" {
            assert_eq!(code, Some(1), "{tag}: {all}");
            assert!(all.contains("R25001"), "{tag}: {all}");
        } else {
            assert_eq!(code, Some(3), "{tag}: {all}");
            assert!(all.contains("not built"), "{tag}: {all}");
        }
        clear_dir(&ws);
    }
}

/// `*|` and `*|=` saturate the exact product into the type of the left operand (N14-L490).
#[test]
fn an_apogee_fc_variant_with_a_saturating_multiply_builds() {
    let ws = stress_copy_as("apogee_fc", "apogee_satmul");
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    static ticks: u16 = 0;",
        "    static ticks: u16 = 0;\n    static gain: u8 = 200;\n    static low: i8 = -100;",
    );
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    ticks = (ticks + 1).to(u16, .sat);",
        "    ticks = (ticks + 1).to(u16, .sat);\n    gain = gain *| 3;\n    gain *|= 2;\n    low = low *| 2 +| 1;",
    );
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    clear_dir(&ws);
}

/// A `*|` product past 63 bits is `Q25515` (exit 1); a product past 32 bits, a literal left operand
/// and the ungrammared `*%` are refused as not built (exit 3).
#[test]
fn a_bad_saturating_multiply_is_refused() {
    for (tag, stmt) in [
        ("lit", "    lap = 5 *| lap;"),
        ("narrow", "    lap = lap *| lap;"),
        ("wrap", "    lap = lap *% 2;"),
    ] {
        let ws = stress_copy_as("apogee_fc", &format!("apogee_smb_{tag}"));
        edit_source(
            &ws,
            "firmware/apogee.qz",
            "    static ticks: u16 = 0;",
            "    static ticks: u16 = 0;\n    static lap: u16 = 0;\n    static big: u32 = 0;",
        );
        edit_source(
            &ws,
            "firmware/apogee.qz",
            "    ticks = (ticks + 1).to(u16, .sat);",
            &format!("    ticks = (ticks + 1).to(u16, .sat);\n{stmt}"),
        );
        let (code, out) = qz_check(&ws);
        let (_, built) = qz_build(&ws);
        let all = format!("{out}{built}");
        assert_eq!(code, Some(3), "{tag}: {all}");
        assert!(all.contains("not built"), "{tag}: {all}");
        clear_dir(&ws);
    }
}

/// `big *|= big` on a `u32` state: the exact product has corners past 63 bits, which is
/// `Q25515 sat_product_past_63_bits`, not a not-built refusal (3.1 rule 8, card C3.10).
#[test]
fn a_saturating_product_past_63_bits_is_q25515() {
    let ws = stress_copy_as("apogee_fc", "apogee_smb_wide");
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    static ticks: u16 = 0;",
        "    static ticks: u16 = 0;\n    static big: u32 = 0;",
    );
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    ticks = (ticks + 1).to(u16, .sat);",
        "    ticks = (ticks + 1).to(u16, .sat);\n    big *|= big;",
    );
    let (code, out) = qz_check(&ws);
    let (_, built) = qz_build(&ws);
    let all = format!("{out}{built}");
    assert_eq!(code, Some(1), "{all}");
    assert!(all.contains("Q25515"), "{all}");
    assert!(!all.contains("not built"), "{all}");
    clear_dir(&ws);
}

/// A `pct<u16>` state is typed by the front (N14-L491) and lowered by the mid end as its mantissa,
/// 1/100 percent per count (N14-L492): the build succeeds, never a plain count and never refused.
#[test]
fn a_pct_u16_state_builds_as_its_decimal_mantissa() {
    let ws = stress_copy_as("apogee_fc", "apogee_pct_state");
    edit_source(
        &ws,
        "firmware/apogee.qz",
        "    static ticks: u16 = 0;",
        "    static ticks: u16 = 0;\n    static duty: pct<u16> = 37.5%;",
    );
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    clear_dir(&ws);
}

/// `examples/hello` (README): the serial take builds and nothing is sent, `qz check` and `qz build`
/// exit 0 with the image. The program as designed is kept in `gaps/hello.qz.gap` and `qz` does not
/// read it; nothing here claims a byte reaches the line.
#[test]
fn the_hello_example_takes_the_port_and_sends_nothing_as_its_readme_states() {
    let ws = stress_copy("hello");
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(0), "{out}");
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("baud 115200 asked, 115176 given (brr 1476), tx_queue 64 (not allocated: the transmit path is not built)"),
        "{out}"
    );
    assert!(out.contains("not a release input:"), "{out}");
    let elf = ws.join("derived/quartzite/hello/@default.elf");
    assert!(std::fs::metadata(&elf).expect("no image").len() > 0);
    clear_dir(&ws);
}

/// The first stops of the real hello program (README "What does not"): with the gap text laid in
/// place of the take and the task, `qz build` refuses by name at the tuple `let` and then, with
/// `split` removed, at the `Usart<Tx>` parameter. If either starts building, this test is the
/// prompt to update the README.
#[test]
fn the_hello_program_as_designed_stops_where_the_readme_says() {
    let ws = stress_copy_as("hello", "hello_gap");
    let src = ws.join("hello/hello.qz");
    let text = std::fs::read_to_string(&src).expect("the program");
    let (head, _) = text.split_once("task greet() { }").expect("the stub task");
    let real = "let (tx, rx) = uart.split();\ntask greet(out: Usart<Tx>) { out.print(\"hello, world\\n\"); }\nrun greet(tx) every 1s budget 200us;\n";
    let tail = text
        .split_once("run greet() every 1s budget 200us;\n")
        .expect("run")
        .1;
    std::fs::write(&src, format!("{head}{real}{tail}")).expect("write");
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains("qz: not built:"), "{out}");
    assert!(out.contains("`(` is not built by this toolchain"), "{out}");
    let text = std::fs::read_to_string(&src).expect("the program");
    let text = text
        .replace("let (tx, rx) = uart.split();\n", "")
        .replace("greet(tx)", "greet(uart)");
    std::fs::write(&src, text).expect("write");
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(3), "{out}");
    assert!(
        out.contains("`Usart` is not built by this toolchain: the parameter type `Usart<Tx>`"),
        "{out}"
    );
    assert!(!ws.join("derived/quartzite/hello/@default.elf").exists());
    clear_dir(&ws);
}

/// Every `.elf` under `dir`.
fn elves(dir: &Path, out: &mut Vec<PathBuf>) {
    for p in entries(dir) {
        if p.is_dir() {
            elves(&p, out);
        } else if p.extension().is_some_and(|x| x == "elf") {
            out.push(p);
        }
    }
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// Ticket C6 (`VET_AUDIT_RULINGS` L571): in a built Thumb image the NMI and `HardFault` vector words
/// (2 and 3) are never zero; each names code with the Thumb bit set. The vectors segment is the
/// first program header; the exec segments say where code is.
fn assert_fault_slots_trap(elf: &Path, what: &str) {
    let b = std::fs::read(elf).unwrap_or_else(|e| panic!("{what}: {e}"));
    let phoff = le32(&b, 28) as usize;
    let phnum = usize::from(u16::from_le_bytes([b[44], b[45]]));
    let seg = |k: usize| {
        let o = phoff + 32 * k;
        (
            le32(&b, o + 4),
            le32(&b, o + 8),
            le32(&b, o + 16),
            le32(&b, o + 24),
        )
    };
    let (off, _, filesz, _) = seg(0);
    assert!(
        filesz >= 16,
        "{what}: a vector table of at least four words"
    );
    let word = |w: usize| le32(&b, off as usize + 4 * w);
    for w in [2, 3] {
        let v = word(w);
        assert_ne!(v, 0, "{what}: vector word {w} is zero");
        assert_eq!(v & 1, 1, "{what}: vector word {w} lacks the Thumb bit");
        let pc = v & !1;
        let in_code = (0..phnum).any(|k| {
            let (_, addr, size, flags) = seg(k);
            flags & 1 == 1 && pc >= addr && pc < addr + size
        });
        assert!(
            in_code,
            "{what}: vector word {w} ({v:#x}) is not in an exec segment"
        );
    }
}

#[test]
fn every_example_image_binds_nmi_and_hardfault_to_a_trap_handler() {
    for name in ["apogee_fc", "bldc_esc", "blinky", "grow_node", "quad_fc"] {
        let ws = stress_copy_as(name, &format!("c6_{name}"));
        let (code, out) = qz_build(&ws);
        assert_eq!(code, Some(0), "{name}: {out}");
        let mut found = Vec::new();
        elves(&ws.join("derived"), &mut found);
        assert!(!found.is_empty(), "{name}: no image");
        for elf in &found {
            assert_fault_slots_trap(elf, name);
        }
        clear_dir(&ws);
    }
}

/// The `hello_blink` template: its small board forms a netlist, `qz check` and `qz build` accept the
/// firmware over it, exit 0. The ELF is written; nothing here runs the image (`qz test` executes no
/// pin, timer or interrupt behaviour yet).
#[test]
fn the_hello_blink_template_checks_and_builds() {
    let ws = scratch_dir("hello_blink");
    clear_dir(&ws);
    copy_dir(&examples().join("hello_blink"), &ws);
    clear_dir(&ws.join(".lithos"));
    let board = std::fs::read_to_string(ws.join("board/blink_board.cup")).expect("the board");
    let run = ws.join(".lithos/run/board/cuprite");
    std::fs::create_dir_all(&run).expect("mkdir");
    std::fs::write(
        run.join("blink_board@a.board_netlist.lart"),
        netlist_of(&ws, &board),
    )
    .expect("write");
    for verb in ["check", "build"] {
        let out = Command::new(env!("CARGO_BIN_EXE_qz"))
            .arg(verb)
            .current_dir(&ws)
            .output()
            .expect("qz runs");
        let all = [out.stdout, out.stderr].concat();
        let all = String::from_utf8_lossy(&all);
        assert_eq!(out.status.code(), Some(0), "{verb}: {all}");
        assert!(
            all.contains(&format!("{verb}: 0 error, 0 report; exit 0")),
            "{all}"
        );
    }
    assert!(
        ws.join("derived/quartzite/blink").is_dir(),
        "no build output"
    );
}

/// A first-program example workspace: `cup check` forms the netlist, `qz check` and `qz build`
/// exit 0 on the lines the README states, and the image is written.
fn first_program_example(name: &str, member: &str, check_line: &str) {
    let ws = stress_copy(name);
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("check: 0 error, 0 report; exit 0"), "{out}");
    assert!(out.contains(check_line), "`{check_line}` in {out}");
    let (code, out) = qz_build(&ws);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("build: 0 error, 0 report; exit 0"), "{out}");
    let elf = ws.join(format!("derived/quartzite/{member}/@default.elf"));
    let len = std::fs::metadata(&elf).expect("no image").len();
    assert!(len > 0, "an empty image");
    clear_dir(&ws);
}

/// `examples/adc_batt` (README): the sense chain is read, check and build exit 0.
#[test]
fn the_adc_batt_example_checks_and_builds_as_its_readme_states() {
    first_program_example(
        "adc_batt",
        "adc_batt",
        "sense batt_chain: adc1.ch(1) on u2.pa0",
    );
}

/// `examples/fade` (README): the pwm take and the eight commits, check and build exit 0.
#[test]
fn the_fade_example_checks_and_builds_as_its_readme_states() {
    first_program_example("fade", "fade", "pwm tim2: 1000 Hz edge");
}

/// `examples/button` (README): the program is a `.gap` file, so `qz` has no member to build.
#[test]
fn the_button_example_is_a_gap_and_qz_does_not_build_it() {
    let ws = stress_copy("button");
    assert!(!ws.join("button/button.qz").exists(), "a live button.qz");
    assert!(
        ws.join("button/gaps/button.qz.gap").exists(),
        "the gap file"
    );
    let (code, out) = qz_check(&ws);
    assert_eq!(code, Some(3), "{out}");
    assert!(
        out.contains("a workspace with no quartzite member"),
        "{out}"
    );
    clear_dir(&ws);
}
