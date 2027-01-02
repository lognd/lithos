+++
id = "01MAP4Z93FJN4HQFK9VB73TDAH"
title = "A `use` line that names nothing is refused: no package, module or item is taken on trust"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 1
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:10Z"
updated = "2027-01-02T09:49:10Z"
idempotency_key = "plan-1-0-F-098"
aliases = ["plan F-098"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/qz/src/workspace.rs", "crates/quartzite/quartzite-front/src/check/mod.rs", "crates/quartzite/qz/tests/workspace.rs", "crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/qz/src/select.rs"]

[[acceptance]]
text = "`use std.nonsense.{foo};`, `use nowhere.lib.{foo};`, `use std.control.{pidd};` and `use std.control.*;` exit 1 at the part that does not exist (all exit 0 today); `use std.control.{pid};` passes."
bound = true
+++

Part of: A name means one thing, and an unknown one is answered with the nearest.

Rules: lithos 3.6 Imports.

Red test: qz::workspace::a_use_line_that_names_nothing_is_refused.

`carry_uses` skips a target without `:` and nothing looks at it again: a green check of a program that names a library that does not exist.
