+++
id = "01MA5CAW4K6V2GF58MFVPD5JA3"
title = "Cuprite audit CA2: 7_20 refdes v0 and Export rules split (VB2, NB1)"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAJB7YH9ZP964FEN2BM20"
reporter = "logandapp"
created = "2026-12-18T20:08:44Z"
updated = "2026-12-25T06:45:30Z"
labels = ["creates:conformance/cuprite/export_refdes__worked_example/**", "creates:conformance/cuprite/C53120_refdes_conflict__declared_accept/**"]
scope = ["docs/spec/cuprite/7_20_interchange.md", "conformance/cuprite/export_refdes__worked_example/**", "conformance/cuprite/C53120_refdes_conflict__declared_accept/**", "conformance/cuprite/reports/export_refdes_worked_example/card.md", "conformance/cuprite/reports/export_refdes_worked_example/expect_report.txt", "conformance/cuprite/reports/export_refdes_worked_example/src/psu.cup"]

[[acceptance]]
text = "7_20 refdes line says v0 citing N14-C149"
bound = true

[[acceptance]]
text = "Paths-table cell split into Export rules R1-R10 verbatim plus worked example"
bound = true

[[acceptance]]
text = "Golden and declared_accept cases pass the grammar gate"
bound = true

[[acceptance]]
text = "Pre-land spec gates pass"
bound = true
+++
