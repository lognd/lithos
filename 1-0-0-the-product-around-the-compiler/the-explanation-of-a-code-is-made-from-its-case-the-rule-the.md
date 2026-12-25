+++
id = "01MAP54RPACJC5YXYBJQH1ZQQ0"
title = "The explanation of a code is made from its case: the rule, the wrong lines and the right lines"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:10Z"
updated = "2026-12-25T08:30:10Z"
idempotency_key = "plan-1-0-D-241"
aliases = ["plan D-241"]
labels = ["1.0", "area-d", "creates:tools/explain.py", "creates:tools/tests/test_explain.py", "creates:docs/codes/**"]
scope = ["crates/regolith/regolith-diag/**", "tools/explain.py", "tools/tests/test_explain.py", "docs/codes/**"]

[[acceptance]]
text = "A script takes the sentence of CODES.md and the lines in which the two programs of the case differ, with three lines around them, for each code of 1.0. The result goes into the program and to docs/codes/, with the name of the compact page. A case that differs in more than 12 lines is listed for repair."
bound = false
+++

Part of: Every code has an explanation with a wrong and a right program.

Rules: lithos 4.11.

Red test: tools/tests/test_explain.py::test_a_case_gives_its_wrong_and_right_lines.

About 400 codes: no text is written twice. The case is run in CI anyway, so the two programs cannot be wrong. Many sentences of CODES.md are longer than 300 characters: the first one has to stand alone.
