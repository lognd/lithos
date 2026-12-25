+++
id = "01MAP546Z966P7JWZP7GEP1PNY"
title = "The half, full and error events of a stream run with the period of the stream"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP541P43S5A2CZKSNPX66J7"
reporter = "logandapp"
created = "2026-12-25T08:29:51Z"
updated = "2026-12-25T08:46:07Z"
idempotency_key = "plan-1-0-C-033"
aliases = ["plan C-033"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52GRTM8H7CN97V4EZNAHB"

[[links]]
kind = "blocked-by"
target = "01MAP545S9E3PNE9ZTXAPGRP0E"

[[links]]
kind = "blocked-by"
target = "01MAP5X0391JFKVPSQ18PEK5YR"

[[links]]
kind = "blocked-by"
target = "01MAP5XC5VBNBH7M6BGZGT9A92"

[[acceptance]]
text = "On the RP2040 two chained channels fill the halves of the ring in turn; each end signals its event, and the task started by `half` has the period 32 samples / sample rate in the table. An overrun signals `error` and `take_half` gives Overrun."
bound = false
+++

Part of: A stream moves a data register into a ring without the core.

Rules: 22.2; 22.4.

Red test: quartzite-mid::runtime.rs::two_chained_channels_raise_half_and_full_in_turn.

A chained channel must have its address written back by its partner or by its handler before the partner ends; the time for that is one half of the ring. Put this bound into the row of the handler.
