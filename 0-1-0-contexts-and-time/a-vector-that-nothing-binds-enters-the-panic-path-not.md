+++
id = "01MAP50811Q978K057EPR9Z8M4"
title = "A vector that nothing binds enters the panic path, not address zero"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:41Z"
updated = "2026-12-25T08:27:41Z"
idempotency_key = "plan-1-0-C-104"
aliases = ["plan C-104"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-rt/**", "crates/quartzite/qz/tests/image_selfcheck.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZS7QMX0HZVM4TBS7FBZG"

[[acceptance]]
text = "In the image of blinky no word of the vector table after the stack pointer is zero. An interrupt that nothing binds ends in the panic path with the number of its vector in the record of the reset."
bound = false
+++

Part of: The runtime of a Cortex-M4F keeps every release and stops at a late one.

Rules: 20.3.

Red test: qz::image_selfcheck.rs::no_vector_word_is_zero.

`plan` in rt/units.rs binds words 2 and 3 and what the program binds; all others are zero today, so a stray interrupt is a second fault. One common entry that reads the active vector number is enough.
