+++
id = "01MAP538G4F5T7SW4P71G4C0MN"
title = "Every code that a crate raises says in its own sentence what is wrong and what to write"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP52387CME3BH0T18KQ3AZ6"
reporter = "logandapp"
created = "2026-12-25T08:29:20Z"
updated = "2026-12-25T08:29:20Z"
idempotency_key = "plan-1-0-F-056"
aliases = ["plan F-056"]
labels = ["1.0", "area-f"]
scope = ["docs/spec/CODES.md", "tools/codes_lint.py"]

[[links]]
kind = "blocked-by"
target = "01MAP516KJQ56ETCNCCT8P6ATG"

[[acceptance]]
text = "The list of codes_lint.py is empty and the lint refuses a new raised code without a sentence; each sentence is under 120 characters and names the thing of the program it speaks of."
bound = false
+++

Part of: Every message speaks of this program, shows the line and says what to write.

Rules: lithos 13.11.

Red test: tools/tests::test_codes_lint::every_raised_code_has_a_sentence.

Rulings: F-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

The 85: R00 13, Q25 11, R26 10, Q07 9, Q10 7, M00 6, T50 6, Q03 4, Q34 4, Q43 4, Q88 3, Q37 2, one each of Q06 Q17 Q18 Q45 Q84 R20. An area may write the sentence of its code earlier, with its own ticket.
