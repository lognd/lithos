//! IC-IO `Writer::write_artifact` (lithos 10.1 One writer and Outcomes without a code; decisions
//! N14-L427, N14-L428; U-D3): rows 51, 104, 105 of the slice 3 plan section 7. Every test
//! writes under its own scratch workspace in `CARGO_TARGET_TMPDIR`.

use std::fs;
use std::path::{Path, PathBuf};

use lithos_io::{IoError, Writer};
use regolith_hash::sha256;

const IMAGE: &str = "derived/quartzite/blinky/@default.bin";

/// A fresh, empty scratch workspace root.
fn fresh(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("lithos_io")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

/// Every file under `dir`, workspace-relative with `/`, sorted.
fn files(root: &Path) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                let rel = p.strip_prefix(root).unwrap();
                let parts: Vec<String> = rel
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect();
                out.push(parts.join("/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

// Row 51 (IC-IO; 10.1 One writer): temp beside the target, then rename; the parents under `derived/`
// are made; no temp file is left; a second write replaces the bytes whole.
#[test]
fn one_writer_atomic_rename() {
    let root = fresh("one_writer_atomic_rename");
    let w = Writer::new(&root);
    let first = b"first image bytes".as_slice();
    let b = w.write_artifact(Path::new(IMAGE), first).expect("written");
    assert_eq!(b.sha256, sha256(first));
    assert_eq!(b.bytes, first.len() as u64);
    assert_eq!(fs::read(root.join(IMAGE)).unwrap(), first);
    assert_eq!(files(&root), [IMAGE], "no temp file left beside it");

    let second = b"a second, longer image that replaces the first".as_slice();
    let b = w
        .write_artifact(Path::new(IMAGE), second)
        .expect("rewritten");
    assert_eq!(b.sha256, sha256(second));
    assert_eq!(b.bytes, second.len() as u64);
    assert_eq!(fs::read(root.join(IMAGE)).unwrap(), second);

    let shorter = b"x".as_slice();
    w.write_artifact(Path::new(IMAGE), shorter)
        .expect("rewritten");
    assert_eq!(
        fs::read(root.join(IMAGE)).unwrap(),
        shorter,
        "no tail of the longer file"
    );

    // An empty output is a file too.
    let lir = "derived/quartzite/blinky/@default.lir";
    let b = w.write_artifact(Path::new(lir), b"").expect("written");
    assert_eq!((b.sha256, b.bytes), (sha256(b""), 0));
    assert_eq!(files(&root), [IMAGE, lir]);
}

// Row 104 (IC-IO: `derived/` only; `Refused` is a caller defect and writes nothing).
#[test]
fn write_artifact_refuses_a_path_outside_derived() {
    let root = fresh("write_artifact_refuses_a_path_outside_derived");
    let w = Writer::new(&root);
    let abs = root.join("derived").join("abs.bin");
    let asked: Vec<&Path> = vec![
        Path::new("out.bin"),
        Path::new("src/blinky.qz"),
        Path::new("lithos.toml"),
        Path::new("derivedx/a.bin"),
        Path::new("derived"),
        Path::new("derived/"),
        Path::new("../derived/a.bin"),
        Path::new("derived/../a.bin"),
        Path::new("derived/quartzite/../../a.bin"),
        Path::new("./a.bin"),
        Path::new(""),
        abs.as_path(),
    ];
    for rel in asked {
        match w.write_artifact(rel, b"bytes") {
            Err(IoError::Refused { rel: r, why }) => {
                assert!(!why.is_empty(), "{}: says why", rel.display());
                assert!(!r.contains('\\'), "{}: `/` separators: {r}", rel.display());
            }
            other => panic!("{}: expected Refused, got {other:?}", rel.display()),
        }
    }
    assert!(
        files(&root).is_empty(),
        "nothing written: {:?}",
        files(&root)
    );
    assert!(!root.join("derived").exists(), "no directory made");
    assert!(
        !root.parent().unwrap().join("a.bin").exists(),
        "nothing above the root"
    );
}

// Row 105 (10.1 Outcomes without a code (2), N14-L427; U-D3): a write the host refuses is
// `IoError::Host` naming the workspace-relative path, and the earlier file at the path is left whole.
#[test]
fn a_failed_write_leaves_the_earlier_file_whole() {
    let root = fresh("a_failed_write_leaves_the_earlier_file_whole");
    let w = Writer::new(&root);
    let earlier = b"the earlier image".as_slice();
    w.write_artifact(Path::new(IMAGE), earlier)
        .expect("written");

    // (a) A file where a directory belongs.
    let under = format!("{IMAGE}/inner.bin");
    match w.write_artifact(Path::new(&under), b"never") {
        Err(IoError::Host { path, text }) => {
            assert_eq!(path, under);
            assert!(!text.is_empty());
        }
        other => panic!("expected Host, got {other:?}"),
    }
    assert_eq!(fs::read(root.join(IMAGE)).unwrap(), earlier);

    // (b) A directory where the file belongs: the target is not replaced, the directory stays.
    let dir_target = "derived/quartzite/blinky/@default.elf";
    fs::create_dir_all(root.join(dir_target).join("held")).unwrap();
    fs::write(root.join(dir_target).join("held").join("f"), b"kept").unwrap();
    match w.write_artifact(Path::new(dir_target), b"never") {
        Err(IoError::Host { path, .. }) => assert_eq!(path, dir_target),
        other => panic!("expected Host, got {other:?}"),
    }
    assert_eq!(
        fs::read(root.join(dir_target).join("held").join("f")).unwrap(),
        b"kept"
    );

    // (c) The host will not replace the earlier file: on Windows a read-only target, on Unix a
    // read-only directory. The earlier bytes stay whole and no temp file is left.
    let target = root.join(IMAGE);
    let dir = target.parent().unwrap().to_path_buf();
    let mut ro = fs::metadata(&target).unwrap().permissions();
    ro.set_readonly(true);
    fs::set_permissions(&target, ro).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
    }
    let before = files(&root);
    let got = w.write_artifact(Path::new(IMAGE), b"a new image that must not land");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let mut rw = fs::metadata(&target).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    rw.set_readonly(false);
    fs::set_permissions(&target, rw).unwrap();
    match got {
        Err(IoError::Host { path, text }) => {
            assert_eq!(path, IMAGE);
            assert!(!text.is_empty());
        }
        other => panic!("expected Host, got {other:?}"),
    }
    assert_eq!(
        fs::read(&target).unwrap(),
        earlier,
        "the earlier file is whole"
    );
    assert_eq!(files(&root), before, "no temp file left");
    let _ = dir;
}

/// Decision N14-L429 (finding R7 of ~04Y1TJR): a set whose last write fails replaces no file:
/// the earlier files keep their bytes, a file that did not exist is not created, and no
/// temporary is left.
#[test]
fn a_set_whose_last_write_fails_replaces_no_file() {
    let root = fresh("set_fails");
    let w = Writer::new(&root);
    let (a, b, c) = (
        "derived/q/p/@default.elf",
        "derived/q/p/@default.lir",
        "derived/q/p/@default.annotation.json",
    );
    w.write_artifact(Path::new(a), b"old elf").unwrap();
    fs::create_dir_all(root.join(c)).unwrap();
    let before = files(&root);
    let set: [(&Path, &[u8]); 3] = [
        (Path::new(a), b"new elf"),
        (Path::new(b), b"new lir"),
        (Path::new(c), b"new ann"),
    ];
    match w.write_artifacts(&set) {
        Err(IoError::Host { path, .. }) => assert_eq!(path, c),
        other => panic!("want Host at {c}, got {other:?}"),
    }
    assert_eq!(fs::read(root.join(a)).unwrap(), b"old elf");
    assert_eq!(files(&root), before, "a file was added or left");

    fs::remove_dir(root.join(c)).unwrap();
    let refs = w.write_artifacts(&set).unwrap();
    assert_eq!(refs.len(), 3);
    assert_eq!(fs::read(root.join(c)).unwrap(), b"new ann");
    assert_eq!(fs::read(root.join(a)).unwrap(), b"new elf");
    assert_eq!(files(&root).len(), 3, "{:?}", files(&root));
}

#[test]
fn the_run_cache_writer_writes_under_the_run_cache_only() {
    let root = std::env::temp_dir().join(format!("lithos-io-run-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let w = lithos_io::Writer::new(&root);
    let rel = ".lithos/run/board/cuprite/a@b.board_netlist.lart";
    w.write_run_cache(std::path::Path::new(rel), b"x")
        .expect("written");
    assert_eq!(std::fs::read(root.join(rel)).expect("read"), b"x");
    for bad in [
        "derived/a",
        ".lithos/run",
        ".lithos/other/a",
        ".lithos/run/../a",
    ] {
        let r = w.write_run_cache(std::path::Path::new(bad), b"x");
        assert!(
            matches!(r, Err(lithos_io::IoError::Refused { .. })),
            "{bad}"
        );
    }
}
