# WP0 of slice 3: holes H1 to H12
Status: current
<!-- frob:waive DOC007 the entry is row N14-L418 of docs/spec/DECISIONS.md, a path and not a link (link_check keeps links inside docs/spec); docs/notes is outside the ticket scope -->

Up: [slice 3 plan](../../notes/slice3_plan.md) (section 6). Ticket ~HTW1NZ4. Rows: N14-Q263, N14-Q264, N14-L418 to
N14-L427 ([DECISIONS.md](../../spec/DECISIONS.md); row N14-L418 names this file). All twelve holes are decided under delegation; none is returned
as an owner question. The plan does not link here: `docs/notes/` is outside this scope.

## 1. What was read

In full: lithos 10.2; of lithos 10.1 the head (One writer, Publish), Conventions, Scheduling, `lock`, Exit codes and
machine output, The records protocol, First errors, Per-compiler surface, the M and P code table; lithos 2.4 (the id
and file table); 14.4 IC-IO and IC-MAGNETITE; quartzite 16.1 (layer table, One owner per fact) and the head of
16.1b; 20.0 rules 1 to 5; the `Q10003 runtime_key_missing` and `Q34401 runtime_entry_missing` rows of CODES.md, 4.11,
s32 and RENUMBER; the G474 fixture heads and `e2e/blinky/source.toml`; `quartzite-mid/src/graph/mod.rs`
(`missing_entries`), `quartzite-front/src/facts/build.rs` (file kinds, `duplicated`, `absent`); rows N14-Q262 and
N14-L417 of ticket ~X8K71R6, which landed while this ticket waited for its lease.
In part: lithos 11.3 (the `sim` build), 11.11 (test builds, case files), 1.5 (the `product` row), quartzite 20.4
(the entry bullets), 29.5.3 and 29.5.7 (annotation, text grammar, record encoding).
Not read: lithos 13, lithos 1.7, quartzite 27 beyond `probes:`, 10.1 Lock and lifecycle and Release record beyond
the selector lines, lithos 2.4.6 (cited by number only).

## 2. Holes

| # | Row | Decision | Where | Differs from the plan's proposal |
|---|---|---|---|---|
| H1 | N14-L418 | a `use` resolves at the 2.4 file path, `derived/` first, then `.lithos/run/<member>/`; absent in both: `R26003 subject_unresolved` at the `use` line; no `M00126 run_cache_absent_or_old` while no `lithos check` ships; names `run_cache_fresh`, `board_carry_authored` | 10.1 Per-compiler surface, M table | path is `derived/cuprite/sensor_board@b.board_netlist.lart` (2.4), not `derived/cuprite/<board>@<rev>/board_netlist.lart`; a missing carry is `R26003 subject_unresolved`, not `M00126 run_cache_absent_or_old` |
| H2 | N14-Q263 | fact packages are the `[dependencies]` packages with `quartzite` in `products`; files found by content; order: architecture file, its blocks, MCU facet, its blocks, each block once | quartzite 16.1b | no package name is fixed; the order is the plan's |
| H3 | N14-Q264 | `Q34401 runtime_entry_missing` at stage 3 is the one code; `Q10003 runtime_key_missing` has no trigger and stays registered until its retirement is applied | CODES.md, 4.11, s32 stage 1, RENUMBER, 10.1 First errors | -- |
| H4 | N14-L419 | `read_manifest(path, bytes)`, new `read_package(path, bytes)`; `path` is a label; positions of a missing key | 14.4 IC-MAGNETITE, 10.1 Spans | the reader takes the path; the caller does not stamp `span.file` |
| H5 | N14-L420 | `tests/*.qz` is in the member source set for `check` and `build`; test-level items add no image byte | 10.2 Member source set | -- |
| H6 | N14-L421 | `M00104 argument_unresolved`, class 1, `span: null` | 10.1 Global flags, M table | as proposed |
| H7 | N14-L422 | `<variant>.lir`, `<variant>.annotation.json`; stem `@default` | 10.1 Per-compiler surface | -- |
| H8 | N14-L423 | stderr only; summary object unchanged | 10.1 Outcomes without a code | as proposed |
| H9 | N14-L424 | `M00125 manifest_incomplete`, `span: null`, file `lithos.toml`, key `[workspace]` | 10.1 Global flags, M table | as proposed |
| H10 | N14-L425 | `build=none`; no pin comparison; `toolchain_pin` named; `--release` is `M00113 toolchain_mismatch` | 10.1 Global flags | adds the `--release` refusal |
| H11 | N14-L426 | stderr `<binary>: tool defect: <text>`, place first; JSON: the summary only, `exit: 3` | 10.1 Outcomes without a code | place is `<file>:<line>:<col>: ` on the same line (the `Display` of N14-L417), not a `-->` line |
| H12 | N14-L427 | class 2, stderr `<binary>: io: <path>: <host text>` | 10.1 Outcomes without a code | as proposed |

