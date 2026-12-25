+++
id = "01MAP53NBGB3E49NSM0Y12E127"
title = "A kick of the watchdog in a program is refused with the `watch` line to write instead"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:33Z"
updated = "2026-12-25T08:29:33Z"
idempotency_key = "plan-1-0-C-114"
aliases = ["plan C-114"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "conformance/quartzite/Q34304_*/**", "conformance/quartzite/Q34305_*/**", "crates/quartzite/qz/tests/decisions.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP52ADYK19Q9VB2BZJTSSR6"

[[acceptance]]
text = "`board.iwdg.kick();` in a task is Q34304 and in a handler Q34305; both messages name the `watchdog` line and the `watch` line for that context. Today the task form ends in Q34018, which asks for a parameter."
bound = false
+++

Part of: The watchdog bites a stuck program in the printed time and never a healthy one.

Rules: 21.4.

Red test: conformance/quartzite/Q34304_wdt_manual_kick.

Codes: Q34304 Q34305.

The habit comes from C and Arduino (`wdt_reset()`), so also catch those spellings. The case Q34305 uses a `source` item: write it with a timer source.
