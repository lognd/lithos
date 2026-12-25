+++
id = "01MAP555XAF0KXWAK5XH24Y1KJ"
title = "The emulator sees a late context, a wait without end, an endless loop and old data"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:23Z"
updated = "2026-12-25T08:30:23Z"
idempotency_key = "plan-1-0-V-121"
aliases = ["plan V-121"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-attack/**"]
scope = ["crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-attack/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4YYMKNZPBC9B4FGA8XMD5"

[[links]]
kind = "blocked-by"
target = "01MAP4ZK3VF9PBHGZVWT4XJR5W"

[[links]]
kind = "blocked-by"
target = "01MAP54THCFTJG48XM0HCR1SGJ"

[[acceptance]]
text = "Each run of a context is compared with its deadline and with the bound in the report, each wait with its limit, each read with its declared age (G5 to G10). Planted faults of all kinds are reported with context and time; no accepted program has a response above its printed bound."
bound = false
+++

Part of: Each guarantee is attacked by programs that are made for it.

Rules: 39.2; 21.3.

Red test: quartzite-attack::monitors::each_planted_time_fault_is_seen.

Rulings: V-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

The cycle table must be the upper end of each instruction here, or a bound looks safer than it is. Force the worst phase: start all periods together and fire each event at its shortest distance.
