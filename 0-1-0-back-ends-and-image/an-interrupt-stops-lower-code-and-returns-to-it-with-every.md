+++
id = "01MAP4Z3E6MHA5C1G9TH6D9H9Y"
title = "An interrupt stops lower code and returns to it with every register as it was"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:04Z"
updated = "2026-12-25T08:27:04Z"
idempotency_key = "plan-1-0-B-071"
aliases = ["plan B-071"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/src/nvic.rs", "creates:crates/quartzite/quartzite-emu/tests/exceptions.rs"]
scope = ["crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emu/src/nvic.rs", "crates/quartzite/quartzite-emu/tests/exceptions.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z2WFY3JZMBQWNXJPJDBR"

[[acceptance]]
text = "Pending interrupts enter by priority where BASEPRI, PRIMASK and the active level allow it, with eight words on the stack as the manual shows; two in a row are chained, a late higher one goes first, `wfi` ends on one that is pending. Tick and dispatcher of hello_blink run on a timer model of the test without a hand that starts them."
bound = false
+++

Part of: The Cortex-M4F of the emulator takes interrupts, faults and resets and counts its cycles.

Rules: 20.2; 20.3; 29.5.1.

Red test: quartzite-emu::exceptions::a_higher_interrupt_preempts_and_returns.

Follow the pseudocode of chapter B1.5 of DDI 0403E, one function for each of its functions. NVIC and SCB (enable, pending, priority, ICSR, VTOR, AIRCR, SHPR, SCR) belong to the core, all else is a model. `run_entry` stays for tests of one vector.
