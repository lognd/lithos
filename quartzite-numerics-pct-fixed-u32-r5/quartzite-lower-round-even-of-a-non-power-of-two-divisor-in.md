+++
id = "01M9Y0Y2B81DYV6KD636KDEP8E"
title = "quartzite: lower round_even of a non-power-of-two divisor in fn bodies"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-15T23:34:49Z"
updated = "2026-12-25T06:40:34Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/spec/**", "examples/bldc_esc/**", "changelog.d/**"]

[[acceptance]]
text = "fnlower lowers round_even by a divisor that is not a power of two, bit-exact against the exact model"
bound = true

[[acceptance]]
text = "a round_even by a two-word value or divisor still refuses by name"
bound = true
+++
