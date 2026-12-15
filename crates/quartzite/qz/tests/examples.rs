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

/// Every `lithos.toml` under `dir`, relative to `root`, with `/` separators.
fn manifests(root: &Path, dir: &Path, out: &mut Vec<String>) {
    for p in entries(dir) {
        if p.is_dir() {
            manifests(root, &p, out);
        } else if p.ends_with("lithos.toml") {
            let rel = p.strip_prefix(root).expect("under root");
            out.push(rel.to_string_lossy().replace('\\', "/"));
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
        let mut want = vec!["lithos.toml".to_owned()];
        for pkg in entries(&project.join("pkgs")) {
            let name = pkg.file_name().expect("a name").to_string_lossy();
            want.push(format!("pkgs/{name}/lithos.toml"));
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

/// With the netlist formed from its board, `qz check` finds the MCU and its facts: the board
/// states the boot record and `lib.arm` is in `[dependencies]`. What it stops at is a construct
/// this toolchain has not built.
#[test]
fn the_esc_firmware_is_bound_to_the_netlist_of_its_board() {
    let ws = std::env::temp_dir().join(format!("qz_esc_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&ws);
    copy_dir(&examples().join("bldc_esc"), &ws);
    let _ = std::fs::remove_dir_all(ws.join(".lithos"));
    let read =
        |rel: &str| std::fs::read_to_string(ws.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    let texts: Vec<(String, String)> = entries(&ws.join("pkgs"))
        .iter()
        .map(|p| {
            p.file_name()
                .expect("a name")
                .to_string_lossy()
                .into_owned()
        })
        .filter(|n| ws.join("pkgs").join(n).join("facets.cupp").is_file())
        .map(|n| (n.clone(), read(&format!("pkgs/{n}/facets.cupp"))))
        .collect();
    let packages: Vec<(&str, Source<'_>)> = texts
        .iter()
        .map(|(n, text)| (n.as_str(), Source { path: n, text }))
        .collect();
    let board = read("board/esc_a.cup");
    let source = Source {
        path: "board/esc_a.cup",
        text: &board,
    };
    let c = compile_board(source, &packages).expect("the board compiles");
    let netlist = regolith_carry::print(&c.carry);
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
    assert_eq!(out.status.code(), Some(3), "{all}");
    assert!(all.contains("not built"), "{all}");
    // The front reads both files, takes the timer, its channels and the triggered converter, and
    // stops at the first take it does not build: the continuous converter (slice 3 wave W5).
    let line = 1 + read("firmware/esc.qz")
        .lines()
        .position(|l| l.contains("board.adc2.take("))
        .expect("a take");
    assert!(all.contains(&format!("firmware/esc.qz:{line}:")), "{all}");
    assert!(all.contains("`board.adc2.take(..)`"), "{all}");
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
