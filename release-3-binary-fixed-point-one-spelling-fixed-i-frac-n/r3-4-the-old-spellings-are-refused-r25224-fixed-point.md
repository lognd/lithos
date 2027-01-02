+++
id = "01MANRGQDCAH9CF5C60FKZX4NF"
title = "R3-4 the old spellings are refused: R25224 fixed_point_spelling, R25223 fixed_width_over_64"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANY4BR1KPYK5MS8T34NXADV"
reporter = "logandapp"
created = "2026-12-25T04:49:30Z"
updated = "2027-01-02T19:43:07Z"
idempotency_key = "designer-r3-4"
labels = ["designer-r3", "standalone", "creates:conformance/lithos/R25224_*/**"]
scope = ["crates/quartzite/quartzite-front/**", "docs/spec/CODES.md", "docs/spec/lithos/04_regolith/4_11_diagnostic_registry.md", "conformance/lithos/R25223_*/**", "conformance/lithos/R25224_*/**", "conformance/lithos/R10201_syntax_unexpected__fixed_fraction_over_width/accept/src/main.qz", "conformance/lithos/R10201_syntax_unexpected__fixed_fraction_over_width/card.md", "conformance/lithos/R10201_syntax_unexpected__fixed_fraction_over_width/expect.toml", "conformance/lithos/R10201_syntax_unexpected__fixed_fraction_over_width/refuse/src/main.qz", "docs/spec/quartzite/1.0/03_numbers.md", "docs/spec/quartzite/1.0/CODES_1_0.tsv", "tools/grammar/check_grammar.py", "crates/regolith/regolith-syntax/tests/corpus.rs"]

[[links]]
kind = "blocked-by"
target = "01MANRGQ66708KYTSVZK3WK6KS"

[[acceptance]]
text = "cases 1, 2, 3, 7 and 8 of 0018_notes/CASES.md stand under conformance and pass on both sides, with the positions given there"
bound = true

[[acceptance]]
text = "the message prints what each reading is and asks which is meant; it offers no edit, and lithos fmt changes nothing"
bound = true

[[acceptance]]
text = "sq and uq with three arguments (a range) are not refused by the new code"
bound = true
+++

Cases 4 to 6 are galena and wait for its front end. Red tests: the five cases.

Standalone: Release 3 of the designer (messages 0018, 0019): binary fixed point has one spelling
