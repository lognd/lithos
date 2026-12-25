+++
id = "01MAP527QFV6Y2FXAVMSJDK5WJ"
title = "The sources of std lie in `packages/`, each beside its test table, and none may lack one"
type = "task"
category = "todo"
priority = "high"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:28:47Z"
updated = "2026-12-25T08:28:47Z"
idempotency_key = "plan-1-0-D-161"
aliases = ["plan D-161"]
labels = ["1.0", "area-d", "creates:packages/std.control/**", "creates:packages/std.math/**", "creates:packages/std.tables/**", "creates:packages/std.text/**", "creates:packages/std.crc/**", "creates:crates/quartzite/qz/tests/std_packages.rs", "creates:tools/std_reference.py"]
scope = ["packages/std.control/**", "packages/std.math/**", "packages/std.tables/**", "packages/std.text/**", "packages/std.crc/**", "crates/quartzite/qz/tests/std_packages.rs", "tools/std_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z04N2TPWFFH7NHW6D33C"

[[links]]
kind = "blocked-by"
target = "01MAP523NTS4GCTFDTQYSFQKK5"

[[links]]
kind = "blocked-by"
target = "01MAP5259DM6KM5Q45DNTQ36F6"

[[links]]
kind = "blocked-by"
target = "01MAP525JJDPYNYFBDCG1R7XTN"

[[acceptance]]
text = "`use std.control.{pid};` and `use std.math.{atan2};` find .qz files of packages/ without a line in lithos.toml. `lithos test` in packages/std.control runs the tables of that package on the emulator of each core. A `pub fn` without a table fails the gate by its name."
bound = false
+++

Part of: std.control is written in quartzite, and each function gives the numbers of its law.

Rules: quartzite 16.1; lithos 4.12.

Red test: qz::std_packages::every_public_function_has_a_table.

std_reference.py makes every table from exact fractions with a fixed seed; the tables are committed. The names of the packages: std.control, std.math, std.tables, std.text, std.crc. Rings and queues are areas H and C.
