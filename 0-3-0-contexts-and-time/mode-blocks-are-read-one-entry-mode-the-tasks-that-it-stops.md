+++
id = "01MAP52H292NJ0XD55PK2N18Z2"
title = "mode blocks are read: one entry mode, the tasks that it stops, the next mode for each event"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:28:56Z"
updated = "2026-12-25T08:28:56Z"
idempotency_key = "plan-1-0-C-071"
aliases = ["plan C-071"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "conformance/quartzite/Q34425_*/**", "conformance/quartzite/Q34435_*/**", "conformance/quartzite/Q37223_*/**", "crates/quartzite/quartzite-mid/tests/graph.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP52BNGHZ1RBGK6TYM4KJBH"

[[acceptance]]
text = "`mode pad entry { on .launch -> flight; }` and `mode flight { stops [report]; }` are accepted. No or two entry modes are Q34425, a background task in `stops` is Q34435, a mode in which no watched task runs is Q37223."
bound = false
+++

Part of: A program has modes, and a mode says which contexts run.

Rules: 20.6.

Red test: conformance/quartzite/Q34425_mode_entry_count.

Codes: Q34425 Q34435 Q37223.

Rulings: C-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

A program without a mode block has one mode, `run`. Rows of the response-time table are the union over the modes. `case`, `safe`, `ignore` and a time budget of a change are not read in 1.0.
