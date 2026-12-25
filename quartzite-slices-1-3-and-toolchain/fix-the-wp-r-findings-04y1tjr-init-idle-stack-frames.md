+++
id = "01M9R9BRS0TGJYH5BBTEXHAJAM"
title = "Fix the WP-R findings (~04Y1TJR): init/idle/stack/frames refusals, non-Unicode args, member paths, package names, tests/ depth, atomic artifact set, user errors as defects, blind-walk messages"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 8
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T18:06:40Z"
updated = "2026-12-25T06:38:28Z"
scope = ["crates/quartzite/qz/**", "crates/quartzite/quartzite-mid/**", "crates/quartzite/quartzite-front/**", "crates/lithos/magnetite/**", "crates/lithos/lithos-io/**", "crates/regolith/regolith-diag/**", "docs/spec/**", "changelog.d/**", "Cargo.lock"]

[[links]]
kind = "blocked-by"
target = "01M9R802D8X6EJEP8V204Y1TJR"

[[acceptance]]
text = "Given each finding of docs/spec_review/04Y1TJR/findings.md fixed here, when cargo test -j 2 -p qz --test wp_r_findings runs, then every row passes (each was red first)"
bound = true

[[acceptance]]
text = "Given the touched crates, when cargo test -j 2 -p qz -p quartzite-mid -p quartzite-front -p magnetite -p lithos-io runs, then every test passes"
bound = true
+++
