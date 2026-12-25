+++
id = "01MA5CJ1RDSV3TX4M50P34SRCY"
title = "CA3: barrier rows read unproved: mechanical (VB6)"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAJB7YH9ZP964FEN2BM20"
reporter = "logandapp"
created = "2026-12-18T20:12:39Z"
updated = "2026-12-25T06:45:34Z"
labels = ["creates:conformance/cuprite/reports/barrier_unproved_mechanical*/**", "creates:changelog.d/**"]
scope = ["docs/spec/cuprite/7_7_reference_layer.md", "conformance/cuprite/reports/barrier_unproved_mechanical*/**", "changelog.d/**"]

[[acceptance]]
text = "7_7 l.30 reads unproved: mechanical and l.24 states mechanical is not a waiver slug in v0 (N14-C184)"
bound = true

[[acceptance]]
text = "report cases barrier_unproved_mechanical and __waiver_refused exist and pass the grammar gate"
bound = true

[[acceptance]]
text = "pre-land spec gates pass"
bound = true
+++
