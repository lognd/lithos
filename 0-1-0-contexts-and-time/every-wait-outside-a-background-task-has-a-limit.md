+++
id = "01MAP4ZHP98MH58MK961B0N23P"
title = "Every wait outside a background task has a limit"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:18Z"
updated = "2026-12-25T08:45:39Z"
idempotency_key = "plan-1-0-C-043"
aliases = ["plan C-043"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/body/**", "conformance/quartzite/Q34207_*/**", "conformance/quartzite/Q34208_*/**", "crates/quartzite/quartzite-mid/tests/graph.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YXZ0DJGW87X5HHTV6ZGQ"

[[links]]
kind = "blocked-by"
target = "01MAP4YZ681M98PGKC0ABVF464"

[[links]]
kind = "blocked-by"
target = "01MAP4ZEW94TKA5DH9WHZZ0FA8"

[[links]]
kind = "blocked-by"
target = "01MAP5WECRGRM1WTHZGHH5CWW9"

[[acceptance]]
text = "In a task with a deadline `await r.read();` is Q34207 and `await e;` is Q34208 at the wait, also when it stands in a function that the task calls. `out.print(..)` in hello and a transfer of the SPI master are accepted, because the chip itself ends them in a stated time."
bound = false
+++

Part of: A task can wait, and no wait lasts for ever unseen.

Rules: 21.1; 21.3.

Red test: conformance/quartzite/Q34207_await_until_unbounded_in_budgeted.

Codes: Q34207 Q34208.

Rulings: C-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Ask for the effect, not for the word `await`: print, a bus read and Transfer.wait wait as well. A limit is written, stands around the call, or is stated by the header of the operation.
