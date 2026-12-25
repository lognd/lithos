+++
id = "01MAP52VVW2T7P98R92DCVNWNR"
title = "A master on the RS-485 line reads the values and sets the targets"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:07Z"
updated = "2026-12-25T08:45:55Z"
idempotency_key = "plan-1-0-D-143"
aliases = ["plan D-143"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/grow_parts.rs", "creates:tools/modbus_reference.py"]
scope = ["examples/grow_node/firmware/**", "crates/quartzite/qz/tests/grow_parts.rs", "tools/modbus_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP52RP5ZRKKPS0FAZV98GFN"

[[links]]
kind = "blocked-by"
target = "01MAP52SHKQC2F9JZHX90ASC2N"

[[links]]
kind = "blocked-by"
target = "01MAP5X3AHH7SYMM337FAS6GFX"

[[links]]
kind = "blocked-by"
target = "01MAP5X3YHSAXBTRZJ1VA86YQM"

[[acceptance]]
text = "Modbus RTU with the functions 3 and 6 for eight registers. A thousand stored requests, among them wrong check sums, other addresses and cut frames, are answered byte for byte as a reference program does, or not at all. The line driver is on only while an answer goes out."
bound = false
+++

Part of: grow_node heats, measures, answers on two buses and sleeps in between.

Rules: quartzite 19.1.

Red test: qz::grow_parts::modbus_answers_equal_the_reference.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

A frame ends with a pause of 3.5 characters. A target out of its range gets the exception answer 3 and changes nothing.
