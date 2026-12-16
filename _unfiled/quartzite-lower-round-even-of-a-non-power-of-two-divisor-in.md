+++
id = "01M9Y0Y2B81DYV6KD636KDEP8E"
title = "quartzite: lower round_even of a non-power-of-two divisor in fn bodies"
type = "task"
category = "in-progress"
priority = "medium"
points = 2
reporter = "logandapp"
created = "2026-12-15T23:34:49Z"
updated = "2026-12-16T00:10:57Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/spec/**", "examples/bldc_esc/**", "changelog.d/**"]

[[acceptance]]
text = "fnlower lowers round_even by a divisor that is not a power of two, bit-exact against the exact model"
bound = false

[[acceptance]]
text = "a round_even by a two-word value or divisor still refuses by name"
bound = false
+++
