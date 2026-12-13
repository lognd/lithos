# Ticket ~XH6SC52: quartzite corpus gap 2 and gap 3 defects, gap 1 remainder

Status: current

The decision row is N14-Q169 ([DECISIONS.md](../../spec/DECISIONS.md#nov14-quartzite-decisions-n14-q)). CODES tier changes: `Q08104 lock_level_invalid` and `Q08105 lock_step_missing` move from v0 to v0.5. Sources: the corpus defect files [gap 1](../../../conformance/quartzite/DEFECTS_gap1.md), [gap 2](../../../conformance/quartzite/DEFECTS_gap2.md) and [gap 3](../../../conformance/quartzite/DEFECTS_gap3.md). No case was rewritten here; the corpus tickets un-stub the cases.

| Item | Outcome |
|---|---|
| gap3 1 `Q51008 reg_reserved_encoding` | fixed: the card now writes `umsel: 0b10` (17.3) |
| gap3 2 `Q37214 decision_during_settle_missing` | fixed: the message names `imu (bno055)` (12.6 B12.11) |
| gap3 3 tier of a case | fixed: the stanza key `tier` sets `[<product>] version` (11.11). Follow-up: `tools/conformance_lint.py` still reports `tier` in a full case as `stub_only_key` (tools owner). |
| gap3 4 `Q45904` vs `Q25901` | fixed: a re-read is `Q45904 dispatch_second_read` only (6.2) |
| gap3 5 DMA enabled mask | open: no take spells which of HT, TC and TE are enabled, which is a 6.x/22.2 language choice |
| gap3 6 `alive_on_error` without `on_error` | fixed: the two clauses are independent and each code fires on its own missing clause (20.1) |
| gap3 7 witness field names | open: the s32 stage tables need witness columns, which is a 32 owner design |
| gap3 8 `Q84420` inject name | no change needed: 11.11 already lists `unledgered_register_write` and `unledgered_ram_cell`, one case per fault (`Q84420_runtime_ledger_escape__<fault>`) |
| gap1 D4 carries fixtures | open: needs a printed `.lart` body, a producer and an accepted report (27.6) |
| gap1 D5 release workspace | open: needs a printed minimal `--release` workspace (26, 27.2, 28) |
| gap1 D6 `.locked`, `provision` | fixed by tier: both codes move to v0.5 with the provisioning tool (Q23). The grammar comes with that tier. |
| gap1 D7, D9 retired spellings | fixed: recognition rules and examples in the stage 1 table |
| gap1 D8 `ts` unit, const `tf` | open: a 34.1 unit choice (`s/Sa` vs `s`) |
| gap1 D16 non-chain sensor | fixed: `esc_a_io` gains `aux_in` on `adc2` with no chain |
| gap1 D18 `rot3` error loop | open: needs a numerics-owned example (14) |
| gap2 D1 `Q25810` source | fixed: the only source is a generic instantiation (15.5) |
| gap2 D2 local modules | open: modules, `pub`, `pub use` and variant gating are undefined; this is a language design item (16.1) |
| gap2 D3 `Q25813` predicate | fixed: a bare set name after `!` must resolve (23.1) |
| gap2 D4 `Q34123 error_dropped_on_return` | open: the predicate contradicts accepted programs, and choosing which side moves is a policy choice |
| gap2 D5 two codes, one path | fixed for loop vs spins (21.3). The hold pair and the `await` cond pair were already ordered by the 21.1 total precedence (Q34015 before Q34111; Q34214 before Q34218). Errors outrank a lint (`Q29901 lint_decided_compare`). |
| gap2 D6 wait-liveness | partly: the 21.1 total precedence already orders the C1 group. Cards per code are still needed. |
| gap2 D7 B21.6 card | fixed: the card uses the timed form |
| gap2 D8 `sections([..])` element form | open: how a v0 pole or zero is spelled is a 34.3 design item |
| gap2 D9 fixture gaps | partly: `esc_a_io` (N14-Q167) adds a bus of each kind. Regions, sleep table and DMA streams are still unprinted. |
| gap2 D10 systems and model preludes | open: needs a prelude per profile (37, 41) and a model prelude (40, 34.5) |
