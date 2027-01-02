+++
id = "01MAP505RWTRQAKXFHF9JZ926E"
title = "Two pins that claim one peripheral signal are refused"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:39Z"
updated = "2027-01-02T06:29:40Z"
idempotency_key = "plan-1-0-U-020"
aliases = ["plan U-020"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/netlist.rs", "conformance/cuprite/C52202_af_conflict/**", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-board/tests/af_conflict.rs", "crates/cuprite/cuprite-board/src/af_conflict.rs", "crates/cuprite/cuprite-board/src/lib.rs", "crates/cuprite/cuprite-front/src/board.rs"]

[[acceptance]]
text = "`pb9 as i2c1.sda` on one net and `pb7 as i2c1.sda` on another is C52202 at the second and names both pins; one pin bound to two functions is refused; a strap pin that also carries a programmed boot fact is refused; the ten examples pass."
bound = true
+++

Part of: cup reads every number of a part file and of a board that one of its rules needs.

Rules: 7.3 af; 7.5 facet rules.

Red test: conformance/cuprite/C52202_af_conflict.

Codes: C52202.

`place` (netlist.rs:286) sees every `as` for C52201: keep a map from signal to pin there.
