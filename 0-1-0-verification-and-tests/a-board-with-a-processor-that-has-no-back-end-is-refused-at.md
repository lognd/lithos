+++
id = "01MAP50FHABHX72DC2A9YGMX8Q"
title = "A board with a processor that has no back end is refused at its `use` line"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:49Z"
updated = "2026-12-25T08:27:49Z"
idempotency_key = "plan-1-0-V-086"
aliases = ["plan V-086"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/quartzite-link/src/lib.rs", "crates/quartzite/quartzite-front/src/check/mod.rs", "conformance/quartzite/Q07122_architecture_unsupported/**"]

[[acceptance]]
text = "A netlist whose processor has the architecture `armv8a` is Q07122 at the `use` line of the program in `qz check`, with that word and the list of architectures that exist. Both sides of the case pass."
bound = false
+++

Part of: Claims and waivers are counted, dated and answered by one thing each.

Rules: 31.2.

Red test: conformance/quartzite/Q07122_architecture_unsupported.

Codes: Q07122.

quartzite-link/src/lib.rs line 140 raises it today, after all other work and without a place. Read the list from the back ends: M4 adds two.
