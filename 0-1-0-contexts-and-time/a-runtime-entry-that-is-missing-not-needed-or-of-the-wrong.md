+++
id = "01MAP4ZZKPG6ZH9KEPMCD330M6"
title = "A runtime entry that is missing, not needed or of the wrong kind is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:33Z"
updated = "2026-12-25T08:27:33Z"
idempotency_key = "plan-1-0-C-103"
aliases = ["plan C-103"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-front/src/items/runtime.rs", "conformance/quartzite/Q34401_*/**", "conformance/quartzite/Q34402_*/**", "conformance/quartzite/Q34403_*/**", "conformance/quartzite/Q34431_*/**", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/qz/tests/decisions.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZQ0J0Z0VTVN58EHNVH8Q"

[[acceptance]]
text = "Each of the four codes has a full case: no `tick:` in a program with an `every` task is Q34401, `cache:` on a part without a cache Q34402, fewer dispatch vectors than levels Q34403, a tick on a timer without a period interrupt Q34431. `vectors:` is needed in every program."
bound = false
+++

Part of: The runtime of a Cortex-M4F keeps every release and stops at a late one.

Rules: 20.4.

Red test: conformance/quartzite/Q34402_runtime_entry_unused.

Codes: Q34401 Q34402 Q34403 Q34431.

Q34401 and Q34403 exist in graph/mod.rs, Q34402 for `cache` alone. An `fpu:` on a core without one is Q34402, not a code of its own. 20.0 line 7 asks for `vectors:` only sometimes; N14-Q265 says always.
