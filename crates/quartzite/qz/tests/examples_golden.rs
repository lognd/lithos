//! A golden of the image bytes of the ten committed examples: each is built with the real `qz`
//! and the sha256 of the loadable bytes of every image it writes (lithos-conformance, image.rs)
//! is compared with `conformance/quartzite/_fixtures/examples_golden.txt`. A change to the front
//! readers that moves one byte of any image fails the case of that example; an example that does
//! not build is recorded as such and must keep not building.
//!
//! The golden is produced from the current build, never computed from the source: run the test
//! with `QZ_BLESS_EXAMPLES=1` to rewrite the file, and re-bless only when an example or the code
//! generator changes an image on purpose.
#![allow(clippy::doc_markdown)] // rule ids in prose

use std::path::{Path, PathBuf};
use std::process::Command;

use cuprite_board::compile_board;
use cuprite_front::Source;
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
    let ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    std::env::temp_dir().join(format!("qz_sc_{tag}_{}_{ns}_{n}", std::process::id()))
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
    for stale in ["derived"] {
        clear_dir(&ws.join(stale));
    }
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
    if std::env::var_os("QZ_BLESS_EXAMPLES").is_some() {
        let header = "# Golden image hashes of the ten examples: `<example> <member> sha256:<hex>`, the sha256 of the\n# loadable bytes of the image `qz build` writes, or `<example> no_image` when the build writes none.\n# Produced from the real build (test examples_golden, QZ_BLESS_EXAMPLES=1), not computed from source.\n# Re-bless only when an example or the code generator changes an image on purpose.\n";
        std::fs::write(golden_path(), format!("{header}{body}")).expect("write the golden");
        return;
    }
    let want = std::fs::read_to_string(golden_path()).expect("the committed golden");
    let want: String = want
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| format!("{l}\n"))
        .collect();
    assert_eq!(
        body, want,
        "an example image moved; see the header of this test"
    );
}
