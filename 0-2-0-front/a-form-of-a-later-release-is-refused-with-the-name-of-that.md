+++
id = "01MAP5142P62YX4BV4D9CX5MGQ"
title = "A form of a later release is refused with the name of that release"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:10Z"
updated = "2026-12-25T08:28:10Z"
idempotency_key = "plan-1-0-F-079"
aliases = ["plan F-079"]
labels = ["1.0", "area-f", "creates:docs/spec/lithos/registry/later_forms.tsv"]
scope = ["crates/regolith/regolith-syntax/src/check.rs", "conformance/lithos/R10213_construct_not_in_tier", "docs/spec/lithos/registry/later_forms.tsv"]

[[links]]
kind = "blocked-by"
target = "01MAP5100PMR45MPC8EPZ4M3ZM"

[[acceptance]]
text = "A table lists each form that is `1.x` or `later` with its first word. `x |> f($)`, `at angle 30deg`, `anytime`, `#![profile(kernel)]` and `Wall` each give R10213 at that word, naming the release and what to write until then; no form of the table is accepted or called misspelt."
bound = false
+++

Part of: A habit from C, C++, Arduino, Rust or Python is answered with the quartzite form.

Rules: 1.0/00_scope.md 2, 6; quartzite 0.5; N14-L358.

Red test: conformance/lithos/R10213_construct_not_in_tier.

Codes: R10213.

Rulings: F-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

It keeps the words of later forms reserved, so that 1.x breaks no program of 1.0. The rows come from the cuts of all nine areas: start with six, each area adds its own.