## 3. What the rows ask of the packages

| Package | Consequence |
|---|---|
| WP-X | the board carry is committed at `examples/blinky/derived/cuprite/sensor_board@b.board_netlist.lart`. The fourteen fact files go in path packages whose `[package] products` holds `quartzite`; any split works. Suggested: `lib.st` (the `.qzf` and the eleven ST block files) and `lib.arm` (`cortex_m4.qzp`, `scb.qzp`, `nvic.qzp`), which also tests the lookup across two packages |
| WP-S | IC-MAGNETITE is edited in 14.4 by this ticket (`path` parameter, `read_package`); the stub follows it. `Package` and the other record types of the plan's section 5 are not in 14.4 yet |
| WP-W | `select` builds the fact list by N14-Q263 and raises `Q07003 fact_duplicated_across_layers` and `Q07009 hardware_absent` itself for a duplicate or absent file. It collects `tests/blink_toggles.qz` as a source (N14-L420); `build_program` refuses a second source today, so either the front reads a file of test-level items and names `test_items` as not checked, or the build stays exit 3 on the example. This is the largest open piece of the slice and belongs to WP-S or WP-Q3, not to a spec row |
| WP-A | row 108: `M00104 argument_unresolved`. Row 113: the text of N14-L426. Row 114: the list of N14-L423 with the added names `run_cache_fresh` (already in the plan's 3.5), `board_carry_authored`, `toolchain_pin` |
| WP-G | row 88 keeps `Q34401 runtime_entry_missing`; nothing moves |
| plan 3.3 | E10 as written raises nothing: `idle` has a default (4.11, former `Q10003 runtime_key_missing` template) and `missing_entries` checks `tick`, `dispatch`, `budget_timer` and `cache` only. Edit E10 to "delete the `tick:` entry". E14 is `R26003 subject_unresolved` at the `use` line of `blinky.qz`, cleared by restoring the file. E1's line is 1 (N14-L419), E2's is the `members` line |

## 4. Defects seen and not fixed here

- A part facet does not name its architecture, so N14-Q263 allows one architecture file per workspace. Lifting it
  needs a fact entry (a schema row), a fixture edit and a compiler change; stated as a cost in 16.1b.
- 4.11 said `dispatch` defaults from the architecture layer; `missing_entries` raises `Q34401 runtime_entry_missing`
  for an empty `dispatch:` under a `run` line. Not resolved: which is right depends on `runtime_default` and the
  spread, which this ticket did not read.
- `lithos init` ignores `derived/**/*.bin` and `*.elf` but not `.map`, `.hex`, `.lir` or `.annotation.json`, so a
  build leaves untracked files under `derived/`. Not edited.
- `conformance/quartzite/Q10003_runtime_key_missing/` is still an active stub case; the retirement (row to the
  retired table, case to `archive/`) is not applied, as for the N14-L358 folds.
- quartzite 16.1 says a hand-written netlist "exports no `board_netlist`, so no program reads it", while cuprite
  7.12 lets an authored stand-in be read until `cup` exists. N14-L418 follows 7.12 and names the stand-in in the
  not-checked list.

## 5. Not verified

- No code was written and no test row was run. `cargo test -p regolith-diag` passes on the edited CODES.md (the
  registry is generated from it); no other crate was built.
- `tools/gates.py docs/spec --conformance conformance`: `codes_lint`, `codes_index`, `link_check`, `ascii_check`,
  `keywords_check` rc=0; `conformance_lint` rc=1 with the same summary as on main before the edits
  (`differential_required_missing` 7, `missing` 5, `unregistered_code` 1). The strict grammar gate was not run (no
  fence was added or changed).
- That `Q07003 fact_duplicated_across_layers` and `Q07009 hardware_absent` render with the arguments `select` will
  have; that the concatenated `.lir` file splits at `lir 1` lines was read off the 29.5.7 grammar, not parsed.
- That no gate or card depends on the former text of the `Q10003 runtime_key_missing` rows beyond the gates above.
- The handoff gate scripts (`_work/`) were not run.
