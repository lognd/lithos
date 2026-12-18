# `R26344 waiver_ceiling_exceeded` -- nested_unsafe_counts_once

Status: current; red until the ledger join counts `unsafe` records (stub: no fixture program yet).

- Rule: An `unsafe` site lowers to a record with slug `unsafe`, one per outermost `unsafe { }` block or per construct counted as `unsafe` outside one, nothing inside a block adding a second; it only counts against a waiver ceiling, and past the ceiling it is `R26344 waiver_ceiling_exceeded` (4.6 Dates and reasons, Grade and count; decision N14-L699).
- Workspace sketch: refuse: two separate outermost `unsafe { }` blocks under `waivers: 1`; accept: one outermost `unsafe { }` block holding a nested `unsafe { }` block and a construct counted as `unsafe`, under `waivers: 1`.
- Expected: the refuse run emits `R26344 waiver_ceiling_exceeded` (2 against 1); the accept run emits none: nothing inside an outermost block adds a second record.
- Fix: merge the blocks into one outermost block, or raise the ceiling.
