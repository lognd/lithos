+++
id = "01MAP4ZVYYKREW73X93J2P4NN6"
title = "A page is run as it is printed: its programs are checked and its commands give the shown output"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:29Z"
updated = "2026-12-25T08:27:29Z"
idempotency_key = "plan-1-0-D-201"
aliases = ["plan D-201"]
labels = ["1.0", "area-d", "creates:tools/run_page.py", "creates:tools/tests/test_run_page.py"]
scope = [".github/workflows/ci.yml", "tools/run_page.py", "tools/tests/test_run_page.py"]

[[acceptance]]
text = "`python3 tools/run_page.py <page>` takes the blocks of a page in order: a program is checked, one marked as wrong must be refused with the code beside it, a command must print the shown lines. One changed word in a shown output makes the run red and prints both texts."
bound = false
+++

Part of: The tutorial leads from the first LED to a motor, and CI types every line of it.

Rules: lithos 14.7.

Red test: tools/tests/test_run_page.py::test_one_changed_word_is_red.

A line in an HTML comment above a block names its file and what is expected; blocks of a page build one project step by step. Numbers that may differ are written `<n>`. Areas U and V plan pages with the same need: one tool for all of them.
