+++
id = "01MAP55EYZB2C6WSQD9DTC6KEY"
title = "GDB stops, steps and reads a program on the simulated board as on the real one"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54QCCCXZKEFK962S6H2JD"
reporter = "logandapp"
created = "2026-12-25T08:30:32Z"
updated = "2026-12-25T08:30:32Z"
idempotency_key = "plan-1-0-B-078"
aliases = ["plan B-078"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/src/gdb.rs", "creates:crates/quartzite/quartzite-emu/tests/gdb.rs"]
scope = ["crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/qz/src/cli.rs", "crates/quartzite/quartzite-emu/src/gdb.rs", "crates/quartzite/quartzite-emu/tests/gdb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50RWCEMXE5JV6T2MAVCQ5"

[[links]]
kind = "blocked-by"
target = "01MAP519QXEB55ZV31NXT654VB"

[[acceptance]]
text = "With `qz test --gdb <test>` a stock GDB connects, stops at `break blink.qz:23`, steps to the next line, prints a register, a `static` and a register of a timer and goes on; time of the board stands still while it is stopped. The same commands work with a probe on the NUCLEO-G474RE."
bound = false
+++

Part of: The Cortex-M4F of the emulator takes interrupts, faults and resets and counts its cycles.

Rules: 29.1; 28.3.

Red test: quartzite-emu::gdb::a_debugger_stops_at_a_line.

D-227 needs it. The remote protocol of GDB over a local port: about twelve packets (stop reason, registers, memory, step, go on, break points). It reaches no file and no other port of the host. A value is read without the side effect of a load.
