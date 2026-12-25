+++
id = "01MAP55JQAEJS8EJ5FVB46YPEE"
title = "No reader sees half a value, an old value or a lost element"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54WWTRTK8JPKQN9NK9TKM"
reporter = "logandapp"
created = "2026-12-25T08:30:36Z"
updated = "2026-12-25T08:30:36Z"
idempotency_key = "plan-1-0-C-154"
aliases = ["plan C-154"]
labels = ["1.0", "area-c", "creates:crates/quartzite/qz/tests/attack_shared.rs"]
scope = ["crates/quartzite/qz/tests/attack_shared.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51YKDD7KM8H9RAFVGCJE8"

[[links]]
kind = "blocked-by"
target = "01MAP52Q7Q2KRPAV1QTYHGR82X"

[[links]]
kind = "blocked-by"
target = "01MAP52X0FA5TBD9EX474FY6ZJ"

[[links]]
kind = "blocked-by"
target = "01MAP542GS18J9DYVA9DZAJTW8"

[[links]]
kind = "blocked-by"
target = "01MAP544KYA7MQ7Z53WMDM1HB5"

[[links]]
kind = "blocked-by"
target = "01MAP54THCFTJG48XM0HCR1SGJ"

[[acceptance]]
text = "Writers put counters with a check sum into shared objects and queues of every width, on all three cores, with an interrupt at every instruction. No reader finds a wrong sum, a value over its age, or a gap in a queue that did not report full."
bound = false
+++

Part of: One million accepted programs a night break no guarantee about waits, times, watchdog and data.

Rules: 21.1; 21.5; 39.2.

Red test: qz::attack_shared.rs::a_thousand_seeds_show_no_torn_value.

The interpreter of tests/preempt.rs tries each boundary; the emulator checks a sample of the same programs on the image. AVR is where a two-byte value tears first.
