+++
id = "01MAP4ZTABTMDFJPGTBV9K0DTG"
title = "The answers to 74 first mistakes stand in one file that a test compares"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:27Z"
updated = "2026-12-25T08:27:27Z"
idempotency_key = "plan-1-0-F-051"
aliases = ["plan F-051"]
labels = ["1.0", "area-f", "creates:crates/quartzite/qz/tests/first_mistakes.rs", "creates:crates/quartzite/qz/tests/first_mistakes/edits.tsv", "creates:crates/quartzite/qz/tests/first_mistakes/answers.txt"]
scope = ["crates/quartzite/qz/tests/first_mistakes.rs", "crates/quartzite/qz/tests/first_mistakes/edits.tsv", "crates/quartzite/qz/tests/first_mistakes/answers.txt"]

[[acceptance]]
text = "For each of 74 edits of examples/blinky the file holds the whole output of `qz check`. The test counts the answers without a code (34 today), the wrong programs that are accepted (3 today) and the answers without a fix; the three numbers may only fall."
bound = false
+++

Part of: Every message speaks of this program, shows the line and says what to write.

Rules: lithos 10.1; 13.11.

Red test: qz::first_mistakes::the_answers_are_the_committed_ones.

The edits, what qz says today and what it should say are in plan/area_F/first_mistakes.tsv; copy its columns. Every later ticket on messages changes rows of this file and nothing else.
