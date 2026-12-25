+++
id = "01MAP4Z71CSQHK1WAXQ5R210BG"
title = "Time in the emulator is the sum of the cycles of the part file, and sleep costs no work"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:08Z"
updated = "2026-12-25T08:27:08Z"
idempotency_key = "plan-1-0-B-072"
aliases = ["plan B-072"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/tests/time.rs"]
scope = ["crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-mc/src/lib.rs", "crates/quartzite/quartzite-mc/src/layout.rs", "crates/quartzite/quartzite-emu/tests/time.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4Z2WFY3JZMBQWNXJPJDBR"

[[links]]
kind = "blocked-by"
target = "01MAP4Z3E6MHA5C1G9TH6D9H9Y"

[[acceptance]]
text = "A loop of 100 turns and the entry and return of an interrupt take the cycles that the rows of the architecture file give, at the lower or the upper end as the caller asks. `wfi` jumps to the next event: a second of hello_blink runs no more instructions than its 1,000 ticks have."
bound = false
+++

Part of: The Cortex-M4F of the emulator takes interrupts, faults and resets and counts its cycles.

Rules: 21.3; 29.5.4.

Red test: quartzite-emu::time::a_loop_takes_the_cycles_of_the_table.

No row of the table has cycles today. Each row names its class (`alu`, `ldr`, `b`, `smull`), the file gives the range of the class. Waits of the flash and conflicts on the bus are not in it: the report says simulated time (V-Q1).
