+++
id = "01MAP4Z9XE0W1RKXNS4GKQZ2DR"
title = "Clock, flash and power blocks of the G4 answer the startup code as the part does"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:11Z"
updated = "2026-12-25T08:27:11Z"
idempotency_key = "plan-1-0-V-012"
aliases = ["plan V-012"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/g4/clock.rs", "creates:crates/quartzite/quartzite-world/tests/g4_clock.rs"]
scope = ["crates/quartzite/quartzite-world/src/g4/clock.rs", "crates/quartzite/quartzite-world/tests/g4_clock.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z5NVWT5F8XED423ZM5S4"

[[acceptance]]
text = "The image of hello_blink runs from reset to its first WFI with the core at 170 MHz. With one flash wait state too few the run ends with that rule and the clock in the message; a block whose clock gate is closed reads 0 and ignores writes."
bound = false
+++

Part of: The boards of the first six programs exist as models wired from their netlists.

Rules: 16.2; 29.5.1.

Red test: quartzite-world::g4_clock::startup_reaches_the_first_wait_at_170_mhz.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

A ready flag must come after its time, not at once, or a missing wait in the startup code is never seen. Boost range and the half step of the AHB divider above 80 MHz are rules of RM0440, chapters PWR and RCC.
