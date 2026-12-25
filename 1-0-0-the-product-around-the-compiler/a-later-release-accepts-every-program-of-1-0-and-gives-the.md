+++
id = "01MAP55NSGSHECCK42HA0W7GE5"
title = "A later release accepts every program of 1.0 and gives the same trace"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:39Z"
updated = "2026-12-25T08:30:39Z"
idempotency_key = "plan-1-0-D-283"
aliases = ["plan D-283"]
labels = ["1.0", "area-d", "creates:conformance/kept_1_0/**", "creates:tools/kept_programs.py", "creates:tools/tests/test_kept_programs.py"]
scope = [".github/workflows/nightly.yml", "conformance/kept_1_0/**", "tools/kept_programs.py", "tools/tests/test_kept_programs.py"]

[[links]]
kind = "blocked-by"
target = "01MAP55A3W5CSM4TEE4Y33BFMG"

[[links]]
kind = "blocked-by"
target = "01MAP55HFMTJFJQ4K6Y52413D5"

[[acceptance]]
text = "At the tag every accepted program of the corpus and the thirteen programs are stored with the trace of their pins, the text on their serial lines and the verdicts of their tests. A job runs each later build over them; a refusal or another trace is red and shows the first event that differs."
bound = false
+++

Part of: 1.0 is frozen, tagged and can be trusted by the releases after it.

Rules: 1.0/00_scope.md 1.

Red test: tools/tests/test_kept_programs.py::test_a_changed_edge_is_found.

Rulings: D-Q10 (docs/spec/quartzite/1.0/RULINGS.md).
