+++
id = "01M9VAZR937PRSYV0KQHTDRQAG"
title = "qz: read the root manifest keys of examples/bldc_esc and enforce [policy] (M00128)"
type = "task"
category = "in-progress"
priority = "medium"
reporter = "logandapp"
created = "2026-12-14T22:32:47Z"
updated = "2026-12-14T22:33:18Z"
scope = ["crates/**", "examples/**", "changelog.d/**", "docs/spec/DECISIONS.md", "docs/spec/lithos/10_tools/**"]

[[acceptance]]
text = "a source policy value past its [policy] ceiling is M00128 at the entry; an unwritten key takes the manifest value"
bound = false
+++
