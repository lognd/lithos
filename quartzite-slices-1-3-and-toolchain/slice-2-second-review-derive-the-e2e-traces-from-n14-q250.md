+++
id = "01M9QTSDB4XG9BKWNK4G1W6MVX"
title = "Slice 2 second review: derive the e2e traces from N14-Q250, fix the five WP-Q findings, Q34018 stage, stale baseline"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T13:51:59Z"
updated = "2026-12-25T06:37:42Z"
idempotency_key = "slice2-wp-q-review2"
labels = ["no-story"]
scope = ["crates/**", "conformance/quartzite/**", "changelog.d/**", "docs/notes/**", "docs/spec/**", "docs/spec_review/**", "frob-baseline.toml", "design/**"]

[[acceptance]]
text = "Given rows 97, 98, 49, 99, 100 and 87, when cargo test -p qz --test source runs, then all pass with the fixed findings (gate before first startup sequence, no unledgered pwr write, cache: required, region to its hi, unchecked list derived)"
bound = true

[[acceptance]]
text = "Given the whole workspace, when cargo test --workspace, clippy -D warnings, fmt --check and cargo deny run, then each passes"
bound = true
+++

Independent second review of ~MSXBHS6 (slice 2 WP-Q). no-story: a review and fix task of landed slice 2 work, which has no parent story (as ~MSXBHS6).
