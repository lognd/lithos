+++
id = "01MAP52QGYXZHCWHJ0KMJ2JE05"
title = "The tick changes the mode when no release of a context that the new mode stops is open"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:03Z"
updated = "2026-12-25T08:29:03Z"
idempotency_key = "plan-1-0-C-072"
aliases = ["plan C-072"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/modes.rs"]
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/modes.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP52H292NJ0XD55PK2N18Z2"

[[acceptance]]
text = "An event asks for the change; contexts that the new mode stops get no new release, and the change happens in the first tick in which none of them is open. The event of a mode that is not active is dropped and counted."
bound = false
+++

Part of: A program has modes, and a mode says which contexts run.

Rules: 20.6.

Red test: quartzite-mid::modes.rs::a_transition_waits_for_the_open_release.

Rulings: C-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

One place, the tick, so there is no race between two events: the first asked wins, the second is looked at in the new mode. The masks of stopped handlers are set in the same step. A watched task that is stopped is not asked to be alive.
