+++
id = "01MAP52EX1PKXJXE9B3T1D5HDC"
title = "A temperature and a temperature difference are two kinds"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:54Z"
updated = "2026-12-25T08:28:54Z"
idempotency_key = "plan-1-0-N-050"
aliases = ["plan N-050"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/kind.rs"]
scope = ["crates/regolith/regolith-units/src/table.rs", "conformance/lithos/R25303_absolute_in_delta_position/**", "crates/quartzite/quartzite-front/src/typer/kind.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50VD04SK04E6MHEH91A6K"

[[links]]
kind = "blocked-by"
target = "01MAP50VZ4MC5NCHJV4KJZZR3D"

[[acceptance]]
text = "`t1 - t2` of two `degC` is a difference in `K` and `t + 5K` is a temperature; `t1 + t2`, `2 * t` and `5degC` where a difference is wanted are R25303; `20degC` equals 293.15K exactly."
bound = false
+++

Part of: A quantity is a number that knows its unit.

Rules: 7.1; lithos 4.3.

Red test: conformance/lithos/R25303_absolute_in_delta_position.

Codes: R25303.

regolith-units has both kinds and the offset; grow_node works in volts of its NTC today because no temperature type is read.
