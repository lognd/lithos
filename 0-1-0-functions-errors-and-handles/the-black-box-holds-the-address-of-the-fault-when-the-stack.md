+++
id = "01MAP4ZW7EVWABJGAPQY4JZ0DM"
title = "The black box holds the address of the fault when the stack was good"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YX919MGZ6J50V76FXNVD"
reporter = "logandapp"
created = "2026-12-25T08:27:29Z"
updated = "2026-12-25T08:45:41Z"
idempotency_key = "plan-1-0-E-116"
aliases = ["plan E-116"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/src/types.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "docs/spec/quartzite/05_build_policy_and_semantics/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZS7QMX0HZVM4TBS7FBZG"

[[links]]
kind = "blocked-by"
target = "01MAP5WJ4XDRHBJPBY9XYBX90J"

[[acceptance]]
text = "With an exception frame inside the stack region the record holds its return address, its link register and the fault status word; with a stack pointer outside it marks both addresses as not valid. `blackbox` leaves the list of checks not run."
bound = false
+++

Part of: A fault makes the pins safe, keeps its cause and resets the part, on each of the four processors.

Rules: 23.3.

Red test: quartzite-mid::runtime::the_record_holds_the_stacked_address_only_when_the_stack_was_good.

Read the frame only when its whole range lies in the stack region of `runtime`: else the read faults again and the core locks up.
