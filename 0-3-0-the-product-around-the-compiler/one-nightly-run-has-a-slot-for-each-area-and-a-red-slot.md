+++
id = "01MAP53AJWP5C7KQG5P5KZT6KJ"
title = "One nightly run has a slot for each area, and a red slot opens one issue"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:22Z"
updated = "2026-12-25T08:29:22Z"
idempotency_key = "plan-1-0-D-267"
aliases = ["plan D-267"]
labels = ["1.0", "area-d", "creates:tools/nightly.toml", "creates:tools/nightly.py", "creates:tools/tests/test_nightly.py"]
scope = [".github/workflows/nightly.yml", "tools/nightly.toml", "tools/nightly.py", "tools/tests/test_nightly.py"]

[[acceptance]]
text = "A table names for each job its command, its minutes and its area. A red job opens one issue with the command that repeats it, or adds to the open one, and a green night closes it. A second table shows for each job how many programs passed since the last change of the checker."
bound = false
+++

Part of: Each promise that a machine can check is checked on every change or every night.

Rules: 1.0/00_scope.md X4, X5.

Red test: tools/tests/test_nightly.py::test_two_red_nights_give_one_issue.

Users: random boards (U), numbers (N), the guarantees (C, E, V), the sweep of std.math, fuzz targets. One million at ten a second takes 28 hours of a core: spread it over nights. nightly.yml has only the mutants of four crates today.
