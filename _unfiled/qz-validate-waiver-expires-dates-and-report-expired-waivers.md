+++
id = "01M9V0594B9GTG285YK1BS3E59"
title = "qz: validate waiver expires dates and report expired waivers (R25904)"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
reporter = "logandapp"
created = "2026-12-14T19:23:34Z"
updated = "2026-12-14T19:33:48Z"
scope = ["crates/quartzite/quartzite-front/**", "crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/**", "conformance/**", "examples/blinky/**", "docs/using_qz.md", "docs/spec/DECISIONS.md", "changelog.d/**", "crates/regolith/regolith-diag/**"]

[[acceptance]]
text = "An expires that is not a calendar date is Q10211 and a past one is an R25904 report with exit 0, from qz check"
bound = true
+++
