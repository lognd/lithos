+++
id = "01M9VETXD42MB6N5YTDA3EC7MK"
title = "grammar gate: fix the findings and make it blocking; R25407 -> R25416 in quartzite s11"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-14T23:40:03Z"
updated = "2026-12-25T06:39:09Z"
scope = [".github/workflows/ci.yml", "conformance/lithos/R25415_interval_half_open_quantity/**", "conformance/quartzite/_examples/valid/app_g_113.qz", "docs/spec/**", "tools/grammar/**"]

[[acceptance]]
text = "given the specification and the conformance corpus, when the grammar gate runs against the empty baseline, then it exits 0 with no new failure"
bound = true
+++
