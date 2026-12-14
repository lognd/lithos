//! The sealing step of the authored fixture carries, in the repository (ticket ~MVX70PM).
//!
//! An authored fixture carry is kept twice: `<name>.lart.draft`, the text a person writes with
//! `hash` and `self_hash` left as zero hashes, and `<name>.lart`, the sealed carry the cases read.
//! This test parses the draft, seals it and prints it, and asserts the result equals the sealed
//! file byte for byte. To reseal after editing a draft, run it with `LITHOS_RESEAL=1`: it then
//! writes the sealed file instead of comparing (a test-only tool; nothing ships it).

use regolith_carry::{Integrity, KindRegistry, PROFILE_V1, integrity, parse, print};
use regolith_hash::sha256;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// The authored carries sealed from a draft, as paths from the repository root.
const SEALED: &[&str] = &["conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart"];

fn seal(draft: &[u8]) -> Vec<u8> {
    let mut c = parse(draft, KindRegistry::builtin(), &[PROFILE_V1])
        .unwrap_or_else(|e| panic!("draft refused: {} {e:?}", e.code()));
    c.seal();
    print(&c)
}

#[test]
fn every_sealed_fixture_is_its_draft_sealed() {
    let root = repo_root();
    let reseal = std::env::var_os("LITHOS_RESEAL").is_some();
    for rel in SEALED {
        let sealed_path = root.join(rel);
        let draft_path = root.join(format!("{rel}.draft"));
        let draft = std::fs::read(&draft_path).expect("draft readable");
        let out = seal(&draft);
        if reseal {
            std::fs::write(&sealed_path, &out).expect("sealed file writable");
            continue;
        }
        let on_disk = std::fs::read(&sealed_path).expect("sealed file readable");
        assert!(
            out == on_disk,
            "{rel} is not its draft sealed; rerun with LITHOS_RESEAL=1 after a draft edit"
        );
        let c = parse(&on_disk, KindRegistry::builtin(), &[PROFILE_V1]).expect("sealed parses");
        assert_eq!(integrity(&c), Integrity::Intact, "{rel}");
    }
}

/// The two fixture hashes the `sensor_board` rev b carry states (its `---notes` say what they
/// hash) are the sha256 of the named files, so the carry is reproducible from the repository.
#[test]
fn the_sensor_board_fixture_hashes_are_the_files_it_names() {
    let root = repo_root();
    let draft = std::fs::read_to_string(
        root.join("conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart.draft"),
    )
    .expect("draft readable");
    for (field, file) in [
        ("h_phys: ", "examples/blinky/board/sensor_board.cup"),
        (
            "facet_hash: ",
            "conformance/cuprite/_fixtures/pkgs/lib.st/facets.cupp",
        ),
    ] {
        let bytes = std::fs::read(root.join(file)).expect("hashed file readable");
        let want = format!("{field}{}", sha256(&bytes).to_prefixed());
        assert!(draft.contains(&want), "{field}is not the sha256 of {file}");
    }
}
