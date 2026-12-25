+++
id = "01MAP55X0J4D0PGJM1ENBAZM4B"
title = "A code or a form of numbers that is not in 1.0 is refused by name and stands on the page Later"
type = "chore"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54Y79XVNXGFS6H1HQ1S4F"
reporter = "logandapp"
created = "2026-12-25T08:30:47Z"
updated = "2026-12-25T08:30:47Z"
idempotency_key = "plan-1-0-N-065"
aliases = ["plan N-065"]
labels = ["1.0", "area-n"]
scope = ["docs/spec/CODES.md", "conformance/quartzite/Q25305_duration_runtime_slash*/**", "conformance/quartzite/Q06107_timer_period_unreachable/**", "conformance/quartzite/Q43012_*/**", "conformance/quartzite/Q44101_*/**", "conformance/quartzite/Q33601_commit_group_split*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP50H3SQBRJJ06D6X7EW79C"

[[links]]
kind = "blocked-by"
target = "01MAP5142P62YX4BV4D9CX5MGQ"

[[acceptance]]
text = "The 88 codes of this area with the verdict 1.x, later or retire have that tier in CODES.md and stand in no crate source of quartzite; `wrapping u16`, `vec<f32, 3>`, `f64`, `flags` and `x.assume(..)` are each refused with one sentence that says so."
bound = false
+++

Part of: The rules of numbers are frozen, tested by machines and written once.

Rules: 32; 2.6.

Red test: quartzite-front::typer::reserved_number_forms_are_named.

A program of 1.0 must keep its meaning in 1.x: a word that comes later may not be a free name now.
