+++
id = "01MAP51D4PS9G24HZF2Y20AP12"
title = "`x += e` is the store `x = x + e`, and a place declared `sat` clamps every store"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:28:19Z"
updated = "2026-12-25T08:28:19Z"
idempotency_key = "plan-1-0-N-026"
aliases = ["plan N-026"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/tests/numerics.rs", "conformance/quartzite/Q27202_decision_compound_assign_mode_missing/**"]

[[links]]
kind = "blocked-by"
target = "01MAP50M4H3ED54T7Q7GCBHN3Q"

[[acceptance]]
text = "`n += 1` on a `u8` is R25001 with `+|=`, `+%=` and `static n: u8 sat` as the fixes; with `sat`, and on an `int` whose range holds the sum, it builds and equals the long form."
bound = false
+++

Part of: A value enters a place whole or by a written word.

Rules: 3.1.

Red test: quartzite-front::numerics::plus_equals_is_a_store.

Rulings: N-Q12 (docs/spec/quartzite/1.0/RULINGS.md).

`+=` is exit 3 today, `+|=` and `+%=` are built. The policy entry `int.compound_assign` and the codes Q27202 and Q25003 go with N-Q12.
