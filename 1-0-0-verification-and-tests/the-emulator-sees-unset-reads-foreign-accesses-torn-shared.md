+++
id = "01MAP55E1FH0AQDFSXA2XDGZFB"
title = "The emulator sees unset reads, foreign accesses, torn shared values and freed buffers"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:31Z"
updated = "2026-12-25T08:30:31Z"
idempotency_key = "plan-1-0-V-120"
aliases = ["plan V-120"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-attack/**"]
scope = ["crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-obj/src/annotation.rs", "crates/quartzite/quartzite-attack/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZB8ZRVTMNVKV24D4PMV2"

[[links]]
kind = "blocked-by"
target = "01MAP52G63CM156PQTKD62SR87"

[[links]]
kind = "blocked-by"
target = "01MAP54THCFTJG48XM0HCR1SGJ"

[[acceptance]]
text = "Each byte of memory knows its object, its state and its last writer. Five planted faults, one each for G1 to G4 and a DMA write into a buffer that was given back, are reported with address, object and source line; 10 000 good programs give no report."
bound = false
+++

Part of: Each guarantee is attacked by programs that are made for it.

Rules: 39.2.

Red test: quartzite-attack::monitors::each_planted_memory_fault_is_seen.

Rulings: V-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

A torn value is a read of an object between two writes of one assignment. Padding, stacked registers and the startup copy are not faults: these three give false reports first.
