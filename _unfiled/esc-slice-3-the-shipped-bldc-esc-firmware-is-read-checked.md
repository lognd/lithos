+++
id = "01M9VS89NNTMV1SQWRPCZ5VG5N"
title = "ESC slice 3: the shipped bldc_esc firmware is read, checked and built"
type = "story"
category = "todo"
priority = "medium"
points = 8
reporter = "logandapp"
created = "2026-12-15T02:42:07Z"
updated = "2026-12-15T02:44:26Z"
persona = "firmware author using lithos"
capability = "check and build the shipped bldc_esc example with qz"
outcome_text = "the second example is a template that works, not only reads"
idempotency_key = "esc-slice3-story"

[[acceptance]]
text = "Given the shipped examples/bldc_esc workspace, when qz build runs on it, then it produces a verified image"
bound = false
+++
