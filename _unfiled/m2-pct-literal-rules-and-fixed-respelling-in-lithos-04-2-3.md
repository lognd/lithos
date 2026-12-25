+++
id = "01MA67QV8H0R45WKHWFMHJVYBP"
title = "M2: pct literal rules and fixed<> respelling in lithos 04_2_3, 02_3_1 and using_qz (pct rows only)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-19T04:07:41Z"
updated = "2026-12-25T06:47:11Z"
idempotency_key = "plan-2026-12-19-M2"
scope = ["docs/spec/lithos/03_syntax/04_2_3_literals_and_unit_position.md", "docs/spec/lithos/03_syntax/02_3_1_rules.md", "docs/spec/quartzite/00_front/using_qz.md", "docs/spec/quartzite/01_core_language/s02_lexical_structure_grammar_discipline_names_vocab/04_2_3_literals_and_unit_position.md", "docs/spec/quartzite/01_core_language/s03_basic_types_void_noreturn_integers/02_3_1_rules.md", "docs/using_qz.md"]

[[links]]
kind = "blocked-by"
target = "01MA61CNKK567Q9SSTT8MGSG7C"

[[acceptance]]
text = "percent-literal exception sentence and the 3-row literal table (69%, 69.0%, 69.00%) present"
bound = true

[[acceptance]]
text = "fixed<> spellings respelled"
bound = true

[[acceptance]]
text = "numeric-types-this-qz-builds table lists pct rows with built / not built per row"
bound = true

[[acceptance]]
text = "gates.py shows no new rc=1"
bound = true
+++

Plan: docs/notes/MIXED_PRECISION_RULINGS_2026-12-19.md section 5. Depends on: M0 ~8MGSG7C (done). Needs cargo: no (python gates only: python -I tools/gates.py docs/spec --conformance conformance --allow-missing; do not claim other gates passed). Never use bare codes: write Q25505 fixed_scales_mixed style. (M2). Rulings R-1, R-2, R-4, R-8 (pct parts). Verify exact paths first (04_2_3_literals_and_unit_position.md, 02_3_1_rules.md, using_qz.md). The A15 table rows for sq/uq mixed pairings are DEFERRED until Logan rules on open flag 1 (R-5 sq scale divergence, Q25505 fixed_scales_mixed on sq); write pct rows only and mark sq rows 'pending R-5'.
