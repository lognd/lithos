+++
id = "01M9VNDQKVE5RMQ4GGGHSDRYMM"
title = "bldc_esc fact set: architecture package, quartzite st package, boot0 strap record"
type = "story"
category = "done"
outcome = "done"
priority = "high"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T01:35:11Z"
updated = "2026-12-25T06:39:23Z"
scope = ["examples/bldc_esc/**", "docs/spec/**", "conformance/**", "crates/quartzite/qz/tests/**", "crates/cuprite/cup/tests/**", "crates/quartzite/**", "docs/using_qz.md", "README.md"]

[[acceptance]]
text = "qz check on examples/bldc_esc raises no Q07009 hardware_absent"
bound = true

[[acceptance]]
text = "spec 14.5.2, 14.5.5, 14.5.8 and 7.19 agree with the example, with a decision row"
bound = true
+++
