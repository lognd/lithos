# WP0 of slice 2: holes O1 to O8 and the sections the planner skipped
Status: current

Up: [slice 2 plan](../../notes/slice2_plan.md). Ticket ~HPVA0FK. Rows: N14-Q244 to N14-Q252, N14-L412, N14-L413
([DECISIONS.md](../../spec/DECISIONS.md)).

## 1. What was read

In full: quartzite 16.1, 16.1a, 16.2, 17, 18, 20.1, 20.4, 27.5, First programs, G.0 to G.0c, cuprite 7.3b; 29.1
to 29.3 and of 29.5 the unit, operation, side table, verifier and interpreter parts, 29.5.5 and the from-source
case of 29.5.7; 20.0 (baseline image, services, Rule T, the state table); 24.2; the first third of 21.4; the
netlist carry of cuprite 7.12 and the listing of 7.19; lithos 14.2.2, 14.4.1, 14.4.2, IC-OBJ, IC-TIR.
Not read in full: quartzite 21.1 and 21.3 (118 KB), 21.2, 21.5, 27.1 to 27.4, 27.6. Blinky has no lock, no
`shared`, no sleep mode, and the slice builds no RTA and no budget report, so what those sections ask of it is
named in the unchecked list and not implemented. A rule in them that changes what the image must hold, and that
is not in section 3 below, is a risk this ticket did not close.

## 2. Holes

| # | Row | Decision | Where |
|---|---|---|---|
| O1 | N14-Q244 | fact files add no head word; records `vectors`, `reset_cause`, `runtime_default`, `image`, `caches`, `pins`, `clock_solved`; a block file is `block: NAME;` with `register`, `sequence`, `search` rows | quartzite 16.1b |
| O2 | N14-Q245 | the architecture file: `arch:` and one entry per 16.1 fact; `entry_return`, `level`, `idle`, core `vectors`, `scb` | quartzite 16.1b |
| O3 | N14-Q246 | the G474 fixture set, stated once; home `conformance/quartzite/_fixtures/g4/` | quartzite 16.1b |
| O4 | N14-Q247 | the `---values` fields of `BoardNetlist@1` a program reads | cuprite 7.12 |
| O5 | N14-Q248 | no Thumb shape for the four intrinsics; a construct that needs one is `MidDefect::Unsupported` | quartzite 29.5.5 |
| O6 | N14-Q249 | units `startup`, `rt.boot`, `rt.expiry`, `rt.tick`, `rt.dispatch.<k>`, `ctx.<name>`, `rt.panic`; symbol rule | quartzite 29.5.5 |
| O7 | N14-Q250 | a total order of the generated startup's accesses | quartzite 29.5.5 |
| O8 | N14-Q251 | `R10214 spelling_retired`, a stage 1 error in a front end without editions | lithos 3.A |

## 3. What the skipped sections ask of Blinky

