+++
id = "01MAP514N0ZHKRB5XWXVTDFRRP"
title = "The longest masked section of each context is counted in the machine code too"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50JX8NDF89T86HA0VQRFW"
reporter = "logandapp"
created = "2026-12-25T08:28:11Z"
updated = "2026-12-25T08:28:11Z"
idempotency_key = "plan-1-0-B-093"
aliases = ["plan B-093"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emit/tests/longest.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/cost.rs", "crates/quartzite/quartzite-mid/src/body/latest.rs", "crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/qz/src/source.rs", "crates/quartzite/quartzite-emit/tests/longest.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZDRT3NP6K7EHBC21BZGM"

[[links]]
kind = "blocked-by"
target = "01MAP50MDS21025A0CWXPGRMAY"

[[acceptance]]
text = "Each stretch from the raise of a mask to its restore is a row of the record with owner, level and longest time, those of tick and dispatcher among them. A `lock` body is held against its budget with this count, Q64501 keeps its place and text, and the estimate of body/cost.rs is gone."
bound = false
+++

Part of: The record of an image is complete, and time, stack and sizes are computed from it.

Rules: 21.3; 27.4.

Red test: quartzite-emit::longest::a_lock_body_has_the_time_of_its_instructions.

cost.rs counts loads and stores of stack slots that no longer exist after ~XPGRMAY (B-033). The check moves behind the back end: the span of the `lock` has to travel with the section. C-063 and the solver of response times read these rows.
