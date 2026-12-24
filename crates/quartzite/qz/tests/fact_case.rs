//! The fact-refusal case `Q07011 fact_bool_spelling` (quartzite 16.1b, lithos 11.11): a case that
//! carries a minimal workspace on each side (`src/` beside `pkgs/`, a root `lithos.toml`), run by
//! the conformance runner with `qz` standing in for `lithos`, as the runner copies the whole side
//! to scratch and runs the verb in it.

use std::path::{Path, PathBuf};

use lithos_conformance::runner::{Outcome, ProcessInvoker, run_case};

const CASE: &str = "conformance/quartzite/Q07011_fact_bool_spelling";

fn case() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(CASE)
}

#[test]
fn each_side_of_the_fact_case_is_a_minimal_workspace() {
    for side in ["refuse", "accept"] {
        let dir = case().join(side);
        for rel in [
            "lithos.toml",
            "src/main.qz",
            "pkgs/lib.arm/lithos.toml",
            "pkgs/lib.st/lithos.toml",
            "pkgs/lib.st/stm32g474.qzf",
        ] {
            assert!(dir.join(rel).is_file(), "{side}/{rel} is missing");
        }
    }
}

#[test]
fn the_fact_case_runs_and_passes_under_qz_check() {
    let got = run_case(
        &case(),
        Path::new(env!("CARGO_BIN_EXE_qz")),
        &ProcessInvoker,
    );
    assert_eq!(got, Outcome::Pass, "{CASE}");
}
