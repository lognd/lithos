+++
id = "01MAP54MBYRP4JB48D2C64MXJ2"
title = "The models of the ATmega328P and the RP2040 agree with stored traces of real parts"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:30:05Z"
updated = "2026-12-25T08:30:05Z"
idempotency_key = "plan-1-0-V-106"
aliases = ["plan V-106"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/tests/against_part.rs", "creates:crates/quartzite/quartzite-world/tests/traces/**"]
scope = ["crates/quartzite/quartzite-world/tests/against_part.rs", "crates/quartzite/quartzite-world/tests/traces/**"]

[[links]]
kind = "blocked-by"
target = "01MAP51EM14JYCSNK2D1EE8447"

[[links]]
kind = "blocked-by"
target = "01MAP53Y14MP75VN4REDAP0HYA"

[[links]]
kind = "blocked-by"
target = "01MAP53YAKPK345169WYJAZGQG"

[[links]]
kind = "blocked-by"
target = "01MAP5485A6HQCQVZDE58161DB"

[[links]]
kind = "blocked-by"
target = "01MAP549B1Q7DW1SJ86WBGS7C2"

[[links]]
kind = "blocked-by"
target = "01MAP549MFKEVRZWJZWDXGESWC"

[[acceptance]]
text = "Eight small programs for ports, timers, serial port, converter, DMA and watchdog ran on one part of each kind and printed what they read. The models give the same values, or the difference stands in the list with the paragraph of the data sheet."
bound = false
+++

Part of: The bring-up of a board is a list of steps, and each run leaves a record.

Rules: 28.1.

Red test: quartzite-world::against_part::the_stored_traces_of_two_more_parts_agree.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

No probe is needed: the programs print over the serial line, the traces are the text. Write them in C with the vendor compiler, so that our own back end is not part of the comparison.
