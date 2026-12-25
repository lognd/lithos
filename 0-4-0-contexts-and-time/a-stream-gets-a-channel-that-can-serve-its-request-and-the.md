+++
id = "01MAP545S9E3PNE9ZTXAPGRP0E"
title = "A stream gets a channel that can serve its request, and the build names it"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP541P43S5A2CZKSNPX66J7"
reporter = "logandapp"
created = "2026-12-25T08:29:50Z"
updated = "2026-12-25T08:46:07Z"
idempotency_key = "plan-1-0-C-032"
aliases = ["plan C-032"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "conformance/quartzite/Q03305_*/**", "crates/quartzite/quartzite-mid/tests/graph.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5424MMXTMW19GQDFT1GZD"

[[links]]
kind = "blocked-by"
target = "01MAP5WXKS8A8VKW11AMTCEPYK"

[[links]]
kind = "blocked-by"
target = "01MAP5XAMAW46WYE76895AM0ZC"

[[acceptance]]
text = "The report of pico_adc has a line with stream, channel and request number. With one stream more than the part has channels the build is Q03305 at the last stream, with the holder of each channel."
bound = false
+++

Part of: A stream moves a data register into a ring without the core.

Rules: 22.2.

Red test: conformance/quartzite/Q03305_dma_streams_exhausted.

Codes: Q03305.

First free channel in the order of the file, so that two builds give one image. A stream with half and full on a controller without a half flag takes two channels.
