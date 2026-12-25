+++
id = "01MAGQHW356P1P87HD7KCW4P3S"
title = "D1b: duty compare capped at floor(B*counts), Q25513 field-ordered message (duty_writes report line deferred)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-23T05:56:27Z"
updated = "2026-12-25T06:48:02Z"
labels = ["quartzite"]
scope = ["crates/quartzite/quartzite-mid/src/body/duty.rs", "crates/quartzite/quartzite-mid/tests/duty3.rs", "changelog.d/*", "conformance/lithos/differential/qz_g1_noclaims/golden.txt", "conformance/lithos/differential/qz_g1_rename/golden.txt", "conformance/quartzite/_fixtures/differential/esc_noclaims/golden.txt", "crates/quartzite/qz/tests/differential.rs"]

[[acceptance]]
text = "Stored duty compare is min(nearest(m*counts/den), floor(B*counts)) with B=min(max,100%), exact (33.37% over 1000 counts stores 333; max 0% legal); Q25513 from mid names duty or Duty3.a/b/c, the interval, the bound min(max,100%) and the fix .to(Duty, .round, .sat), one diagnostic listing every violating field in channel order; plain Pwm3 Duty3 fields with an unproven interval are refused."
bound = true
+++
