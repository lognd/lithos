+++
id = "01MAP520B0BTWTZRKNY3KM6JG6"
title = "An error is its name: one table for the whole program gives each name one number"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:39Z"
updated = "2026-12-25T08:28:39Z"
idempotency_key = "plan-1-0-E-031"
aliases = ["plan E-031"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/outcome/sets.rs", "crates/quartzite/quartzite-front/src/outcome.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/qz/src/report.rs", "crates/quartzite/quartzite-front/tests/error_sets.rs", "docs/spec/quartzite/04_execution_model/s23_errors_optionals_cleanup_panics/**"]

[[links]]
kind = "blocked-by"
target = "01MAP50R13M239MF5CHRAEVW6M"

[[acceptance]]
text = "`error ReadError = CfgError | Timeout;` is flat; every name has one number in the order of the alphabet, behind 0 for ok and 1 for none; the report prints the table, and two builds print the same one."
bound = false
+++

Part of: An outcome is one flat value from the function that returns it to the place that handles it.

Rules: 23.1.

Red test: quartzite-front::error_sets::every_error_name_has_one_number_in_the_program.

Rulings: E-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

outcome.rs check_error_sets and outcome/sets.rs hold the flat sets already. The text numbers each type by itself and converts at every wider set; one number per program needs no conversion.
