+++
id = "01MA32KR19V00CRXFGFZKFW5V3"
title = "differential cases: quartzite runner byte-compare plus golden image hash, fail closed"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
reporter = "logandapp"
created = "2026-12-17T22:40:20Z"
updated = "2026-12-17T23:35:15Z"
scope = ["conformance/quartzite/_fixtures/differential/esc_noclaims/golden.txt", "crates/lithos/lithos-conformance/src/differential.rs", "crates/lithos/lithos-conformance/src/image.rs", "crates/lithos/lithos-conformance/src/lib.rs", "crates/lithos/lithos-conformance/src/runner.rs", "crates/lithos/lithos-conformance/tests/differential.rs", "crates/quartzite/qz/Cargo.toml", "crates/quartzite/qz/tests/differential.rs"]

[[acceptance]]
text = "given a differential workspace, when b/ or the golden differs or the golden is missing, then the runner fails closed"
bound = true
+++
