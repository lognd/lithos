+++
id = "01M9VAZR937PRSYV0KQHTDRQAG"
title = "qz: read the root manifest keys of examples/bldc_esc and enforce [policy] (M00128)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-14T22:32:47Z"
updated = "2026-12-25T06:38:58Z"
scope = ["crates/**", "examples/**", "changelog.d/**", "docs/spec/DECISIONS.md", "docs/spec/lithos/10_tools/**", "docs/spec/quartzite/00_front/01_first_programs.md"]

[[acceptance]]
text = "a source policy value past its [policy] ceiling is M00128 at the entry; an unwritten key takes the manifest value"
bound = true
+++
