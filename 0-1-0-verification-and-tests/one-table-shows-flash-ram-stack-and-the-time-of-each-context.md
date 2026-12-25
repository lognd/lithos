+++
id = "01MAP4ZXY1PGR16QVT01D40HSR"
title = "One table shows flash, RAM, stack and the time of each context against its limit"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:31Z"
updated = "2026-12-25T08:27:31Z"
idempotency_key = "plan-1-0-V-071"
aliases = ["plan V-071"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/qz/src/report.rs", "crates/quartzite/qz/tests/report.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZB8ZRVTMNVKV24D4PMV2"

[[links]]
kind = "blocked-by"
target = "01MAP4ZEKF75F4Y1S4MQXCES50"

[[links]]
kind = "blocked-by"
target = "01MAP4ZF5C9Q81QJ3QYHTV3542"

[[links]]
kind = "blocked-by"
target = "01MAP4ZK3VF9PBHGZVWT4XJR5W"

[[links]]
kind = "blocked-by"
target = "01MAP4ZQVFFD0RG1QMYWDG7NKX"

[[acceptance]]
text = "The report of hello_blink prints flash and RAM used, the five largest owners, the stack of each level, and for each context budget, estimate, bound and the largest time seen in the tests. The sizes of all owners add up to the bytes of the image."
bound = false
+++

Part of: One list of rows carries every answer of a build.

Rules: 27.1; 27.3.

Red test: qz::report::the_sizes_of_all_owners_add_up_to_the_image.

Rulings: V-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

The image of hello_blink has 4092 bytes; vectors, padding and literal pools need an owner too. quartzite-mid/src/body/cost.rs holds the estimate. A context that no test released prints `not seen`, never 0.
