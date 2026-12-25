+++
id = "01M9YDTA8E92TQ2KK3PA48ERTN"
title = "F3: a Duty3 written to a Saturating<Pwm3> group sets the two-bool face"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-16T03:19:58Z"
updated = "2026-12-25T06:40:56Z"
scope = ["crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/tests/**", "changelog.d/**", "docs/spec/DECISIONS.md", "docs/spec/quartzite/01_core_language/s05_logic_levels_polarity_pins_and_ports.md"]

[[acceptance]]
text = "a Duty3 value (a call result of a built fn or a name bound to one) written by pwm.duty(..) commit to a Saturating<Pwm3> group stores one compare value per channel, each the nearest count (tie up) of the duty clamped to 0..=max, equal to the exact value on boundary vectors"
bound = true

[[acceptance]]
text = "the clamp bound is rounded toward the inside of 0..=max and a 100 percent bound gives reload plus one (rule 6)"
bound = true

[[acceptance]]
text = "the port face is two one-byte items set to 1 both when any channel was clamped and 0 both otherwise, after the last store (N14-L445, rule 11b), and a pid of the next release reads it"
bound = true

[[acceptance]]
text = "a Duty3 whose fields do not carry a ratio scale, a group of other than three channels, or a compare that leaves one word is refused by name"
bound = true

[[acceptance]]
text = "PwmBind.max reaches lowering through IC-QZ (additive bump, freeze test, DECISIONS row N14-L461) and the qz build stop point is recorded"
bound = true
+++
