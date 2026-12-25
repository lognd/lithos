+++
id = "01MAP516KJQ56ETCNCCT8P6ATG"
title = "The codes of grammar, names and first types have a sentence of their own, and the rest is counted"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:13Z"
updated = "2026-12-25T08:28:13Z"
idempotency_key = "plan-1-0-F-055"
aliases = ["plan F-055"]
labels = ["1.0", "area-f"]
scope = ["docs/spec/CODES.md", "tools/codes_lint.py", "tools/tests", "crates/regolith/regolith-diag/src/registry.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZWGKGFE6REDFCFWEANM2"

[[acceptance]]
text = "The 33 raised codes of R101, R102, Q203 and R25 without a `template:` in CODES.md have one that names what is wrong and what to write; codes_lint.py lists the other raised codes without one (85), and CI fails when that list grows."
bound = false
+++

Part of: Every message speaks of this program, shows the line and says what to write.

Rules: lithos 13.11.

Red test: tools/tests::test_codes_lint::a_raised_code_without_a_sentence_is_counted.

Rulings: F-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

118 of the 192 codes that crates raise print the rule text. The meaning cell stays; the quoted `template:` beside it is what the printer uses. A code retired by F-Q2 needs none.
