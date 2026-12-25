+++
id = "01M9WQFX6NAVXKP8JYYDJ88BTH"
title = "quartzite front: read and carry unmodelled, require, progress, variant, supervise window (W8)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-15T11:30:34Z"
updated = "2026-12-25T06:39:40Z"
scope = ["crates/quartzite/quartzite-front/**", "crates/quartzite/qz/**", "crates/quartzite/quartzite-mid/**", "conformance/quartzite/**", "examples/bldc_esc/**", "docs/spec_review/**", "changelog.d/**", "examples/blinky/pkgs/lib.st/iwdg_v1.qzp"]

[[acceptance]]
text = "unmodelled (task body and top level), require, progress, variant and the supervise window clause are read, checked and carried by the front"
bound = true

[[acceptance]]
text = "qz build of examples/bldc_esc stops at the next unbuilt construct, asserted in examples.rs"
bound = true
+++
