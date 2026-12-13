# Toolchain corpus (`LIR@1`, `Obj@1`, link, `mc`, end to end)
Status: current

Up: [conformance](../../README.md). Home and case forms: quartzite 29.5.7 "Corpus home and case forms"
(decision N14-L407); contracts: lithos 14.4 IC-LIR and IC-OBJ; order of work: `docs/notes/test_plan_v0.md`
slice 1. The directory starts with `_`, so the conformance runner of lithos 11.11 never reads it as a
case: these are inputs of crate tests, read through the dev-only crate `quartzite-corpus`.

| Directory | Files | Read by |
| --- | --- | --- |
| `lir/accept/<name>.lir` | one canonical unit that needs no other unit | `quartzite-lir` tests/text.rs, tests/verify.rs |
| `lir/build/<name>/` | `units/*.lir`, `build.toml` | `quartzite-lir` tests/verify.rs |
| `lir/refuse/<LVn>_<slug>/` | `units/*.lir`, `build.toml`, `expect.toml` (`rule`, `unit`) | `quartzite-lir` tests/text.rs (LV10), tests/verify.rs |
| `interp/<name>/` | `units/*.lir`, `build.toml`, `case.toml`, `trace.txt` | `quartzite-lir` tests/interp.rs; `quartzite-rt` (`startup_*`) |
| `e2e/<name>/` | an `interp` case plus `regions.toml`; or, from source, `source.toml`, `case.toml`, `trace.txt` and no `units/`, `build.toml`, `regions.toml` (decision N14-Q243; `CaseKind::E2eSource`) | `qz` tests/build.rs; `quartzite-native`, `quartzite-emit` tests; `quartzite-corpus` tests/forms.rs |
| `link/<name>/` | `objs/*.obj.json`, `regions.toml`, `expect.toml` | `quartzite-link` tests/link.rs |
| `mc/<table>/vectors.tsv` | `words`, `row`, `operands`, `source`, tab separated; notes in [mc/thumb/README.md](mc/thumb/README.md) | `quartzite-mc` tests/thumb.rs |

File rules (29.5.7): `build.toml` holds `unit_order = [..]` and `foreign = [{ sym, params, result }]` (a
41.10a symbol has `space_bits` 32, decision N14-Q235); the startup unit is the unit named `startup`; an
operation that can trap ends `site #<n>`; a whole-build refuse case is named `<LVn>_build_<slug>`; a
unit file is `units/<unit name>.lir`; in `case.toml` every address and value is a hex string as in the
trace text; a `lir/refuse` case breaks exactly one rule. `case.toml` may state `waits = <n>` (LI8:
the first run ends `end idle` at its n-th `wait`) and `[[then]]` rows (LI9: entry runs by `entry` or
`vector`, `times`, `script`, `waits`, on the memory the earlier runs left); the trace file then holds
each entry run after `run @<entry>` (29.5.7, decisions N14-Q242, N14-Q243). A `.gitkeep` marks a directory whose cases are
still owed.

Present: `e2e/skeleton/`, the skeleton build of 29.5.7 copied byte for byte from the spec fences (the
comments of the `regions.toml` and `case.toml` fences dropped; `build.toml` written from the two units).
`interp/startup_copy_zero/` (a hand-written startup that copies `.data` and zeroes `.bss`, then calls a
`noreturn` `main` that stores the counter and the `bss` word through `mmio1`; `ram = "reset"`), its two
negatives `interp/startup_data_not_copied/` and `interp/startup_bss_not_zeroed/` (end
`fact_violated(ram_init)`), and `e2e/startup_copy_zero/` (the first plus the skeleton's `regions.toml`;
its `[map]` RAM addresses are the LK4 layout of that table, its code and `load` addresses are not
compared). `interp/end_trap_op/` pins the site of a trapping operation and `lir/refuse/LV13_build_symbol_defined_twice/`
the one name space (both decision N14-Q235; gaps and decisions:
[ROWS.md](../../../docs/spec_review/ST200V7/ROWS.md)). Traces derived by reading 29.5.1 (LI2, LI6) and 29.5.7; `e2e/blinky` (as `startup_unit`
prints it) is still owed. The files are read through `quartzite-corpus` (strict: unknown keys and
non-canonical hex fail); no `LIR@1` parser has read them yet.

Slice 2, contract amendments (ticket ~TSTX5R2, decisions N14-Q241 to N14-Q243, N14-L411):
`interp/end_idle/` (two scripted loads and two `wait`s, `waits = 2`, ends `end idle`),
`interp/then_counter/` and `e2e/then_counter/` (a `reset` run of a hand-written startup that zeroes `.bss`,
calls `main` and idles at `wait` with `waits = 1`; then three entry runs of `tick`, by `entry` in the
`interp` case and by vector slot 2 in the `e2e` case, each counting in a `.bss` word and storing the count
through `mmio1`: 1, 2, 3), `interp/startup_early/` (the startup unit `startup_unit` prints with `early`
named: the reset-cause read and clear run before crt0) and `interp/startup_early_reads_bss/` (an early
phase that reads `.bss` ends `fact_violated(ram_init)`). Traces derived by reading LI2, LI6, LI8, LI9 and
29.5.7; `e2e/then_counter` was then seen equal on the emulator.