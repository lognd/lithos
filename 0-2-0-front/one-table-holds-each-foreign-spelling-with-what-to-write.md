+++
id = "01MAP5100PMR45MPC8EPZ4M3ZM"
title = "One table holds each foreign spelling with what to write here, and compiler and grammar page read it"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:06Z"
updated = "2026-12-25T08:28:06Z"
idempotency_key = "plan-1-0-F-071"
aliases = ["plan F-071"]
labels = ["1.0", "area-f", "creates:docs/spec/lithos/registry/spellings.tsv"]
scope = ["crates/regolith/regolith-syntax/src/check.rs", "tools/grammar/step6.py", "tools/grammar/check_grammar.py", "conformance/lithos/R10214_other_language_word", "docs/spec/lithos/registry/spellings.tsv"]

[[acceptance]]
text = "`registry/spellings.tsv` has the columns spelling, position, write, language and code. `if a && b { }` prints R10214 at `&&` with the fix `and` in qz, and check_grammar.py gives the same code and line. A row whose `write` side does not parse fails the lint."
bound = false
+++

Part of: A habit from C, C++, Arduino, Rust or Python is answered with the quartzite form.

Rules: lithos 3.A; quartzite 2.6; N14-L358.

Red test: conformance/lithos/R10214_other_language_word.

Codes: R10214.

Rulings: F-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

step6.py has 17 hand-written predicates; positions of the table: operator, statement start, item start, type, call, unit, comment. The code column holds the old Q103xx number until F-080, so nothing waits for the fold.
