+++
id = "01MAP55EBCPSKDCJW2EQTV45SG"
title = "Every fault ends in the state that the program declared, and the other contexts go on"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:32Z"
updated = "2026-12-25T08:30:32Z"
idempotency_key = "plan-1-0-V-122"
aliases = ["plan V-122"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-attack/**"]
scope = ["crates/quartzite/quartzite-attack/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZRD098XXANFSA424Q9WX"

[[links]]
kind = "blocked-by"
target = "01MAP533PBJ3EPN0B3B31T0MTX"

[[links]]
kind = "blocked-by"
target = "01MAP54THCFTJG48XM0HCR1SGJ"

[[links]]
kind = "blocked-by"
target = "01MAP555XAF0KXWAK5XH24Y1KJ"

[[acceptance]]
text = "In each accepted program a panic, a hard fault, a stack overflow and an overrun are forced in each context at ten random instants. Outputs reach their safe level, the reason is stored, the restart count rises, and values and deadlines of the other contexts stay right (G9, G11, G12)."
bound = false
+++

Part of: Each guarantee is attacked by programs that are made for it.

Rules: 23.3; 39.2.

Red test: quartzite-attack::monitors::a_fault_leaves_the_other_contexts_alone.

Rulings: V-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

Compare with a run of the same program and seed without the fault: up to the fault both are equal, after it the other contexts see the same values unless they read from the one that failed.
