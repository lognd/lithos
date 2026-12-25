+++
id = "01MAP523NTS4GCTFDTQYSFQKK5"
title = "A package may hold `.qz` files, and its functions and layouts are used like those of the program"
type = "task"
category = "todo"
priority = "high"
points = 5
parent = "01MAP52387CME3BH0T18KQ3AZ6"
reporter = "logandapp"
created = "2026-12-25T08:28:42Z"
updated = "2026-12-25T08:28:42Z"
idempotency_key = "plan-1-0-F-113"
aliases = ["plan F-113"]
labels = ["1.0", "area-f", "creates:crates/quartzite/qz/tests/packages"]
scope = ["crates/quartzite/qz/src/workspace.rs", "crates/quartzite/qz/src/source.rs", "crates/quartzite/quartzite-front/src/check/mod.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/qz/tests/packages"]

[[links]]
kind = "blocked-by"
target = "01MAP50RKBXQME02BF05CYTWE1"

[[links]]
kind = "blocked-by"
target = "01MAP522MYENAQXAX2NSJB74W7"

[[acceptance]]
text = "A package `lib.motor` in `[dependencies]` with `clarke.qz` is used by path and by `use`; its own scope does not mix with that of the program; a message inside it names its file; two programs that use it build. A package that names an item of the program is refused."
bound = false
+++

Part of: A program is split over files and packages without a surprise.

Rules: lithos 10.2; quartzite 16.1.

Red test: qz::workspace::a_package_with_source_is_compiled_into_the_program.

Rulings: F-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

`Reading` holds one flat map of names; give each package a map and resolve a path through it. With it the library is written once, in quartzite, and both back ends get it.
