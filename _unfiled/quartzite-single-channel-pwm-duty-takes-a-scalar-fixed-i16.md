+++
id = "01MA2DT5SF3PEN0GEG8YSCPWV1"
title = "quartzite: single-channel Pwm duty takes a scalar fixed<i16,13> (speculative, N14-L480 option A)"
type = "task"
category = "in-progress"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-17T16:36:51Z"
updated = "2026-12-17T16:36:59Z"
scope = ["crates/quartzite/quartzite-mid/**", "conformance/quartzite/**", "examples/quad_fc/**", "changelog.d/**"]

[[acceptance]]
text = "single Pwm .duty(x) accepts fixed<i16,13> with the Duty3 port clamp; pct<u16> constant converted exactly; refusal text speaks of a scalar duty; quad_fc drives motor 4; speculative pending owner ruling"
bound = false
+++
