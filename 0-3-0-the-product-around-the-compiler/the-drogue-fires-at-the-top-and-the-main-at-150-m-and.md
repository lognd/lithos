+++
id = "01MAP53D90CVA2AKNEBQCN6RSK"
title = "The drogue fires at the top and the main at 150 m, and neither can fire on the pad"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:25Z"
updated = "2026-12-25T08:45:59Z"
idempotency_key = "plan-1-0-D-133"
aliases = ["plan D-133"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/apogee_parts.rs"]
scope = ["examples/apogee_fc/**", "crates/quartzite/qz/tests/apogee_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52KR3002DDQQQTME1D991"

[[links]]
kind = "blocked-by"
target = "01MAP52TQ3HQ76SZCCDEZ6255P"

[[links]]
kind = "blocked-by"
target = "01MAP52XWNEX8XQKMNJYBDQM7Q"

[[links]]
kind = "blocked-by"
target = "01MAP52ZA5C6H0GWWP29W1WRWV"

[[links]]
kind = "blocked-by"
target = "01MAP5333HY725QK1BEYM3VKF0"

[[links]]
kind = "blocked-by"
target = "01MAP53635AJF5PEGGPCZHBBSD"

[[links]]
kind = "blocked-by"
target = "01MAP5WM9RYRZVCDS1JWCEPXJ1"

[[acceptance]]
text = "On the pad the program measures both igniters and beeps a code for an open or shorted one. A channel is armed in `coast` or `descent` only. Each closes once for the time that the board states; without a drogue the main fires at the top. firmware/gaps is gone."
bound = false
+++

Part of: apogee_fc finds the top of its flight and fires each channel once.

Rules: quartzite 19.4.

Red test: qz::apogee_parts::each_channel_closes_once_and_never_on_the_pad.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The whole flight with a power cut is a test of area V and waits for this ticket.
