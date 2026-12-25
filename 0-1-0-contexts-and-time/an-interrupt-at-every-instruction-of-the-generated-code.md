+++
id = "01MAP4YYXKKWSGMG2P1X96DZ4A"
title = "An interrupt at every instruction of the generated code changes no result"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:26:59Z"
updated = "2026-12-25T08:26:59Z"
idempotency_key = "plan-1-0-C-105"
aliases = ["plan C-105"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/preempt.rs"]
scope = ["crates/quartzite/quartzite-lir/src/interp.rs", "crates/quartzite/quartzite-lir/src/engine.rs", "crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/tests/preempt.rs"]

[[acceptance]]
text = "The interpreter can enter a second context at any instruction boundary of a first one. For blinky, hello and bldc_esc each boundary of tick, dispatcher and event entry is tried with each context above it; every run ends with the same counts, stamps and masks."
bound = false
+++

Part of: The runtime of a Cortex-M4F keeps every release and stops at a late one.

Rules: 20.2; 20.4.

Red test: quartzite-mid::preempt.rs::a_tick_at_any_instruction_of_the_dispatcher_loses_no_release.

quartzite-lir runs one unit to its end today. This is the test of every later runtime step (waits, queues, modes, sleep), so it comes early. With the budget timer of today bldc_esc fails at 10 of 38 places.
