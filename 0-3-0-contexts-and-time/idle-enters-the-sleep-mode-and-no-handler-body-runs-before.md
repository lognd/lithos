+++
id = "01MAP52NSP7EM2DJS8EY68Z158"
title = "Idle enters the sleep mode, and no handler body runs before the clock is back"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:01Z"
updated = "2026-12-25T08:45:51Z"
idempotency_key = "plan-1-0-C-123"
aliases = ["plan C-123"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/sleep.rs"]
scope = ["crates/quartzite/quartzite-rt/**", "crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/tests/sleep.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z3E6MHA5C1G9TH6D9H9Y"

[[links]]
kind = "blocked-by"
target = "01MAP4ZG8S32VGD4ZSS1HV858E"

[[links]]
kind = "blocked-by"
target = "01MAP52EAHGKHW3TKFC0PZ0V4R"

[[links]]
kind = "blocked-by"
target = "01MAP5WY7FGC5B4WG2EMG7VAZ6"

[[links]]
kind = "blocked-by"
target = "01MAP5X1P3ZJ7G5ZHSJR9FDP7Y"

[[acceptance]]
text = "A program with its tick on lptim1 and `idle: sleep(stop2)` sleeps when nothing is ready. A wake-up under a raised mask first restores the clock tree and then lets the handler run; an interrupt between the test for work and the sleep instruction is not slept over. The wake time stands in the jitter of each row."
bound = false
+++

Part of: A program sleeps in a mode of the part and loses nothing it needs.

Rules: 20.4; 21.1.

Red test: quartzite-mid::sleep.rs::the_clock_is_restored_before_the_first_handler_body.

`idle: wfi` of today stays as it is. Order: mask all, test for work, select the depth, wait, clear the depth, restore the clock, unmask. The debugger loses the core in stop2: keep a switch for the bench.
