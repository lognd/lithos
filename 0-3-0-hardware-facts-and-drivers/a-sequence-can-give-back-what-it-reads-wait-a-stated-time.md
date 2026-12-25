+++
id = "01MAP5WT4P7ZB3QDPFNHJSJTPE"
title = "A sequence can give back what it reads, wait a stated time, and keep two writes close together"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:17Z"
updated = "2026-12-25T08:43:17Z"
idempotency_key = "plan-1-0-H-018"
aliases = ["plan H-018"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/facts/**", "crates/quartzite/quartzite-mid/src/rt/mmio.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WF1BF1EYZC2P8SPC12QV"

[[links]]
kind = "blocked-by"
target = "01MAP5WSH1BJE9M6QYJWEG7THW"

[[acceptance]]
text = "`sequence take_byte(u) -> u8 { return u.RDR.RDR; }` gives the value of one load; `wait 20us` lasts at least that long at the fastest clock; the steps in `window 4cycles { .. }` reach the back end as one group with its window; the start report adds the times of all waits and limits of a sequence."
bound = false
+++

Part of: A fact file has one form for each fact, says where it comes from, and is checked before a driver reads it.

Rules: 16.1b; 18; B-Q10.

Red test: quartzite-mid::runtime::a_window_reaches_the_back_end_as_one_group.

Rulings: H-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

A step is a write, a change of the same register or `await .. within ..` today. The AVR watchdog and EEPROM need the window, each receive register the result. ~WRK92HC (B-057) makes the code and counts the cycles (Q92001).
