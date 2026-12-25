+++
id = "01MAP563M815F4QJNSBXQBVCJZ"
title = "A comparison whose answer the ranges already give is refused"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54Y79XVNXGFS6H1HQ1S4F"
reporter = "logandapp"
created = "2026-12-25T08:30:53Z"
updated = "2026-12-25T08:30:53Z"
idempotency_key = "plan-1-0-N-038"
aliases = ["plan N-038"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/mod.rs"]
scope = ["conformance/quartzite/Q29901_lint_decided_compare/**", "crates/quartzite/quartzite-front/src/typer/mod.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP529V9F6CSD46XKWD2KWE7"

[[acceptance]]
text = "`t < 0` on a `u12` is Q29901 and prints the range of `t`; a comparison of two constants is not refused; the attribute `allow` with its reason lifts it for one item."
bound = false
+++

Part of: The operators on integers and fixed point numbers are complete.

Rules: 4.2; 27.5.

Red test: conformance/quartzite/Q29901_lint_decided_compare.

Codes: Q29901.

Today `u8 >= 0` is accepted. Exclude constants, or a configuration `if N > 0` becomes an error.
