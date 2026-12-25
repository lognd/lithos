+++
id = "01MAP4ZXBK18G33DEMS5JENSDF"
title = "All waivers of a build, those inside packages too, are held against one number"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:30Z"
updated = "2026-12-25T08:27:30Z"
idempotency_key = "plan-1-0-V-083"
aliases = ["plan V-083"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/qz/src/source.rs", "crates/quartzite/quartzite-front/src/items/policy.rs", "conformance/lithos/R26344_waiver_ceiling_exceeded/**", "conformance/lithos/R26344_waiver_ceiling_exceeded__nested_unsafe_counts_once/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZSS9KFPN76Q0TS0C602F"

[[acceptance]]
text = "With `waivers: 0` and one waiver R26344 stands at the policy line and lists each waiver with its place. A waiver inside a package counts in the same number and shows the package; an `unsafe` block counts once, and one inside it does not count again."
bound = false
+++

Part of: Claims and waivers are counted, dated and answered by one thing each.

Rules: 27.4; 27.5.

Red test: conformance/lithos/R26344_waiver_ceiling_exceeded.

Codes: R26344.

Rulings: V-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

R26344 is raised today with the bare number and no list. A workspace ceiling stands in lithos.toml under [policy]; a file may only tighten it (M00128).
