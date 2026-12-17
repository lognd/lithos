+++
id = "01MA1AMW52E0P9ND7V5AHRM83T"
title = "R2: general-purpose timer PWM take (tim2, tim3)"
type = "task"
category = "in-progress"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-17T06:22:17Z"
updated = "2026-12-17T06:40:13Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/using_qz.md", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "A GP timer take builds from source, startup writes the clock gate, PSC and ARR and the channel compare, nothing else"
bound = false

[[acceptance]]
text = "Take arguments a GP timer cannot do (break, repeat, center without the cap) are refused by name"
bound = false

[[acceptance]]
text = "Additive IC-QZ change, if any, has a freeze test; the five examples are unchanged"
bound = false
+++

The pwm timer take on a general-purpose timer: clock gate and the 16.1b sequences a GP block gives; refuse by name what the spec leaves open. Decision row N14-L479+ last.
