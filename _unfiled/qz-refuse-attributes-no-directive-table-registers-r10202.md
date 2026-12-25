+++
id = "01M9TZ2165TAYN3PXX4FCAB9AP"
title = "qz: refuse attributes no directive table registers (R10202)"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-14T19:04:19Z"
updated = "2026-12-25T06:38:48Z"
scope = ["crates/regolith/regolith-syntax/**", "crates/quartzite/quartzite-front/**", "crates/quartzite/qz/**", "docs/using_qz.md", "changelog.d/**"]

[[acceptance]]
text = "An attribute in neither table of lithos 3.2.2, on any item of a program or tests source, is R10202 directive_unknown from qz check"
bound = true
+++

lithos 3.2.2 per-language registry (N14-L262) is closed; qz accepted any attribute on a test item and discarded the lowering findings.
