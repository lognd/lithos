+++
id = "01MAP500ECZMEAV2ZP92RWPPHN"
title = "An open-drain net is held by a pull of this board in every state, or it is refused"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:34Z"
updated = "2026-12-25T08:27:34Z"
idempotency_key = "plan-1-0-U-033"
aliases = ["plan U-033"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/pull_path.rs", "crates/cuprite/cuprite-board/src/pull_limits.rs", "crates/cuprite/cuprite-board/src/pull_budget.rs", "crates/cuprite/cuprite-board/src/pull_rise.rs", "conformance/cuprite/C50302*/**", "conformance/cuprite/C50312*/**", "crates/cuprite/cuprite-board/tests/corpus.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1Y9W8JAYF0ZGZZ9V4CY"

[[links]]
kind = "blocked-by"
target = "01MAP4Z499VT0QEGC756GM5NWJ"

[[acceptance]]
text = "A resistor to a supply that is on, or a pull the part file states, counts; the far side of a connector does not; a missing `iol` or capacitance is an open row with one pull and with two alike; a pull to a supply that a mode switches off is refused; `nrst` of nine boards passes by its internal pull; the 16 stub cases of C50302 are full or deleted with their rule."
bound = false
+++

Part of: Every signal of a board has one driver and a defined level.

Rules: 7.3 Pulls; 7.5 E3.

Red test: conformance/cuprite/C50302_pull_path_count__resistor_to_rail_ok.

Codes: C50302.

Rulings: U-Q15 (docs/spec/quartzite/1.0/RULINGS.md).

C50312 goes with the waiver it guards. The message prints an edit that nobody tried (defect 145): print the fact. `pull(up)` of a processor pin counts from the moment the program runs, not before.
