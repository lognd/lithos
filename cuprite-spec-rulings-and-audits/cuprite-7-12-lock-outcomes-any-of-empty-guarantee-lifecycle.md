+++
id = "01MA5BWYD9ZENFVFFY0507AT67"
title = "cuprite 7.12: lock outcomes, any_of empty guarantee, lifecycle defaults (audit CA1)"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAJB7YH9ZP964FEN2BM20"
reporter = "logandapp"
created = "2026-12-18T20:01:08Z"
updated = "2026-12-25T06:45:27Z"
labels = ["creates:conformance/cuprite/C53503_lifecycle_refused__*/**", "creates:conformance/cuprite/C53124_any_of_guarantee_empty*/**", "creates:conformance/lithos/M00101_lock_mismatch__*/**"]
scope = ["docs/spec/cuprite/7_12_netlist_demand_select.md", "conformance/cuprite/C53503_lifecycle_refused/**", "conformance/cuprite/C53501_at_risk/**", "conformance/cuprite/C53503_lifecycle_refused__*/**", "conformance/cuprite/C53124_any_of_guarantee_empty*/**", "conformance/lithos/M00101_lock_mismatch__*/**", "conformance/cuprite/_examples/invalid/7_12_select_facet_mismatch.cup", "conformance/cuprite/_examples/index.toml"]

[[acceptance]]
text = "7_12 l.43, Locking row, swap row 1, Naming row, u5 comment, Alternates, any_of sentence and Lifecycle paragraph carry the CUPRITE_AUDIT rulings VB1 VB2 VB3 VB4 text"
bound = true

[[acceptance]]
text = "conformance cases for C53124, C53503 default and policy variants, C53501 report-level, M00101 relock_required, phys_changed, relocked exist and pass the grammar gate"
bound = true

[[acceptance]]
text = "pre-land spec gates (codes lint, index, links, ascii, keywords, conformance lint, gates, grammar) pass"
bound = true
+++
