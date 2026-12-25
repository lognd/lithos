+++
id = "01MAP502Z38QWZXM5WNR2H0TG3"
title = "A pin that is fed while its part has no supply takes no more current than the part stands"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:36Z"
updated = "2026-12-25T08:27:36Z"
idempotency_key = "plan-1-0-U-055"
aliases = ["plan U-055"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/volts.rs", "creates:crates/cuprite/cuprite-board/tests/volts.rs"]
scope = ["conformance/cuprite/C50501*/**", "crates/cuprite/cuprite-board/src/volts.rs", "crates/cuprite/cuprite-board/tests/volts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZCCG3R0JK09Y1BQSAKGB"

[[acceptance]]
text = "On adc_batt the divider feeds pa0 from the battery while v3v3 is off: 4.25 uA, inside the 5 uA of the part file, passes; with 100 kohm instead of 1 Mohm it is 42.5 uA and C50501; a 5 V output into a processor without supply is refused; the current that arrives in the dead supply is inside its `leak_allowed` line or an open row."
bound = false
+++

Part of: Voltages, currents and supplies of a board are computed exactly and compared with the limits of its parts.

Rules: 7.3 leak_allowed; 7.10.

Red test: cuprite-board::volts::the_battery_divider_feeds_a_dead_pin_with_less_than_5_ua.

Rulings: U-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

Take the dead supply at 0 V for the current: that is the upper end. Never take it at 0 V for a level: a clamp lifts it to 2.9 V (defect 12). The limit is `i_inj_max` of the part file.
