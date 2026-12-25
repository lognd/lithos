+++
id = "01MAP565QB9PZHWDSKEZG03BXN"
title = "The two empty crates of the board area are gone"
type = "chore"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:56Z"
updated = "2026-12-25T08:30:56Z"
idempotency_key = "plan-1-0-U-135"
aliases = ["plan U-135"]
labels = ["1.0", "area-u"]
scope = ["crates/regolith/regolith-network/**", "crates/cuprite/cuprite-obligations/**", "docs/spec/lithos/14_implementation_plan/14_1_repo_and_crates.md", "docs/spec/lithos/14_implementation_plan/14_2_dependency_dag_and_layers.md", "tools/tests/test_layer_lint.py"]

[[acceptance]]
text = "regolith-network and cuprite-obligations are deleted from the workspace, the layer table and lithos 14.1 and 14.2; the build, the layer lint and the link check pass."
bound = false
+++

Part of: The netlist tells the program everything the board knows and the program needs.

Rules: lithos 14.1, 14.2.

Red test: tools/tests/test_layer_lint.py::test_no_crate_without_code.

Rulings: U-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

The solver lives in cuprite-board (~EZSQQGG (U-051)), and with facts going one way there is no obligation record. Both crates hold a comment and nothing else.
