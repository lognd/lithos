+++
id = "01MA2DT5SF3PEN0GEG8YSCPWV1"
title = "quartzite: single-channel Pwm duty takes a scalar fixed<i16,13> (speculative, N14-L480 option A)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-17T16:36:51Z"
updated = "2026-12-25T06:42:41Z"
labels = ["creates:docs/spec/DECISIONS.md", "creates:conformance/lithos/R25001_narrowing_without_mode__scalar_duty_single_channel/**", "creates:crates/quartzite/qz/tests/**"]
scope = ["crates/quartzite/quartzite-mid/**", "conformance/quartzite/**", "examples/quad_fc/**", "changelog.d/**", "docs/spec/DECISIONS.md", "conformance/lithos/R25001_narrowing_without_mode__scalar_duty_single_channel/**", "crates/quartzite/qz/tests/**"]

[[acceptance]]
text = "single Pwm .duty(x) accepts fixed<i16,13> with the Duty3 port clamp; pct<u16> constant converted exactly; refusal text speaks of a scalar duty; quad_fc drives motor 4; speculative pending owner ruling"
bound = true
+++
