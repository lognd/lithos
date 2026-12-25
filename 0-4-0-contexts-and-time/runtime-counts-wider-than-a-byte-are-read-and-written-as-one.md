+++
id = "01MAP542GS18J9DYVA9DZAJTW8"
title = "Runtime counts wider than a byte are read and written as one on AVR"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP541P43S5A2CZKSNPX66J7"
reporter = "logandapp"
created = "2026-12-25T08:29:47Z"
updated = "2026-12-25T08:46:05Z"
idempotency_key = "plan-1-0-C-141"
aliases = ["plan C-141"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP53X42G34AJN4BCGV8PVHS"

[[links]]
kind = "blocked-by"
target = "01MAP53ZFX0RNBK1SF4AY2VJPP"

[[links]]
kind = "blocked-by"
target = "01MAP5X7GVG6KQHPS9738X43GG"

[[links]]
kind = "blocked-by"
target = "01MAP5X7TP219H3AY8MGF15G1V"

[[links]]
kind = "blocked-by"
target = "01MAP5X9P9K4F7RCCR3MR5TSC2"

[[acceptance]]
text = "On an ATmega328P the tick count, release counts and stamps are read by lower code inside a region that masks interrupts and restores the status register. A tick at any instruction of such a read gives the old or the new count, never a mixture. A `shared u16` of the program is read and written the same way."
bound = false
+++

Part of: The runtime runs on AVR with one level of handlers.

Rules: 20.4; 21.1.

Red test: quartzite-mid::runtime.rs::no_tick_splits_a_count_on_an_8_bit_core.

`generate` in rt/units.rs refuses atomic_width below 32 today. Handlers of AVR run with interrupts off, so the tick itself needs no region. Give release counts one byte where the distance is at most one.
