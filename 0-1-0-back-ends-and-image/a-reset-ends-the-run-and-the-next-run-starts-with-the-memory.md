+++
id = "01MAP4Z8V4EM6R31E0W886QMG2"
title = "A reset ends the run, and the next run starts with the memory that was left"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:09Z"
updated = "2026-12-25T08:27:09Z"
idempotency_key = "plan-1-0-B-074"
aliases = ["plan B-074"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/tests/resets.rs"]
scope = ["crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emu/tests/resets.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z3E6MHA5C1G9TH6D9H9Y"

[[acceptance]]
text = "The store of 0x05FA0004 to AIRCR and the reset request of a model both end the run with their cause. The next start keeps RAM byte for byte and clears core and models. At power-on RAM holds a pattern without a zero byte, so that a start that forgets `.bss` is seen."
bound = false
+++

Part of: The Cortex-M4F of the emulator takes interrupts, faults and resets and counts its cycles.

Rules: 23.3; 29.5.1.

Red test: quartzite-emu::resets::ram_survives_a_reset_request.

E-113 ends at this store, V-015 resets by the watchdog, E-115 reads its record after it. A wrong key in AIRCR does nothing. The pattern comes from a seed that the test prints.
