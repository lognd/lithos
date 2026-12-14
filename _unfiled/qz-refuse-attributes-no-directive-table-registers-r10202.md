+++
id = "01M9TZ2165TAYN3PXX4FCAB9AP"
title = "qz: refuse attributes no directive table registers (R10202)"
type = "bug"
category = "in-progress"
priority = "medium"
reporter = "logandapp"
created = "2026-12-14T19:04:19Z"
updated = "2026-12-14T19:04:22Z"
scope = ["crates/regolith/regolith-syntax/**", "crates/quartzite/quartzite-front/**", "crates/quartzite/qz/**", "docs/using_qz.md", "changelog.d/**"]

[[acceptance]]
text = "An attribute in neither table of lithos 3.2.2, on any item of a program or tests source, is R10202 directive_unknown from qz check"
bound = false
+++

lithos 3.2.2 per-language registry (N14-L262) is closed; qz accepted any attribute on a test item and discarded the lowering findings.
