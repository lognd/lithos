+++
id = "01M9Y4QTQBSM91QGVP5C0KT9TD"
title = "galena: five stub cases, convert the feasible"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAGY7404HZ50B42FNR0SC"
reporter = "logandapp"
created = "2026-12-16T00:41:19Z"
updated = "2026-12-25T06:40:41Z"
labels = ["creates:crates/lithos/lithos-conformance/tests/corpus.rs", "creates:changelog.d/**"]
scope = ["conformance/galena/**", "crates/lithos/lithos-conformance/tests/corpus.rs", "changelog.d/**"]

[[acceptance]]
text = "Given the D30 galena stubs, when converted, then the three feasible are full cases that lint and the two others stay stubs"
bound = true

[[acceptance]]
text = "Given the G70301 cases, when read, then off_check_refuted carries its cause word as the witness field"
bound = true
+++
