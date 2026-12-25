+++
id = "01MAP52D5QVXJDZ52SCDFSPMDQ"
title = "`board.pyro_a.one_shot()` gives the one handle to a channel; its pins go to nobody else"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:52Z"
updated = "2026-12-25T08:28:52Z"
idempotency_key = "plan-1-0-E-071"
aliases = ["plan E-071"]
labels = ["1.0", "area-e", "creates:crates/quartzite/quartzite-front/src/items/oneshot.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/board/mod.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "conformance/quartzite/Q43019*/**", "examples/apogee_fc/firmware/**", "crates/quartzite/quartzite-front/src/items/oneshot.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[acceptance]]
text = "apogee_fc takes pyro_a and pyro_b and the report prints the nets of each; an output or PWM claim of `pyro_a_fire` is Q43019 at the claim, a second `one_shot()` of pyro_a is Q43001; the case is full."
bound = false
+++

Part of: A pyro channel fires only after it was armed, in a mode that allows it, and every fault opens it.

Rules: 19.4.

Red test: conformance/quartzite/Q43019_one_shot_taken_as_output.

Codes: Q43019.

Both nets start at their safe level, and startup writes neither active. A channel whose arm element is a switch has no arm pin: apogee_fc has one channel of each kind.
