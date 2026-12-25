+++
id = "01MAP4Z04N2TPWFFH7NHW6D33C"
title = "A package that the project does not hold is read from inside the program"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:01Z"
updated = "2026-12-25T08:27:01Z"
idempotency_key = "plan-1-0-D-021"
aliases = ["plan D-021"]
labels = ["1.0", "area-d", "creates:packages/**", "creates:crates/lithos/lithos-packages/**"]
scope = ["crates/lithos/magnetite/**", "crates/quartzite/qz/src/workspace.rs", "crates/cuprite/cup/src/check.rs", "Cargo.toml", "examples/hello/**", "conformance/lithos/M00117_package_version_unresolved/**", "packages/**", "crates/lithos/lithos-packages/**"]

[[acceptance]]
text = "examples/hello without its copies of lib.jst, lib.bosch and lib.tag_connect and without their lines in lithos.toml checks and builds the same image. A package that is neither in the project nor in the program is M00117 and names the nearest ones. Both sides of the case run."
bound = false
+++

Part of: Every package lies once in the repository and travels inside the program.

Rules: lithos 10.2 Loading.

Red test: magnetite::packages::a_package_comes_from_the_program_when_the_project_has_none.

Codes: M00117.

`include_str!` for each file of packages/ and a test that compares table and directory, as regolith-diag does with CODES.md. The project wins over the program. The layer lint needs a line for the new crate.
