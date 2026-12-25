+++
id = "01MAP54F0C7GH33YPBAA5KSNRW"
title = "The registers of the real part hold the reset values that the fact files state"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:30:00Z"
updated = "2026-12-25T08:46:13Z"
idempotency_key = "plan-1-0-V-105"
aliases = ["plan V-105"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/src/bench.rs", "creates:crates/quartzite/qz/tests/bench.rs"]
scope = ["crates/quartzite/qz/src/bench.rs", "crates/quartzite/qz/tests/bench.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZZ1XCVWQW92G7W8XC73V"

[[links]]
kind = "blocked-by"
target = "01MAP514Y9MT669D3AXMJY3BTQ"

[[links]]
kind = "blocked-by"
target = "01MAP5WGKD40DJEMT64H86VZ16"

[[acceptance]]
text = "A step halts the part before its first instruction, reads every register that has a reset value and prints each difference with block, register, expected and read value. For a G474, an ATmega328P and an RP2040 no difference is left, or the fact file was corrected."
bound = false
+++

Part of: The bring-up of a board is a list of steps, and each run leaves a record.

Rules: 28.4; 16.1.

Red test: qz::bench::a_wrong_reset_value_is_named.

Rulings: V-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

The access kind says which registers must not be read. Boot code changes some values on the RP2040 and the G474. The ATmega328P has no SWD: there a small program prints the values over the serial line.
