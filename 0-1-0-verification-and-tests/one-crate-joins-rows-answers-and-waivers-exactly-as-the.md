+++
id = "01MAP4ZMH31YZN1EEZFKSZF66N"
title = "One crate joins rows, answers and waivers exactly as the reference program does"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:21Z"
updated = "2026-12-25T08:27:21Z"
idempotency_key = "plan-1-0-V-067"
aliases = ["plan V-067"]
labels = ["1.0", "area-v", "creates:conformance/lithos/_evidence_tables/**"]
scope = ["crates/regolith/regolith-obligation/**", "docs/spec/lithos/14_implementation_plan/14_2_dependency_dag_and_layers.md", "conformance/lithos/_evidence_tables/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZJHTTFRRSCT579S3ZV0G"

[[acceptance]]
text = "On 10 000 generated tables `regolith-obligation` gives the same states, reasons and release verdict as the reference of the lead designer. No public function makes a row `proved` without the name of a check, and no run does."
bound = false
+++

Part of: One list of rows carries every answer of a build.

Rules: lithos 4.6.

Red test: regolith-obligation::join::the_tables_of_the_reference_agree.

Rulings: V-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

The crate has 4 lines, and nightly.yml runs mutation tests on it already. Its layer row lists regolith-records, -tir and -checkers: regolith-num and regolith-diag are enough.
