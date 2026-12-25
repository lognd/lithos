+++
id = "01MA4SFMAM4V2HMM9R9G6VA0ZH"
title = "pin C51002 bus_rise_time_slow without a require (cuprite-board pull_rise)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-18T14:39:17Z"
updated = "2026-12-25T06:44:42Z"
labels = ["creates:crates/cuprite/cuprite-board/tests/pull_rise.rs"]
scope = ["crates/cuprite/cuprite-board/src/pull_rise.rs", "crates/cuprite/cuprite-board/tests/pull_rise.rs", "conformance/cuprite/C51002_bus_rise_time_slow__*/**"]

[[acceptance]]
text = "a net whose members state a bus limit (member facet i2c.<bus>.rise_time_max) is checked for rise time with no require line written; the held, over, parallel-pull, no-limit-named and missing-parasitic outcomes are each pinned by a conformance case and a test; no existing outcome changes."
bound = true
+++
