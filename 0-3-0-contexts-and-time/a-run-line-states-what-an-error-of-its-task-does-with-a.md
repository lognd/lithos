+++
id = "01MAP53F3GMFY4759TDH0VYXR5"
title = "A run line states what an error of its task does, with a limit where the task is watched"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:27Z"
updated = "2026-12-25T08:45:59Z"
idempotency_key = "plan-1-0-C-015"
aliases = ["plan C-015"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "conformance/quartzite/Q34706_*/**", "conformance/quartzite/Q34708_*/**", "conformance/quartzite/Q34710_*/**", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MANVH21QDDTK16Y4QZS1H9GF"

[[links]]
kind = "blocked-by"
target = "01MANVH9QZG1D8FH12KDBQVA4G"

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP4YYMKNZPBC9B4FGA8XMD5"

[[links]]
kind = "blocked-by"
target = "01MAP4ZKYWTRPSSS31TWN1ACPZ"

[[links]]
kind = "blocked-by"
target = "01MAP51D4PS9G24HZF2Y20AP12"

[[links]]
kind = "blocked-by"
target = "01MAP53AVSHHDY7J5E8GZ28NKY"

[[acceptance]]
text = "A body that can end with an error needs `on .error -> count(..)` or `ignore` on its run line (Q34706); for a watched task both need `consecutive: n, then: ..` (Q34708); the counter is `shared u16 sat` (Q34710). The n-th error in a row takes the written end, a good release sets the count to zero."
bound = false
+++

Part of: Run lines are read in full and each context has one record.

Rules: 20.1; 23.1.

Red test: conformance/quartzite/Q34706_task_on_error_missing.

Codes: Q34706 Q34708 Q34710.

Rulings: C-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

The cases write `alive: true` and `alive;`, which 1.0 does not have for a task with a period: respell them here. The number of errors in a row is a word of the runtime, not the counter of the program. The judge is ref/run_line.py with its vectors (page 14); on a run line the end is written `then: panic`.
