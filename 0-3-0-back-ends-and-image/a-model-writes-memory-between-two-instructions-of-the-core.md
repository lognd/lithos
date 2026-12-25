+++
id = "01MAP52BCGC7S9GS641A609QTW"
title = "A model writes memory between two instructions of the core"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51W6VEX5QG0YYA52HZMSG"
reporter = "logandapp"
created = "2026-12-25T08:28:50Z"
updated = "2026-12-25T08:28:50Z"
idempotency_key = "plan-1-0-B-076"
aliases = ["plan B-076"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/tests/masters.rs"]
scope = ["crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emu/tests/masters.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z2WFY3JZMBQWNXJPJDBR"

[[links]]
kind = "blocked-by"
target = "01MAP50RWCEMXE5JV6T2MAVCQ5"

[[acceptance]]
text = "A model that copies 64 bytes, one every 20 cycles, is seen by a loop of the core byte by byte. A write into flash or outside RAM ends the run with the name of the model. The log names the core or the model as the writer of each byte."
bound = false
+++

Part of: The Cortex-M4F of the emulator takes interrupts, faults and resets and counts its cycles.

Rules: 19.1; 24.1.

Red test: quartzite-emu::masters::the_core_sees_a_half_filled_buffer.

V-038 (DMA) needs it, V-120 reads the writer. The trait of ~XJPJDBR (V-003) gives models no memory: hand them a view with load and store when time advances. The fast path of ~2MAVCQ5 (B-075) must not keep a value of RAM in a cache.
