+++
id = "01MAP55Q253YGY68BSGY3Q89VK"
title = "Every form of a later version is refused by its name, with the version"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:41Z"
updated = "2026-12-25T08:30:41Z"
idempotency_key = "plan-1-0-U-116"
aliases = ["plan U-116"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/src/generic.rs", "conformance/cuprite/C10001_construct_outside_tier/**", "crates/cuprite/cuprite-board/tests/corpus.rs", "docs/using_cup.md"]

[[links]]
kind = "blocked-by"
target = "01MANV4GJR8ZMT5SF3X5Z8FR21"

[[links]]
kind = "blocked-by"
target = "01MANV4MFW4XT1JJ2392NCXJAX"

[[acceptance]]
text = "`pcb_intent`, `system`, `harness`, `bus`, `series`, `axis`, `stackup`, `sequence`, `bringup`, `supply_event`, `select`, `any_of`, `Supply` and the require kinds `progress`, `drive_limit`, `part_temp` and `heartbeat` are C10001 at the word with exit 1, not `not built` with exit 3; the list stands once in the source and once in the documents."
bound = false
+++

Part of: A run of cup says everything it found, everything it could not decide, and why.

Rules: 7.21.

Red test: conformance/cuprite/C10001_construct_outside_tier.

Codes: C10001.

Rulings: U-Q12 (docs/spec/quartzite/1.0/RULINGS.md).

About 35 `not_built` places in board.rs, netlist.rs and generic.rs: each becomes C10001, a refusal of a wrong spelling, or is built. R5 changes the same files: after it.
