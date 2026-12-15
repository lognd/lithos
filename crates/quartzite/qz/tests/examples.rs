//! The committed example projects keep the template layout (lithos 14.5.2, decision N14-L435):
//! one workspace manifest, one manifest per vendored package and none per member; each states in
//! its README what `qz` does with it.

use std::path::{Path, PathBuf};
use std::process::Command;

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

/// The facet and fact files of `bldc_esc` are the cuprite fixture packages, byte for byte.
#[test]
fn the_esc_packages_equal_the_conformance_fixtures() {
    let fixtures = corpus::repo_root().join("conformance/cuprite/_fixtures/pkgs");
    for pkg in entries(&examples().join("bldc_esc/pkgs")) {
        let name = pkg.file_name().expect("a name");
        for f in entries(&pkg) {
            if f.ends_with("lithos.toml") {
                continue;
            }
            let other = fixtures.join(name).join(f.file_name().expect("a name"));
            assert_eq!(
                std::fs::read(&f).expect("readable"),
                std::fs::read(&other).unwrap_or_else(|e| panic!("{}: {e}", other.display())),
                "{}",
                f.display()
            );
        }
    }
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
fn board_lines(path: PathBuf) -> Vec<String> {
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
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
        board_lines(examples().join("blinky/board/sensor_board.cup")),
        board_lines(spec)
    );
}
