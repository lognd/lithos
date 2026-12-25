+++
id = "01MAP553DHCQD36DG2ZDYQ7RVM"
title = "The words of 1.0 are fixed: each row of the table says 1.0, later or foreign, and a test holds the list"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5505M3YX66THCNHZ7VADQ"
reporter = "logandapp"
created = "2026-12-25T08:30:21Z"
updated = "2026-12-25T08:30:21Z"
idempotency_key = "plan-1-0-F-146"
aliases = ["plan F-146"]
labels = ["1.0", "area-f", "creates:tools/grammar/tests/test_keywords_frozen.py"]
scope = ["docs/spec/lithos/registry/keywords.tsv", "tools/grammar/check_keywords.py", "docs/spec/lithos/03_syntax/keywords.md", "tools/grammar/tests/test_keywords_frozen.py"]

[[links]]
kind = "blocked-by"
target = "01MAP5142P62YX4BV4D9CX5MGQ"

[[links]]
kind = "blocked-by"
target = "01MAP550MT39WARD3CNX0RBW8G"

[[acceptance]]
text = "keywords.tsv has a release for each row of quartzite, cuprite and the kernel; no word of 1.0 lacks a meaning; the lists of reserved words, item heads and clause words equal a committed file, and changing one asks for a decision row."
bound = false
+++

Part of: Numbers, truth values and words are settled for 1.0.

Rules: 1.0/00_scope.md X9; lithos 3.2 (word classes).

Red test: tools/grammar/tests::test_keywords_frozen::the_words_are_the_committed_ones.

1,364 rows today. A word used by a later form stays reserved where a name would stand in its way; the rest of the later words are free names.
