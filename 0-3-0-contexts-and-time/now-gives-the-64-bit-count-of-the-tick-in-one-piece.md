+++
id = "01MAP52J9C8FF5Z1QKB7W27DHC"
title = "now() gives the 64-bit count of the tick in one piece"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:28:57Z"
updated = "2026-12-25T08:28:57Z"
idempotency_key = "plan-1-0-C-106"
aliases = ["plan C-106"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YYXKKWSGMG2P1X96DZ4A"

[[acceptance]]
text = "`now()` in a task or a handler gives a count that never goes back; a tick between the reads of its two halves is not seen as a jump of 2^32. Stamps of the watchdog and of ages use the same count."
bound = false
+++

Part of: The runtime of a Cortex-M4F keeps every release and stops at a late one.

Rules: 13.1; 20.4.

Red test: quartzite-mid::runtime.rs::a_tick_between_the_two_halves_of_now_is_not_seen.

Read high, low, high again, or read in a masked region. A 32-bit count of a 50 kHz tick wraps after 23.9 hours, so a motor that runs for a day meets it.
