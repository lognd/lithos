+++
id = "01MAP53MFKNMXDWB1S3PNQ1WK2"
title = "`min`, `max`, `abs` and `clamp` work in every body, and crossed clamp bounds are refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:32Z"
updated = "2026-12-25T08:29:32Z"
idempotency_key = "plan-1-0-N-034"
aliases = ["plan N-034"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/calls.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/fnlower.rs", "conformance/quartzite/Q25409_clamp_bounds_unproved/**", "crates/quartzite/quartzite-front/src/typer/calls.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50TDQKXJAXDQ5SFVYW8GZ"

[[links]]
kind = "blocked-by"
target = "01MAP529V9F6CSD46XKWD2KWE7"

[[acceptance]]
text = "The case of Q25409 runs on both sides: `clamp(a, -m, m)` is refused, and accepted behind `if m >= 0[m/s^2]`; `abs` of an `i16` is `int<0..=32768>`, and quad_fc limits its four motor values with `clamp`."
bound = false
+++

Part of: The operators on integers and fixed point numbers are complete.

Rules: 3.1; 9.1.

Red test: conformance/quartzite/Q25409_clamp_bounds_unproved.

Codes: Q25409.

fnbody.rs has `min` and `max` for functions; `abs(-32768)` is the trap of C.
