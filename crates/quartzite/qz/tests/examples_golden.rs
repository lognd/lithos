//! A golden of the image bytes of the ten committed examples: each is built with the real `qz`
//! and the sha256 of the loadable bytes of every image it writes (lithos-conformance, image.rs)
//! is compared with `conformance/quartzite/_fixtures/examples_golden.txt`. A change to the front
//! readers that moves one byte of any image fails the case of that example; an example that does
//! not build is recorded as such and must keep not building.
//!
//! The golden is produced from the current build, never computed from the source: on a mismatch
//! the test writes the image lines it got to `examples_golden.candidate.txt` beside the `qz`
//! binary; copy it over the golden only when an example or the code generator changes an image on
//! purpose. The board netlist of an example is made by the `cup` binary built next to `qz`.
#![allow(clippy::doc_markdown)] // rule ids in prose

use std::path::{Path, PathBuf};
use std::process::Command;

use lithos_conformance::image::image_hash;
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

fn scratch_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    bin_dir().join(format!("qz_golden_{tag}_{}_{n}", std::process::id()))
}

/// The directory of the `qz` binary of this build; `cup` is built beside it.
fn bin_dir() -> PathBuf {
    Path::new(env!("CARGO_BIN_EXE_qz"))
        .parent()
        .expect("a directory")
        .to_path_buf()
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

fn clear_dir(dir: &Path) {
    if dir.exists() {
        std::fs::remove_dir_all(dir)
            .unwrap_or_else(|e| panic!("clear_dir: {}: {e}", dir.display()));
    }
}

/// `cup check` on the workspace: the netlist is written where `qz` reads it.
fn cup_check(ws: &Path) {
    let cup = bin_dir().join(format!("cup{}", std::env::consts::EXE_SUFFIX));
    assert!(
        cup.is_file(),
        "{}: build the workspace so `cup` exists beside `qz`",
        cup.display()
    );
    let out = Command::new(&cup)
        .arg("check")
        .current_dir(ws)
        .output()
        .expect("cup runs");
    assert_eq!(
        out.status.code(),
        Some(0),
        "cup check refused: {}",
        String::from_utf8_lossy(&[out.stdout, out.stderr].concat())
    );
}

fn stress_copy(name: &str) -> PathBuf {
    let ws = scratch_dir(name);
    clear_dir(&ws);
    copy_dir(&examples().join(name), &ws);
    clear_dir(&ws.join(".lithos"));
    cup_check(&ws);
    ws
}

fn golden_path() -> PathBuf {
    corpus::repo_root().join("conformance/quartzite/_fixtures/examples_golden.txt")
}

/// Every `@default.elf` under `derived/quartzite`, as `<member> sha256:<hex>` lines.
fn image_lines(ws: &Path) -> Vec<String> {
    let mut lines = Vec::new();
    let root = ws.join("derived/quartzite");
    if root.is_dir() {
        for member in entries(&root) {
            let elf = member.join("@default.elf");
            if elf.is_file() {
                let bytes = std::fs::read(&elf).expect("the image");
                let hash = image_hash(&bytes).unwrap_or_else(|e| panic!("{}: {e}", elf.display()));
                let name = member.file_name().expect("a name").to_string_lossy();
                lines.push(format!("{name} {hash}"));
            }
        }
    }
    lines.sort();
    lines
}

/// One example's golden lines: `<example> <member> sha256:<hex>` per image, or
/// `<example> no_image` when the build writes none.
fn example_lines(name: &str) -> Vec<String> {
    let ws = stress_copy(name);
    clear_dir(&ws.join("derived"));
    let out = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg("build")
        .current_dir(&ws)
        .output()
        .expect("qz runs");
    let images = image_lines(&ws);
    clear_dir(&ws);
    if images.is_empty() {
        return vec![format!("{name} no_image")];
    }
    assert_eq!(
        out.status.code(),
        Some(0),
        "{name}: {}",
        String::from_utf8_lossy(&[out.stdout, out.stderr].concat())
    );
    images.into_iter().map(|l| format!("{name} {l}")).collect()
}

#[test]
fn the_ten_examples_keep_their_image_bytes() {
    let mut names: Vec<String> = entries(&examples())
        .into_iter()
        .map(|p| {
            p.file_name()
                .expect("a name")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    assert_eq!(names.len(), 10, "the golden covers ten examples: {names:?}");
    let got: Vec<String> = names.iter().flat_map(|n| example_lines(n)).collect();
    let body = format!("{}\n", got.join("\n"));
    let want = std::fs::read_to_string(golden_path()).expect("the committed golden");
    let want: Vec<&str> = want
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .collect();
    let want = format!("{}\n", want.join("\n"));
    if body != want {
        let header = "# Golden image hashes of the ten examples: `<example> <member> sha256:<hex>`, the sha256 of the\n# loadable bytes of the image `qz build` writes, or `<example> no_image` when the build writes none.\n# Produced from the real build (test examples_golden), not computed from source.\n# Re-bless only when an example or the code generator changes an image on purpose.\n";
        let cand = bin_dir().join("examples_golden.candidate.txt");
        std::fs::write(&cand, format!("{header}{body}")).expect("write the candidate");
        panic!(
            "an example image moved; the lines got are in {}\nwant:\n{want}got:\n{body}",
            cand.display()
        );
    }
}
