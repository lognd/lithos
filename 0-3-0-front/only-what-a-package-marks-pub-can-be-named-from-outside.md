+++
id = "01MAP525JJDPYNYFBDCG1R7XTN"
title = "Only what a package marks `pub` can be named from outside"
type = "task"
category = "todo"
priority = "high"
points = 2
parent = "01MAP52387CME3BH0T18KQ3AZ6"
reporter = "logandapp"
created = "2026-12-25T08:28:44Z"
updated = "2026-12-25T08:28:44Z"
idempotency_key = "plan-1-0-F-114"
aliases = ["plan F-114"]
labels = ["1.0", "area-f", "creates:crates/quartzite/qz/tests/packages"]
scope = ["crates/quartzite/qz/src/source.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "docs/spec/lithos/registry/keywords.tsv", "crates/quartzite/qz/tests/packages"]

[[links]]
kind = "blocked-by"
target = "01MAP523NTS4GCTFDTQYSFQKK5"

[[acceptance]]
text = "`pub fn clarke(..)` is found from the program, `fn helper(..)` is refused with the words `is not pub in lib.motor`; a `pub fn` whose signature names a private layout is refused in the package; in a program `pub` is refused as useless."
bound = false
+++

Part of: A program is split over files and packages without a surprise.

Rules: quartzite 16.1.

Red test: qz::workspace::a_private_item_of_a_package_is_refused.

Rulings: F-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

From the first day, so that a package can change its inside in 1.1 without breaking a program of 1.0. The code is Q26702 or R20201 with that sentence: F-Q5.
