+++
id = "01MAP54JCP1MYPAJE85YEETPNB"
title = "An image over its budget is refused with its largest owners"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:30:03Z"
updated = "2026-12-25T08:30:03Z"
idempotency_key = "plan-1-0-B-098"
aliases = ["plan B-098"]
labels = ["1.0", "area-b"]
scope = ["crates/quartzite/quartzite-link/src/layout.rs", "crates/quartzite/qz/src/source.rs", "conformance/quartzite/Q88101_size_budget_exceeded/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZEKF75F4Y1S4MQXCES50"

[[links]]
kind = "blocked-by"
target = "01MAP534WFKTJ3H396DDRVXPCE"

[[links]]
kind = "blocked-by"
target = "01MAP54HDDKHZN37R89TSW9RNC"

[[acceptance]]
text = "A program for the ATmega328P with `budget { flash: 1KiB }` is Q88101 at that line with the size and the five largest owners; with the exact size it passes, with one byte less it does not. A stack over `stack:` of the block is Q98001 there. Both sides of the case pass."
bound = false
+++

Part of: The record of an image is complete, and time, stack and sizes are computed from it.

Rules: 27.1.

Red test: conformance/quartzite/Q88101_size_budget_exceeded.

Codes: Q88101.

Flash counts what the .bin file holds, RAM all that is reserved with the stack. The block itself is ~TSW9RNC (V-087). Q88103 and the key `helpers` are not in 1.0.
