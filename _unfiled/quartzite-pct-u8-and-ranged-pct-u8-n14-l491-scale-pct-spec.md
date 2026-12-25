+++
id = "01MA3HWTDS1B6VQB3A1B3SS2HD"
title = "quartzite: pct<u8> and ranged pct<u8> (N14-L491 scale), pct spec gaps note"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-18T03:07:26Z"
updated = "2026-12-25T06:43:32Z"
labels = ["creates:docs/spec/DECISIONS.md", "creates:docs/spec/CODES.md", "creates:docs/spec/quartzite/02_numerics_and_measurement/s08_scaled_numbers.md"]
scope = ["crates/quartzite/quartzite-front/**", "crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/**", "changelog.d/**", "conformance/quartzite/Q2551*/**", "conformance/quartzite/Q25505*/**", "docs/spec/DECISIONS.md", "docs/spec/CODES.md", "docs/spec/quartzite/02_numerics_and_measurement/s08_scaled_numbers.md"]

[[acceptance]]
text = "pct<u8> and pct<u8, lo%..=hi%> follow the N14-L491 scale (1% per count); every pairing exact or coded refusal (nextest pct_pairs_follow_the_section_8_table)"
bound = true
+++
