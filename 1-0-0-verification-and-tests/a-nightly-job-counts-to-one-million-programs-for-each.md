+++
id = "01MAP55YMBQ45WWQX5AG1VMW1N"
title = "A nightly job counts to one million programs for each guarantee and keeps each break"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:48Z"
updated = "2026-12-25T08:30:48Z"
idempotency_key = "plan-1-0-V-123"
aliases = ["plan V-123"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-attack/**"]
scope = [".github/workflows/nightly.yml", "crates/quartzite/quartzite-attack/**"]

[[links]]
kind = "blocked-by"
target = "01MAP51DQQ49SPWQFCRYRAS6AB"

[[links]]
kind = "blocked-by"
target = "01MAP555XAF0KXWAK5XH24Y1KJ"

[[links]]
kind = "blocked-by"
target = "01MAP55972TTEW51G514HBR22C"

[[links]]
kind = "blocked-by"
target = "01MAP55E1FH0AQDFSXA2XDGZFB"

[[links]]
kind = "blocked-by"
target = "01MAP55EBCPSKDCJW2EQTV45SG"

[[acceptance]]
text = "The job shares the work over its shards, ends within 6 hours and prints for each guarantee the programs of the night and the sum so far. A broken program is stored shrunk with its seed, and a script turns it into a conformance case; one million without a break closes X4."
bound = false
+++

Part of: Each guarantee is attacked by programs that are made for it.

Rules: 39.3; lithos 14.6.

Red test: quartzite-attack::attack::a_break_becomes_a_case.

Each night starts at the seed where the last one ended; a change of the checker sets the sum back to 0. Run each program for 20 ms, most breaks need one hyperperiod.
