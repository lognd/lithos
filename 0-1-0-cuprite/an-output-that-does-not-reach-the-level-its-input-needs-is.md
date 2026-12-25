+++
id = "01MAP502PCBR8FJECJDNYHG4EJ"
title = "An output that does not reach the level its input needs is refused"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:36Z"
updated = "2026-12-25T08:27:36Z"
idempotency_key = "plan-1-0-U-035"
aliases = ["plan U-035"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/levels.rs"]
scope = ["conformance/cuprite/C50801*/**", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-board/src/levels.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1Y9W8JAYF0ZGZZ9V4CY"

[[links]]
kind = "blocked-by"
target = "01MAP4ZCN3ADRMH0ANM13FQV9Z"

[[acceptance]]
text = "A 1.8 V output (`voh_min` 1.35 V) into an input with `vih_min` 2.0 V is C50801 and names both pins and both numbers; an output that carries more than the current its level is stated for is an open row; a net held by pulls has the level of the solver; the five cases of C50801 are full and run."
bound = false
+++

Part of: Every signal of a board has one driver and a defined level.

Rules: 7.5 E8.

Red test: conformance/cuprite/C50801_logic_level.

Codes: C50801.

Rulings: U-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

C51004 is retired: this comparison covers it. Data sheets write levels as a share of the supply (`0.7 * vdd`): see U-Q6 for the form. The case __series_fet uses conduct.rs.
