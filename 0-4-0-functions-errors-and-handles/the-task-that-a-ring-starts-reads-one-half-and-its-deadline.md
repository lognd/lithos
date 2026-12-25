+++
id = "01MAP54ECW99T737W7F7K37NM0"
title = "The task that a ring starts reads one half, and its deadline lies inside the time of that half"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53ZS1ZK01ZF76WCW0ZMRP"
reporter = "logandapp"
created = "2026-12-25T08:29:59Z"
updated = "2026-12-25T08:29:59Z"
idempotency_key = "plan-1-0-E-067"
aliases = ["plan E-067"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "conformance/quartzite/Q34511*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4ZS7QMX0HZVM4TBS7FBZG"

[[links]]
kind = "blocked-by"
target = "01MAP54077X9GR0PWXYPCFK9VK"

[[links]]
kind = "blocked-by"
target = "01MAP546Z966P7JWZP7GEP1PNY"

[[acceptance]]
text = "In pico_adc a task that `half ->` starts is accepted with a deadline of 0.9 half times; with 1.1 half times it is Q34511 at the deadline and the message prints both times; a release that is still open at the next half enters the panic path from that event."
bound = false
+++

Part of: A port, a buffer or a ring is in one place at a time, and text goes out of a port.

Rules: 19.1; 21.3; 22.

Red test: conformance/quartzite/Q34511_ring_hold_exceeds_half_period.

Codes: Q34511.

Rulings: E-Q10 (docs/spec/quartzite/1.0/RULINGS.md).

One comparison: deadline <= time of a half - jitter of its event. In the body the ring stands for the half that is full; no `take_half`, no `Overrun`. This answers defects 34 and 35.
