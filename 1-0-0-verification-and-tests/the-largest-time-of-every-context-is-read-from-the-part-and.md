+++
id = "01MAP558WTSA3KW1DKGMX6MTEC"
title = "The largest time of every context is read from the part and stands under its bound"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:26Z"
updated = "2026-12-25T08:30:26Z"
idempotency_key = "plan-1-0-V-108"
aliases = ["plan V-108"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/src/bench.rs", "creates:crates/quartzite/qz/tests/bench.rs"]
scope = ["crates/quartzite/qz/src/report.rs", "crates/quartzite/qz/src/bench.rs", "crates/quartzite/qz/tests/bench.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZXY1PGR16QVT01D40HSR"

[[links]]
kind = "blocked-by"
target = "01MAP4ZZ1XCVWQW92G7W8XC73V"

[[links]]
kind = "blocked-by"
target = "01MAP514Y9MT669D3AXMJY3BTQ"

[[links]]
kind = "blocked-by"
target = "01MAP550YPMKVCEWAJFY8NDCPM"

[[acceptance]]
text = "A step lets the program run for the stated time and reads the high-water marks that `timing: measured` keeps. It fails when a run time is above its budget or a response above its bound, and the report shows measured time, estimate and bound in one line (X3)."
bound = false
+++

Part of: The bring-up of a board is a list of steps, and each run leaves a record.

Rules: 28.4; 20.4.

Red test: qz::bench::a_measured_time_above_its_bound_fails_the_step.

Rulings: V-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

A context that was never released during the step is open, not passed. Reading memory while the part runs is possible through SWD on the two ARM parts; the ATmega prints its marks.
