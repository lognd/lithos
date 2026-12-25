+++
id = "01MAP54BW8R61Y0SPWE487X8GV"
title = "Idle on AVR sleeps, and no wake-up is lost between the test and the sleep"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP541P43S5A2CZKSNPX66J7"
reporter = "logandapp"
created = "2026-12-25T08:29:56Z"
updated = "2026-12-25T08:29:56Z"
idempotency_key = "plan-1-0-C-144"
aliases = ["plan C-144"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-rt/**", "crates/quartzite/quartzite-mid/src/rt/**"]

[[links]]
kind = "blocked-by"
target = "01MAP53ZFX0RNBK1SF4AY2VJPP"

[[links]]
kind = "blocked-by"
target = "01MAP542GS18J9DYVA9DZAJTW8"

[[acceptance]]
text = "The idle loop masks, tests for work, and ends with `sei` directly followed by `sleep`; the bytes of the two instructions stand side by side in the image of uno_button. Background tasks run in the same loop."
bound = false
+++

Part of: The runtime runs on AVR with one level of handlers.

Rules: 20.4.

Red test: quartzite-rt::startup.rs::the_sleep_follows_the_enable_at_once.

AVR runs one instruction after `sei` before it takes an interrupt; that is the whole trick. Set the sleep mode bits once at startup for `idle: wfi`.
