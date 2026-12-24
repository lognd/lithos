# `R26344 waiver_ceiling_exceeded` -- unsafe_block_waivers_one

Status: current; red until the ledger join counts `unsafe` records (stub: no fixture program yet).

- Rule: An `unsafe` site lowers to a record with slug `unsafe`, one per outermost `unsafe { }` block or per construct counted as `unsafe` outside one, nothing inside a block adding a second; it only counts against a waiver ceiling, and past the ceiling it is `R26344 waiver_ceiling_exceeded` (4.6 Dates and reasons, Grade and count; decision N14-L699).
- Workspace sketch: refuse: the program with one `unsafe { }` block and one ordinary counted waiver under `waivers: 1` (2 counted exceptions); accept: the `unsafe` block alone under `waivers: 1`.
- Expected: the refuse run emits `R26344 waiver_ceiling_exceeded` (2 against 1); the accept run emits none: the `unsafe` record is counted and fits the ceiling.
- Fix: drop the ordinary waiver or raise the ceiling.
