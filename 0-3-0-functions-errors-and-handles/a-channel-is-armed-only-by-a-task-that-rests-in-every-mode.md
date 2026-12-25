+++
id = "01MAP53635AJF5PEGGPCZHBBSD"
title = "A channel is armed only by a task that rests in every mode that does not list it"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:18Z"
updated = "2026-12-25T08:29:18Z"
idempotency_key = "plan-1-0-E-075"
aliases = ["plan E-075"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "conformance/quartzite/Q34717*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP52TQ3HQ76SZCCDEZ6255P"

[[links]]
kind = "blocked-by"
target = "01MAP52ZKAS67ZRDXCZTBJTCN2"

[[acceptance]]
text = "In apogee_fc `arm` in a task that also runs in the entry mode `pad` is Q34717 at `arm`; with `arms [sq_a, sq_b]` on `flight` and the task stopped in every other mode it is accepted; `arms` on the entry mode is refused; the case is full."
bound = false
+++

Part of: A pyro channel fires only after it was armed, in a mode that allows it, and every fault opens it.

Rules: 19.4; 20.6.

Red test: conformance/quartzite/Q34717_one_shot_armed_outside_mode.

Codes: Q34717.

Rulings: E-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

A comparison of two lists at the build, so no `arm` has to fail at run time for its mode. The change of mode ends the hold time at once (area C), so a later `fire` ends in Lapsed by the mechanism of ~EZ6255P (E-073).