| Section | Finding | Disposition |
|---|---|---|
| 20.4 | the monitor arms a budget plus a cover `N_i * (hi - lo + 2q) + lo + q`; every handler entry saves the count and arms its own; the arm and stop are one masked step; the expiry vector sits above every handler level | reduced form, names `monitor_cover`, `monitor_nesting` (N14-Q252). The masked step needs N14-Q248's missing shapes |
| 20.4 | `runtime_default { .. }` in the `.qzf` is the record `board.runtime` spreads (N14-Q187 already named it) | form printed in 16.1b |
| 20.4, 20.0 | levels of G.0c: expiry, tick, dispatch, so three level fields are written and the part needs `priority_bits` | `level` and `priority_bits` facts (N14-Q245) |
| 20.4 | `cache:` is required on a part with a cache and startup turns the listed caches on in S2 | `caches` entry with its `on` sequence; order in N14-Q250 |
| 20.4 | `fpu:` names startup's coprocessor-access setup, required on an FPU core whatever the program computes | not emitted; name `fpu_setup` |
| 20.0 | floor items: the unbound-vector trap, the stack guard (one MPU region on a part with `mpu_regions`), the panic region | trap and guard not emitted: `unbound_vector_trap`, `stack_guard`; the panic unit is `rt.panic` |
| 20.0 | `Q84420 runtime_ledger_escape`, the stage 8 self-check | not run: `ledger_escape`; row 99 checks the trace against `Built.taken` only |
| 20.0 S2 | the vector base is written in S2, after crt0 | first step of `@rt.boot.entry` |
| 21.4 | the kick is a step of the tick row, on every `d / T_tick`-th entry, and only when every live leaf's last report is younger than its alive bound; the bound is `max(d, T + J + R)` | emitted; `R` needs the RTA, so the bound is `max(d, T + D)`: `alive_bounds` |
| 21.4 | `T_hw` is derived from the prescaler, the reload and the watchdog clock band, with `Q33108 kick_period_unreachable` | reload by a stated rule, no proof: `kick_window`; the band is the `lsi` row of `clock_solved` |
| 21.4 | under `start: software` nothing kicks before the root starts the watchdog at the end of startup | `start:` fact; S1 holds no re-arm for this part |
| 20.1 | `task.deadline: period` gives the deadline; a budget is required; a task that cannot fail needs no `on .error` | `Run.deadline_s`; nothing else for Blinky |
| 16.2 | on a part whose GPIO reset mode is analog, a board `unused <part>: analog;` line costs no startup step | `gpio_reset_mode` fact; Blinky's pin init is `led` alone |
| 16.2 | the cause is latched only where a context reads it; Blinky binds and never reads | no latch: S1 is the read and the clear |
| 17.1 | access kinds `w1s`, `w0c` are in the prose but not in `registry/facts.tsv`, so the grammar gate refuses such a row | two rows added (N14-L413) |
| 17.1 | a write whose effect a later step depends on needs the register's `effect after` action (`dsb; isb` after an interrupt-controller mask write) | not emitted: `effect_latency`; `dsb`, `isb` have no shape (N14-Q248) |
| 18 | a startup wait is a profile `sequence` with `await .. within d` | loop bound `ceil(d * f)` (N14-Q250) |
| 27.5 | `std.policy` is printed (14 entries); `waivers: 1` is a ceiling, and Blinky has one waiver | `Policy` holds the entries and the count |
| 27.6 | carries and fact packages are pinned in `lithos.lock` | `build_program` reads no lock: `lock_pins` |

## 4. Defects seen and not fixed here

- `examples/bldc_esc/firmware/esc.qz`, `prelude.qz` and the lithos cases `T50405_fidelity_requirement_unmet`,
  `T50407_b2b_mismatch` that copy them still hold retired spellings (the 18 `owner_edit_pending:nov14-r1` failures
  of the grammar gate's corpus line). Outside this ticket's scope.
- Quartzite 16.1 prints `cache <name> { .. }`, `clock <ident> { .. }` and `pin PD0 { .. }` as fact forms; the
  keyword registry has no such heads, so those spellings do not parse. 16.1b gives the record forms; the inline
  forms of 16.1 were left as they are.
- `registry/facts.tsv` holds 9 fact words against the "about 120" of quartzite 2.4. Nine access kinds of 17.1
  are still missing.
- The Blinky of First programs writes `led: Output`; G.0c writes `Output<PA5>`. The slice subset reads `Output`.
- `0xFFFF_FFF9` as the Thumb `entry_return` value is still UNVERIFIED against the Arm manual.

## 5. Not verified

- The stubs were checked with `cargo check`, `cargo clippy -D warnings` and `cargo doc` on the four crates; each
  has a `tests/freeze.rs` that binds every public function to its frozen type (7 tests, green). No test calls a
  stub (every body is `todo!()`), so no invariant of IC-QZ is tested yet.
- The three `qzp` fences of 16.1b pass the strict grammar gate. The `.lart` text of cuprite 7.12 was not parsed
  by `regolith-carry` (its leaf rules were read: a dotted name is a token).
- No fixture file was written: the fact files, the carry and the from-source cases are WP-D's.
- That twenty names is the whole unchecked list (see section 1).
- The handoff gate scripts (`_work/`) were not run.
