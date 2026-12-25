+++
id = "01MAP551KJB7X0A5A19Y720BR1"
title = "Random bodies with outcomes and cleanups give what a second program says"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54RZ8JEKNWFW2RW25X543"
reporter = "logandapp"
created = "2026-12-25T08:30:19Z"
updated = "2026-12-25T08:30:19Z"
idempotency_key = "plan-1-0-E-211"
aliases = ["plan E-211"]
labels = ["1.0", "area-e", "creates:tools/shapes_outcomes.py"]
scope = ["crates/quartzite/qz/tests/differential.rs", "tools/shapes_outcomes.py"]

[[links]]
kind = "blocked-by"
target = "01MAP52KE95R90RXHPCPV7KA34"

[[links]]
kind = "blocked-by"
target = "01MAP52TDM1264NWFWYM27YE5B"

[[links]]
kind = "blocked-by"
target = "01MAP52V0AR41E13CET35HYCNW"

[[links]]
kind = "blocked-by"
target = "01MAP52W4YRB62SHVNNRY6DVWV"

[[links]]
kind = "blocked-by"
target = "01MAP54THCFTJG48XM0HCR1SGJ"

[[acceptance]]
text = "There is a shape for each of `try`, `orelse`, `catch`, `match`, `!auto`, `defer` and `errdefer` and a switch for each rule of E-041 to E-047. 10,000 accepted bodies give the value, the error and the order of cleanups of the reference; each switch lets the attack on G11 find a broken one."
bound = false
+++

Part of: The nightly attacks have shapes and switches for outcomes, handles, faults and one-shots.

Rules: 39.2; 15.5; 23.1.

Red test: qz::differential::outcomes_agree_with_the_reference.

Rulings: E-Q11 (docs/spec/quartzite/1.0/RULINGS.md).

G1 and G11. What the compiler refuses the reference has to refuse too, with the same code at the same place.
