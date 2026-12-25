+++
id = "01MAP4Z1361KQ44HX3YY6F814T"
title = "An unknown name is answered with the nearest names of its kind"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:02Z"
updated = "2026-12-25T08:27:02Z"
idempotency_key = "plan-1-0-F-092"
aliases = ["plan F-092"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-front/src/testnames.rs", "crates/regolith/regolith-diag/src/lib.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/quartzite/qz/src/cli.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[acceptance]]
text = "`led.set(onn)` names `on`, `run blnk(..)` the task `blink`, `board.ledd` the net `board.led`, `watch blnk` the task; `Nope` as a type names nothing. At most three names, the nearest first. Without a board line `board` is unknown, and the answer is the `use` line for the board of the workspace."
bound = false
+++

Part of: A name means one thing, and an unknown one is answered with the nearest.

Rules: quartzite 2.1; lithos 3.6; R20201.

Red test: conformance/lithos/R20201_name_unresolved.

Codes: R20201.

Five copies of an edit distance exist (keywords.rs, waiver.rs, testnames.rs, cli.rs, magnetite read.rs): one function in regolith-diag. 16.1a P4 wants Q07009 for a net the board lacks; code and tests say R20201: F-Q3.
