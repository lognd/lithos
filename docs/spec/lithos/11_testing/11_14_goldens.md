Up: [11. Testing](README.md) | Prev: [11.13 Simulator harness and licence isolation](11_13_harness_and_licence.md) | Next: [11.15 CI gates, fuzzing and mutation](11_15_ci_gates.md)

# 11.14 Golden-file policy

Status: current

Two kinds of golden exist and never mix: design goldens, which a `test` compares a trace against, and corpus goldens, which the conformance and parity suites compare a toolchain's output against (decision U-D29).

## Design goldens

- **What it is.** A design golden is a locked derived `Trace@1` carry under `derived/` (CANON K21): samples inline when the body is at most 64 KiB, else a store blob `{sha256, bytes, uri}`. Its id is the CANON K1 trace id `<requesting subject>.trace.<test>.<level>.<backend>.<cap>`, so it is keyed per (level, backend) by construction; it is compared only at run index 0 of the test's seed (decision Q280).
- **Lock line.** A `sim` or `twin` golden is pinned by one `carry <Trace@1 id> sha256:<hash>` line (the CANON K21 form) in the `[locked]` section of `lithos.lock`; the id carries no `#` key (CANON K1). The line records the hash only; who accepted it is the author of the commit that changed the line (decision Q284 for goldens).
- **Request and staleness.** Its request is the test's `TestResult@2` request slice: the design and image hashes the test reads, the world hash, the seed and the backend. A design change therefore lists the golden under `lithos derive --stale`, and `lithos test` reports a stale golden apart from a failure (decision Q283).
- **Acceptance.** The first `lithos test --accept <test.expect>` captures and locks a golden after printing the trace; later ones relock after printing the semantic diff; nothing else changes a `sim` or `twin` golden (decision Q253).
- **Bench goldens.** A golden captured at bench is a sealed `measured` carry, never locked; `--accept` re-seals it under the accepting operator's key with `--by` and `--because`, writing a custody record (decision Q253).
- **References, not closures.** A golden is a reference (CANON K20): a later change of its engine's lock entry makes the comparison print `report`, never an error, and a golden never closes a residual, never backs a `retire` row and never counts toward a mutation verdict (decision Q281).
- **Compare modes.** `bitexact` for fixed-point and integer observables; `ulp(n)` for non-recurrent `f32` observables; `within(<term>)` for recurrent ones, against the term's authored band (CANON K19); an analog observable with no mode compares within its `.wc` band or the written `within tol`.
- **Listing.** `lithos show --goldens` lists every golden with level, backend, lock or seal line and, for a bench golden, its acceptor (decision Q285).

## Corpus goldens

- The expected outputs of the conformance suite (`expect.toml`, `expect_report.txt`, `expect_<verb>.json`), of the parity suites (recorded oracle output) and of the numeric profile corpus are plain files in the repository, never carries and never locked.
- They are compared with the dated fields masked (`as_of`, `vcs_revision`, `lock_hash`, wall times); every other byte counts. No other mask exists (a host name never enters an output byte, lithos 10.1, Determinism rule, so it needs none). A corpus golden holds no per-platform value, so one file serves both gated hosts and every implementation: the objects of a record stream have no hash field of their own (lithos 10.1, Machine output), and no case is written whose golden line would print an `engine_hash`, a toolchain build hash, an `[engines]` line, or an image hash (`H_img`, `H_rel`, as the witness of `R26311 release_image_mismatch` prints both); a code whose witness is such a hash is cased at the record level (`expect.toml` code, span and message substrings) with no text or stream golden (CANON K20: such a value differs between hosts and between implementations by construction; decision N14-L99).
- A runner never rewrites a corpus golden. `tools/conformance_lint.py --regen <case>` writes a candidate beside each golden it would change, named `<golden file name>.candidate` (`expect_report.txt.candidate`), and prints the unified diff from the golden to the candidate; a candidate file is never committed; a person reviews it and commits the change, and the commit message names the code, edition or oracle bump that justifies it.
- The conformance corpus of edition n still passes on toolchain n+1 unless the code table of the new edition names the change (decision U-D34). Corpus lint for closed-form goldens (decision N14-L632): a numeric golden derived by hand carries `source`, `closed_form` and `status: candidate|agreed`; a `candidate` row is never a gate, an `agreed` row has a second derivation.
