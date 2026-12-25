+++
id = "01M9YGXPEMCSVXNVZR1CMA8V6B"
title = "E5: smull and smlal rows in the cortex_m4 instructions record"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-16T04:14:14Z"
updated = "2026-12-25T06:41:00Z"
scope = ["examples/**", "conformance/quartzite/**", "crates/quartzite/quartzite-front/tests/**", "crates/quartzite/qz/tests/**", "changelog.d/**", "docs/spec/DECISIONS.md", "docs/spec/quartzite/**"]

[[acceptance]]
text = "the cortex_m4 instructions record (example and g4 fixture, equal) has smull and smlal rows with a cited source and honest verification state"
bound = true

[[acceptance]]
text = "the architecture lookup finds smull and smlal (facts test)"
bound = true

[[acceptance]]
text = "qz build of bldc_esc no longer stops at Q07009 smull; the next stop point is recorded in examples.rs"
bound = true
+++
