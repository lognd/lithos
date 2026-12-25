+++
id = "01MAP50RWCEMXE5JV6T2MAVCQ5"
title = "The emulator runs 20 million instructions in a second and gives the trace of the slow path"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50JX8NDF89T86HA0VQRFW"
reporter = "logandapp"
created = "2026-12-25T08:27:59Z"
updated = "2026-12-25T08:27:59Z"
idempotency_key = "plan-1-0-B-075"
aliases = ["plan B-075"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/src/fast.rs", "creates:crates/quartzite/quartzite-emu/tests/speed.rs"]
scope = ["crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emu/src/fast.rs", "crates/quartzite/quartzite-emu/tests/speed.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVWTWQ9QYWSNVYP26FMV"

[[links]]
kind = "blocked-by"
target = "01MAP4Z71CSQHK1WAXQ5R210BG"

[[acceptance]]
text = "A release build on the CI machine runs `current` of bldc_esc 2,000 times, as often as in 100 ms of the motor, in under half a second. For 2,000 random functions and all examples the trace, the cycles and the memory are those of the step by step path."
bound = false
+++

Part of: The Cortex-M4F of the emulator takes interrupts, faults and resets and counts its cycles.

Rules: 28.3.

Red test: quartzite-emu::speed::the_fast_path_gives_the_trace_of_the_slow_one.

Memory is a BTreeMap of bytes, and each step decodes again. Make flash and RAM arrays and decode the flash once into a table by address. A limit in seconds is no unit test: V-032 holds it in CI. Measure before and after.
