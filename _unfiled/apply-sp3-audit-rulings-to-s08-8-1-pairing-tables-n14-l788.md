+++
id = "01MA6XQSXG0KW8FXW3T2VYAZVF"
title = "Apply SP3 audit rulings to s08 8.1 pairing tables, N14-L788, CODES and mirrors"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-19T10:32:08Z"
updated = "2026-12-25T06:47:38Z"
scope = ["docs/spec/DECISIONS.md", "docs/spec/CODES.md", "docs/spec/quartzite/**", "docs/spec/lithos/04_regolith/4_11_diagnostic_registry.md"]

[[acceptance]]
text = "s08 8.1 and 8.1.1 carry the SP3 rulings (W2b, PCTI, division words, sign origin, quotient, store and to tables); DECISIONS has row N14-L788 listing provisional items; CODES.md and s32/s03/s05 mirrors agree; python -I tools/codes_lint.py docs/spec passes"
bound = true
+++
