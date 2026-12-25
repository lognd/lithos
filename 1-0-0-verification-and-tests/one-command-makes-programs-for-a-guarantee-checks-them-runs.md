+++
id = "01MAP54THCFTJG48XM0HCR1SGJ"
title = "One command makes programs for a guarantee, checks them, runs them and shrinks what breaks"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:11Z"
updated = "2026-12-25T08:30:11Z"
idempotency_key = "plan-1-0-V-118"
aliases = ["plan V-118"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-attack/**"]
scope = ["docs/spec/lithos/14_implementation_plan/14_2_dependency_dag_and_layers.md", "crates/quartzite/quartzite-attack/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZDFSX22NJS1ZPHCW3XWM"

[[acceptance]]
text = "`attack G2 --count 1000 --seed 1` prints accepted, refused and broken. With one rule of the checker switched off by a test flag it finds a broken program and shrinks it to at most 30 lines; the same seed gives the same programs on every host."
bound = false
+++

Part of: Each guarantee is attacked by programs that are made for it.

Rules: 39.2; 39.3.

Red test: quartzite-attack::attack::a_switched_off_rule_is_found.

Rulings: V-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

Shrink by taking out items, statements and operands while the checker still accepts and the monitor still fires. regolith-rng gives the numbers. A crash or a `not built` counts as broken.
