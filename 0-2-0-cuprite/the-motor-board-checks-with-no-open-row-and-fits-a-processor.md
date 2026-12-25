+++
id = "01MAP5137GNVZY5MQQQ0CREYX6"
title = "The motor board checks with no open row and fits a processor that exists"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50S4WP16V81319S4K203Q"
reporter = "logandapp"
created = "2026-12-25T08:28:09Z"
updated = "2026-12-25T08:45:18Z"
idempotency_key = "plan-1-0-U-214"
aliases = ["plan U-214"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cup/tests/examples.rs"]
scope = ["examples/bldc_esc/**", "docs/spec/lithos/14_implementation_plan/14_5_first_vertical_slice.md", "docs/spec/cuprite/7_19_complete_example.md", "crates/cuprite/cup/tests/examples.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z6RQ24ZKJWA6948V18ET"

[[links]]
kind = "blocked-by"
target = "01MAP4ZCN3ADRMH0ANM13FQV9Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZM7PR457KM0WY78E9SXJ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZQJNCRQTQ8FAANQQA7JE"

[[links]]
kind = "blocked-by"
target = "01MAP50SJCJP6H218JP2HPZSSQ"

[[links]]
kind = "blocked-by"
target = "01MAP50WSSV3P95Q6SSJ5FZ9JN"

[[links]]
kind = "blocked-by"
target = "01MAP5109QTWSPF8838XFXGTFZ"

[[links]]
kind = "blocked-by"
target = "01MAP510JDWS9D48H01E3G008C"

[[links]]
kind = "blocked-by"
target = "01MAP510VA1FAR5HG4G1VKZC1C"

[[links]]
kind = "blocked-by"
target = "01MAP511CY76NHM7XNWVZPQ424"

[[acceptance]]
text = "esc_a has a 3.3 V supply of its own, a package that has the pin for tim1.ch4n, the fault line of the gate driver on pb12 `as tim1.bkin active_low`, gates that stay low without supply, a port for the supply of the encoder, and no line that 1.0 does not read (`progress`, `drive_limit`, `part_temp`, `duty_max`); `cup check` prints `open: 0` and the program builds on it."
bound = false
+++

Part of: The ten example boards are boards one could build, and none has an open row.

Rules: lithos 14.5; 7.19.

Red test: cup::examples::the_motor_board_has_no_open_row.

pc5 (tim1.ch4n) is not on the UFQFPN48: take the LQFP64 or another pair of channels. The same board text stands in 7.19 and is quoted in 14.5: change all three.
