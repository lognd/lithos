+++
id = "01MAP53YM0PWSEYD7FF76TA0S5"
title = "The emulator has the Cortex-M0+ with its four levels, its one mask and its tick timer"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:29:43Z"
updated = "2026-12-25T08:29:43Z"
idempotency_key = "plan-1-0-B-083"
aliases = ["plan B-083"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/src/nvic.rs", "creates:crates/quartzite/quartzite-emu/tests/v6m.rs"]
scope = ["crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emu/src/nvic.rs", "crates/quartzite/quartzite-emu/tests/v6m.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4Z3E6MHA5C1G9TH6D9H9Y"

[[links]]
kind = "blocked-by"
target = "01MAP4Z71CSQHK1WAXQ5R210BG"

[[acceptance]]
text = "An instruction that ARMv6-M does not have, and a word at an odd address, are faults. Four levels, PRIMASK and SysTick work as on the part, times come from its architecture file, and two small programs for thumbv6m run with the trace of the interpreter."
bound = false
+++

Part of: The emulator has the cores of AVR and of the Cortex-M0+.

Rules: 20.2; 20.4; 29.5.1.

Red test: quartzite-emu::v6m::systick_raises_its_exception_each_period.

The Cortex-M4F with fewer rows and registers: no BASEPRI, no CFSR, every fault is a HardFault. SysTick (CSR, RVR, CVR) belongs to the core, the RP2040 takes it as tick (C-132). Read DDI 0419 for ARMv6-M.
