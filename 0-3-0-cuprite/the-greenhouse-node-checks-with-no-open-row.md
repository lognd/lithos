+++
id = "01MAP539DPM9DEKBGTDH78TE25"
title = "The greenhouse node checks with no open row"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP52FEPFF0CRX6MF32T3GWQ"
reporter = "logandapp"
created = "2026-12-25T08:29:21Z"
updated = "2026-12-25T08:29:21Z"
idempotency_key = "plan-1-0-U-217"
aliases = ["plan U-217"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cup/tests/examples.rs"]
scope = ["examples/grow_node/**", "crates/cuprite/cup/tests/examples.rs"]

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
target = "01MAP52FWESNJY128SCY4YAXT1"

[[links]]
kind = "blocked-by"
target = "01MAP52MMCMR1GWHXJPS8E10ST"

[[links]]
kind = "blocked-by"
target = "01MAP530F41YST6F0S2KF9RCV3"

[[links]]
kind = "blocked-by"
target = "01MAP5311KXQG0V1KG8C352KD6"

[[links]]
kind = "blocked-by"
target = "01MAP534KBVFWBHEZJ313V6N11"

[[acceptance]]
text = "The I2C pulls fit the speed the program takes and its clock leaves pb8, the boot pin; the coin cell has a port; the display, soil probe, encoder, fan and servo connectors state what they take or give; the crystal is a clock source; the encoder button has a pull; the soil input stays below its supply; `cup check` prints `open: 0`."
bound = false
+++

Part of: The ten example boards are boards one could build, and none has an open row.

Rules: 1.0/00_scope.md X2.

Red test: cup::examples::the_greenhouse_board_has_no_open_row.

14 connectors: the test of whether ports are bearable to write. The board straps pb7 as the boot pin; the chip boots from pb8, which the board uses as i2c1.scl. A comment says `5 V reads 3.44 V, over vdda (not checked)`.
