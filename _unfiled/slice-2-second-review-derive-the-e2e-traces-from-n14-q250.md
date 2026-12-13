+++
id = "01M9QTSDB4XG9BKWNK4G1W6MVX"
title = "Slice 2 second review: derive the e2e traces from N14-Q250, fix the five WP-Q findings, Q34018 stage, stale baseline"
type = "task"
category = "in-progress"
priority = "medium"
points = 5
reporter = "logandapp"
created = "2026-12-13T13:51:59Z"
updated = "2026-12-13T13:52:05Z"
idempotency_key = "slice2-wp-q-review2"
scope = ["crates/**", "conformance/quartzite/**", "changelog.d/**", "docs/notes/**", "docs/spec/**", "docs/spec_review/**", "frob-baseline.toml", "design/**"]

[[acceptance]]
text = "Given rows 97, 98, 49, 99, 100 and 87, when cargo test -p qz --test source runs, then all pass with the fixed findings (gate before first startup sequence, no unledgered pwr write, cache: required, region to its hi, unchecked list derived)"
bound = false

[[acceptance]]
text = "Given the whole workspace, when cargo test --workspace, clippy -D warnings, fmt --check and cargo deny run, then each passes"
bound = false
+++

Independent second review of ~MSXBHS6.
