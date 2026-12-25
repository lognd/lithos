+++
id = "01M9XHQ8ZFJVMM2HJAY92FXZQ6"
title = "quartzite mid: carry typed fn items, evaluate .to consts (fixed<i32, 31>), step 2b"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-15T19:08:58Z"
updated = "2026-12-25T06:40:13Z"
scope = ["crates/quartzite/quartzite-front/**", "crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/tests/**", "docs/spec/DECISIONS.md", "docs/spec/quartzite/**", "docs/notes/**", "examples/bldc_esc/**", "conformance/quartzite/**"]

[[acceptance]]
text = "given the bldc_esc prelude, when the front reads it, then the two fixed<i32, 31> consts are evaluated to their hand-verified mantissas"
bound = true

[[acceptance]]
text = "given a typed fn and an untyped or not-built fn, when the mid builds the graph, then the typed one is carried and reported and the other is refused at its line"
bound = true

[[acceptance]]
text = "given the bldc_esc example, when qz builds it, then the build stops honestly at the first shared item"
bound = true
+++
