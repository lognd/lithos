+++
id = "01MAP54XBGQNKHRNJW5YEFVXS3"
title = "In one million generated programs no context with a deadline waits for ever"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP54WWTRTK8JPKQN9NK9TKM"
reporter = "logandapp"
created = "2026-12-25T08:30:14Z"
updated = "2026-12-25T08:30:14Z"
idempotency_key = "plan-1-0-C-151"
aliases = ["plan C-151"]
labels = ["1.0", "area-c", "creates:crates/quartzite/qz/tests/attack_waits.rs"]
scope = ["crates/quartzite/qz/tests/attack_waits.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZHP98MH58MK961B0N23P"

[[links]]
kind = "blocked-by"
target = "01MAP52C8RQK90CFQB52Y72WGS"

[[links]]
kind = "blocked-by"
target = "01MAP52HYFE7JDCZC9J63MJWG3"

[[links]]
kind = "blocked-by"
target = "01MAP52N77BMQ8JZVRRZGTS8P5"

[[links]]
kind = "blocked-by"
target = "01MAP54THCFTJG48XM0HCR1SGJ"

[[acceptance]]
text = "A generator writes programs with events, queues, limits, waiting functions, bus reads and background tasks; the checker accepts or refuses, an executor tries all orders of steps. In one million accepted programs no task with a deadline is ever stuck, and no background task whose signals are not guarded."
bound = false
+++

Part of: One million accepted programs a night break no guarantee about waits, times, watchdog and data.

Rules: 21.1; 39.2.

Red test: qz::attack_waits.rs::a_thousand_seeds_leave_no_context_stuck.

The test runs a thousand seeds, the night a million. Count what is refused by each code: a code that never fires, or one that refuses half of all programs, is a finding too.
