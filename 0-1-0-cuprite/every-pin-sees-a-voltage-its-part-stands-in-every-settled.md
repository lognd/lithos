+++
id = "01MAP4ZCCG3R0JK09Y1BQSAKGB"
title = "Every pin sees a voltage its part stands, in every settled state of the supplies"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:13Z"
updated = "2026-12-25T08:27:13Z"
idempotency_key = "plan-1-0-U-054"
aliases = ["plan U-054"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/states.rs", "creates:crates/cuprite/cuprite-board/src/volts.rs"]
scope = ["conformance/cuprite/C50501*/**", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-board/src/states.rs", "crates/cuprite/cuprite-board/src/volts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z670VC56WTJNCEZSQQGG"

[[links]]
kind = "blocked-by"
target = "01MAP4ZAEXPKBKXQE2P690CFGY"

[[acceptance]]
text = "A 5 V pin on 12 V, a 6.3 V capacitor across 12 V, a 1.8 V core pin on 3.3 V and a gate at -26 V on a 20 V FET are C50501 with the state and both numbers; a pull-up to the supply of the receiver passes while that supply is off; the ten examples pass or name the missing fact; the report says once that rising and falling supplies are not claimed."
bound = false
+++

Part of: Voltages, currents and supplies of a board are computed exactly and compared with the limits of its parts.

Rules: 7.3 Rails, ratings; 7.4; 7.5 E5.

Red test: conformance/cuprite/C50501_pin_voltage__cap_rated.

Codes: C50501.

Rulings: U-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

The base case uses a 58 V supply event, which is 1.x: replace it by a steady one. Stubs about derating and events leave with their forms. The help text teaches to feed a dead chip through its pins (defect 98): drop it.
