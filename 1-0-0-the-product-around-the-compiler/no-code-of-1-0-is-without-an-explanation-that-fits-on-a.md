+++
id = "01MAP55BXKW1VCHK2R80TMVG7J"
title = "No code of 1.0 is without an explanation that fits on a screen"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:29Z"
updated = "2026-12-25T08:30:29Z"
idempotency_key = "plan-1-0-D-242"
aliases = ["plan D-242"]
labels = ["1.0", "area-d", "creates:tools/explain.py", "creates:tools/tests/test_explain.py"]
scope = [".github/workflows/ci.yml", "tools/explain.py", "tools/tests/test_explain.py"]

[[links]]
kind = "blocked-by"
target = "01MAP54RPACJC5YXYBJQH1ZQQ0"

[[acceptance]]
text = "CI counts for each code of 1.0: a sentence of at most 160 characters, a wrong and a right part of at most 20 lines each, a page that exists. The number of codes that lack one of the four is printed and has to be 0 at the freeze."
bound = false
+++

Part of: Every code has an explanation with a wrong and a right program.

Rules: 1.0/00_scope.md X7.

Red test: tools/tests/test_explain.py::test_every_code_of_1_0_is_complete.

The repairs of long cases belong to the area that owns the code.
