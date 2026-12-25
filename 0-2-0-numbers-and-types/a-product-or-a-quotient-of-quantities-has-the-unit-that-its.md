+++
id = "01MAP50VZ4MC5NCHJV4KJZZR3D"
title = "A product or a quotient of quantities has the unit that its factors give"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:28:02Z"
updated = "2026-12-25T08:28:02Z"
idempotency_key = "plan-1-0-N-048"
aliases = ["plan N-048"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/kind.rs"]
scope = ["crates/regolith/regolith-units/src/lib.rs", "crates/regolith/regolith-units/src/table.rs", "crates/quartzite/quartzite-front/src/typer/kind.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50NCRFSMW2MXVNCD82JSF"

[[links]]
kind = "blocked-by"
target = "01MAP50TDQKXJAXDQ5SFVYW8GZ"

[[acceptance]]
text = "`i * 0.05[V/A]` is a voltage, `v / 47ohm` a current and `v / 24V` a plain number, for readings, fields and constants; `v * i` stored in a `V` is R25301 and prints both units."
bound = false
+++

Part of: A quantity is a number that knows its unit.

Rules: 7.1; lithos 4.3.

Red test: quartzite-front::typer::a_product_has_the_unit_of_its_factors.

fnbody.rs `leaf()` knows A, V and ratios only. The gains `0.8[V/A]` and `1200[V/(A*s)]` of bldc_esc are the first test.
