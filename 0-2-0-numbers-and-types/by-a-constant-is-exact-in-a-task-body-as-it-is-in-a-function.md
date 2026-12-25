+++
id = "01MAP51TMZZ662N4EJC8M6R39Z"
title = "`/` by a constant is exact in a task body, as it is in a function"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:28:33Z"
updated = "2026-12-25T08:28:33Z"
idempotency_key = "plan-1-0-N-032"
aliases = ["plan N-032"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/tests/numerics.rs"]

[[acceptance]]
text = "`r = (r / 4).to(u16, .floor);` and `d = (d / 3).to(Duty, .round);` build in a task and equal exact division for every value of `r` and `d`; `r / n` with a static `n` stays Q25304."
bound = false
+++

Part of: The operators on integers and fixed point numbers are complete.

Rules: 3.1.

Red test: quartzite-front::numerics::a_constant_divisor_is_exact_in_a_task.

`quotient` in body.rs raises Q25304 for every bare `/` (`DivKind::Bare`), against decision N14-Q295 and against functions. Can be done before the typer.
