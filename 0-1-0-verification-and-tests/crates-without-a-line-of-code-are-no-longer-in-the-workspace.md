+++
id = "01MAP50G2ZYNNWY3J9GV692P1V"
title = "Crates without a line of code are no longer in the workspace"
type = "chore"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:50Z"
updated = "2026-12-25T08:27:50Z"
idempotency_key = "plan-1-0-V-134"
aliases = ["plan V-134"]
labels = ["1.0", "area-v"]
scope = ["crates/regolith/regolith-records/**", "crates/regolith/regolith-query/**", "crates/regolith/regolith-scenario/**", "crates/regolith/regolith-proto/**", "crates/regolith/regolith-checkers/**", "crates/regolith/regolith-lti/**", "crates/sim/lithos-sim/**", "crates/feldspar/feldspar-stats/**", "Cargo.toml", "docs/spec/lithos/14_implementation_plan/14_1_repo_and_crates.md", "docs/spec/lithos/14_implementation_plan/14_2_dependency_dag_and_layers.md", "tools/tests/test_layer_lint.py"]

[[acceptance]]
text = "regolith-records, -query, -scenario, -proto, -checkers and -lti, lithos-sim and feldspar-stats are deleted together with their rows in lithos 14.1 and 14.2. Build and nightly job pass, and the layer lint refuses a crate without a line of code, but for a list of three."
bound = false
+++

Part of: The text says what 1.0 does and nothing else.

Rules: lithos 14.1; lithos 14.2.

Red test: tools/tests/test_layer_lint.py::test_no_crate_is_empty.

Rulings: V-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

Eight crates of 4 or 9 lines. The three on the list are regolith-sched, regolith-network and cuprite-obligations: areas C and U say whether they fill them. regolith-obligation is filled by this area.
