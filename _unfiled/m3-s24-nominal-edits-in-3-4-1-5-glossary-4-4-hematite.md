+++
id = "01MA67QTZQPJZ6EBRF7HRN7NAY"
title = "M3: S24 .nominal edits in 3.4, 1.5, GLOSSARY, 4.4, hematite (rulings R-7, R25420 nominal_on_exact_value)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
parent = "01MANYAGJJYZH1G1E3HJ7D7DYQ"
reporter = "logandapp"
created = "2026-12-19T04:07:41Z"
updated = "2026-12-25T06:47:09Z"
idempotency_key = "plan-2026-12-19-M3"
scope = ["docs/spec/lithos/03_syntax/3_4_quantities.md", "docs/spec/lithos/03_syntax/1_5_words_met_early.md", "docs/spec/GLOSSARY.md", "docs/spec/lithos/04_regolith/4_4_affine_engine_and_two_bounds.md", "docs/spec/hematite/HEMATITE_SPEC.md", "docs/spec/lithos/01_overview/1_5_words_met_early.md"]

[[links]]
kind = "blocked-by"
target = "01MA61CNKK567Q9SSTT8MGSG7C"

[[acceptance]]
text = "S24 edits 1 to 4 carry the data-flow rule and R25420 nominal_on_exact_value"
bound = true

[[acceptance]]
text = "the three .nominal definitions are identical"
bound = true

[[acceptance]]
text = "examples 10.0075mm, 9.9925mm, 7.95mm stated"
bound = true

[[acceptance]]
text = "gates.py shows no new rc=1"
bound = true
+++

Plan: docs/notes/MIXED_PRECISION_RULINGS_2026-12-19.md section 5. Depends on: M0 ~8MGSG7C (done). Needs cargo: no (python gates only: python -I tools/gates.py docs/spec --conformance conformance --allow-missing; do not claim other gates passed). Never use bare codes: write Q25505 fixed_scales_mixed style. (M3). Rulings R-7 (N14-L765). No dependency on the open R-5 flag. Keep the plain-exact-constant line: its .nominal is the written value.
