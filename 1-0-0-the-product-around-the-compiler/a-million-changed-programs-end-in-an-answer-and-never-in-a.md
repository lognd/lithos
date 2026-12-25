+++
id = "01MAP55NG16MSHET6DHHES2TT7"
title = "A million changed programs end in an answer and never in a failure of the tool"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:39Z"
updated = "2026-12-25T08:30:39Z"
idempotency_key = "plan-1-0-D-266"
aliases = ["plan D-266"]
labels = ["1.0", "area-d", "creates:tools/mutate.py", "creates:tools/tests/test_mutate.py"]
scope = [".github/workflows/nightly.yml", "tools/mutate.py", "tools/tests/test_mutate.py"]

[[links]]
kind = "blocked-by"
target = "01MAP53AJWP5C7KQG5P5KZT6KJ"

[[links]]
kind = "blocked-by"
target = "01MAP54THCFTJG48XM0HCR1SGJ"

[[acceptance]]
text = "Each is an accepted program of the corpus with one to four tokens changed, moved or taken out, or two programs put together. Every run ends with exit 0 or 1 within 5 s and with a code for each refusal. Exit 3, a crash or the words `not built` count as a failure and are kept, cut down to their core."
bound = false
+++

Part of: Each promise that a machine can check is checked on every change or every night.

Rules: 1.0/00_scope.md 7.

Red test: tools/tests/test_mutate.py::test_a_planted_crash_is_found_and_cut_down.
