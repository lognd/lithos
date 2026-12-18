# `R26344 waiver_ceiling_exceeded` -- unsafe_block_waivers_zero

Status: current; red until the ledger join counts `unsafe` records (stub: no fixture program yet).

- Rule: An `unsafe` site lowers to a record with slug `unsafe`, one per outermost `unsafe { }` block or per construct counted as `unsafe` outside one, nothing inside a block adding a second; it only counts against a waiver ceiling, and past the ceiling it is `R26344 waiver_ceiling_exceeded` (4.6 Dates and reasons, Grade and count; decision N14-L699).
- Workspace sketch: a quartzite program with one outermost `unsafe { }` block (quartzite 27.4) under `policy { ..std.policy, waivers: 0 }`.
- Expected: refused `R26344 waiver_ceiling_exceeded`: 1 counted exception (`unsafe`) against `waivers: 0`.
- Fix: raise the ceiling in a reviewed policy edit (accept: `waivers: 1`), or remove the `unsafe` block.
