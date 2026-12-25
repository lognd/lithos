+++
id = "01MAP50JMGEZ0GM4DQMYD909GG"
title = "One lowering turns the typed body into LIR, for a task as for a function"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:27:52Z"
updated = "2026-12-25T08:27:52Z"
idempotency_key = "plan-1-0-N-014"
aliases = ["plan N-014"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-mid/src/body/fnlower.rs", "crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/quartzite-mid/tests/fnlower.rs", "crates/quartzite/quartzite-front/src/items/fneval.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50HSMVKT38Q9Q848R6AEY"

[[acceptance]]
text = "10,000 random typed bodies give in the LIR interpreter the value that items/fneval.rs computes exactly, and the LIR text of `clarke_park`, `inv_park` and `svm` of bldc_esc is the text of today."
bound = false
+++

Part of: Every expression is read once, typed once and lowered once.

Rules: 3.1; 8.1.

Red test: quartzite-mid::fnlower::random_bodies_equal_the_exact_value.

Start from fnlower.rs (i32 and i64 nodes by range); body/mod.rs makes every number an i32. The random bodies are the seed of the nightly generator of one million programs.
