+++
id = "01MAP53A089JBEMJBQMXW3R10P"
title = "A watched task without a greatest spacing states its bound as a counted waiver"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:22Z"
updated = "2026-12-25T08:29:22Z"
idempotency_key = "plan-1-0-C-115"
aliases = ["plan C-115"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "conformance/quartzite/Q34311_*/**", "crates/quartzite/quartzite-mid/tests/graph.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP52BNGHZ1RBGK6TYM4KJBH"

[[links]]
kind = "blocked-by"
target = "01MAP52E1AYAWPTEBXEZKCVTKQ"

[[acceptance]]
text = "`watch sample within 100ms assumed(because: .., expires: ..);` is accepted for a task that an event or an edge starts and for a background task, and counts as a waiver. Without the bound it is Q34311 at the `watch` line."
bound = false
+++

Part of: The watchdog bites a stuck program in the printed time and never a healthy one.

Rules: 21.4; 27.4.

Red test: conformance/quartzite/Q34311_wdt_event_task_window_missing.

Codes: Q34311.

Rulings: C-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

A background task says `alive;` in its loop; every other task is alive when a release ends. A task that a periodic hardware event starts has a greatest spacing and needs no bound. The case uses a `source` item: respell it.
