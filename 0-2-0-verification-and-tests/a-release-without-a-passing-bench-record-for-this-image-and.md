+++
id = "01MAP51BEY3CAHPDWXNEV7XG5F"
title = "A release without a passing bench record for this image and this board is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:18Z"
updated = "2026-12-25T08:28:18Z"
idempotency_key = "plan-1-0-V-113"
aliases = ["plan V-113"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/src/release.rs", "creates:crates/quartzite/qz/src/bench.rs", "creates:crates/quartzite/qz/tests/release.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/policy.rs", "crates/quartzite/qz/src/release.rs", "crates/quartzite/qz/src/bench.rs", "crates/quartzite/qz/tests/release.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZZ1XCVWQW92G7W8XC73V"

[[links]]
kind = "blocked-by"
target = "01MAP5180PDRGW5V63R8CYHRMX"

[[acceptance]]
text = "With no record, a failed step, or a record for another image or netlist hash the row `brought up on a board` is open or failed, the release is R26343 and says what is missing. `release.bench: optional assumed(..)` lets the release pass as a counted waiver, and the first line of the report then says that no board ever ran it."
bound = false
+++

Part of: A release is complete or refused.

Rules: 28.4; 27.5.

Red test: qz::release::a_release_without_a_bench_record_is_refused.

Rulings: V-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

A record is found by its two hashes, not by its file name. A failed record for this image refuses the release also when a waiver stands: a run that failed is never waived.
