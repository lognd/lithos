+++
id = "01MA4XPF0SKR5FYSFA562E4EQP"
title = "float and width kernel cases with a run-or-pending qz harness"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAGY7404HZ50B42FNR0SC"
reporter = "logandapp"
created = "2026-12-18T15:52:55Z"
updated = "2026-12-25T06:44:55Z"
labels = ["creates:crates/quartzite/qz/tests/numeric_cases.rs"]
scope = ["crates/quartzite/qz/tests/numeric_cases.rs", "conformance/lithos/R25506_float_equality*/**", "conformance/lithos/R25502_float_class_implicit*/**", "conformance/lithos/R25503_float_class_crossing*/**", "conformance/lithos/R25101_intermediate_over_64*/**", "conformance/lithos/R25104_intermediate_over_budget*/**"]

[[acceptance]]
text = "R25506 float_equality, R25502 float_class_implicit, R25503 float_class_crossing, R25101 intermediate_over_64 and R25104 intermediate_over_budget have live refuse/accept cases; a new qz test runs each case through qz check, with built codes green and unbuilt codes in an ignored red-until list; the well-formedness test is green."
bound = true
+++
