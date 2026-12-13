# Slice 3 close-out: what is fixed and what is left (~RKT54G3)

Status: current

Findings of `docs/spec_review/04Y1TJR/findings.md` and the close-out list. Tests:
`crates/quartzite/qz/tests/wp_r_findings.rs`, section `slice 3 close-out`. Decision N14-Q266.

## Fixed here (red first)

- `fpu:` missing on a core with an FPU: `Q34401 runtime_entry_missing` naming `fpu` (20.4).
  The baseline case source gains `fpu: save_in_isr(false)`.
- Empty program: `Q07216 decision_startup_identity_missing` at 1:1 with the `use` line in a note,
  not a "not built" refusal.
- `panic:` with a `budget_timer:`, a `run` line and no supervision root: plain refusal (N14-L429)
  from `check` and `build`; the panic path resets only by the watchdog.
- `startup d` window: not checked (`Q34308 wdt_startup_exceeds_window` not run); listed by name
  as `startup_time` on every build (29.5.5). Test pins it; it was green before the change.
- W1: a missing member manifest names the absent file and prints the skeleton and product names.
- W4: a character outside the lexical table is named by code point (`U+000D`, CR not followed by LF;
  BOM).
- R8 (edition half): `edition` other than `"0.1"` is `M00113 toolchain_mismatch`, exit class 5.
- O2: `--format`, `--workspace`, `--version` written twice are `M00104`; `--format=json` says
  `write --format json`.
- O3: `--workspace` at no directory: the note says it does not exist, before any ancestor is searched. An existing `--workspace` directory still
  falls back to its ancestors (10.1 reads "in the `--workspace` directory"); not changed here.
- O4: `Q88001 placement_no_region` from the region table spans the `runtime` block.

## Left open (not cheap, or by design)

- W2: `M00104` and other rows print the whole disjunctive registry template, not the case. Needs a
  per-case message selection in `regolith-diag` rendering, or per-case template rows.
- W3: 26 meaning cells of `docs/spec/CODES.md` are cut at about 200 characters (`M00125`,
  `M00117`, `M00113`, `R20201`, `R26004` and others); the Rust registry reads them, so messages end
  mid-word. Fix: regenerate those cells from the 4.11 registry rows (a spec edit with its own
  decision row and `tools/codes_lint.py` run).
- R8 (version half): `[toolchain] lithos = "7.0.0"` is not compared; a dev binary makes no pin
  comparison and lists `toolchain_pin` (N14-L425).
- O1: a tool defect or not-built refusal is on stderr only; the JSON stream has the summary with
  `exit: 3` and no record of why. By design (N14-L423, N14-L426: no code, no object); a summary
  field would need a decision.
- O4 (rest): `Q88003 region_capacity_exceeded` from the link (`quartzite-link/src/layout.rs`) still
  has no span; the link has no source positions.
- O5: a 4-byte stack builds; `stack_bound` is on the not-checked list.
- `Q34404 runtime_fpu_on_core_without_fpu` is not run (N14-Q266).
- `--format=json` on a failed parse still renders text (the format is not known yet).
