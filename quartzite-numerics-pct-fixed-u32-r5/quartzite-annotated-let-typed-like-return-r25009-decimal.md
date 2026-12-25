+++
id = "01MA2VCJ0SXYHK2JM7JKGQE6AM"
title = "quartzite: annotated let typed like return (R25009 decimal product stored) and Q11 ranged pct<u16, 0%..=100%> with Duty and the exhaustive mixed-precision table"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-17T20:34:05Z"
updated = "2026-12-25T06:43:01Z"
scope = ["crates/quartzite/quartzite-front/**", "crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/tests/**", "conformance/quartzite/**", "docs/spec/CODES.md", "docs/spec/DECISIONS.md", "docs/spec/quartzite/**", "conformance/lithos/R25001_narrowing_without_mode__pct_into_*/**"]

[[acceptance]]
text = "annotated let typed and refused like return; case R25009_fixed_precision_lost__decimal_product_stored in FN_CASES"
bound = true

[[acceptance]]
text = "pct<u16, 0%..=100%> and Duty: static bound, Pwm.duty interval check, exhaustive mixed width/sign/scale/range table with tests, every pairing exact or coded refusal"
bound = true
+++
