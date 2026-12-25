+++
id = "01MAP51J2E4XFVY7H6EN575EWA"
title = "`a.div(b, word, to: T)` divides any two numbers with one rounding"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:28:24Z"
updated = "2026-12-25T08:28:24Z"
idempotency_key = "plan-1-0-N-033"
aliases = ["plan N-033"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/convert.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/fnlower.rs", "crates/quartzite/quartzite-mid/tests/fnlower.rs", "crates/quartzite/quartzite-front/src/typer/convert.rs"]

[[links]]
kind = "blocked-by"
target = "01M9W5KTF9MTYBTM1R8Y70C7NT"

[[links]]
kind = "blocked-by"
target = "01MAP517QCEZKMRGVXB702YKXK"

[[acceptance]]
text = "`(counts * 3300mV).div(4096, .round, to: mV<u16>)` and a ratio of two fixed point values build and equal exact rational rounding on 100,000 random pairs for each rounding word; a divisor that may be zero is Q45301."
bound = false
+++

Part of: The operators on integers and fixed point numbers are complete.

Rules: 3.1; 12.1.

Red test: quartzite-mid::fnlower::a_quotient_is_rounded_once.

The dividend is scaled to the step of `T` before the one division; that is where 64 bits are needed. It is the form that the `map:` of a sensor without a chain writes (quartzite/00_front/01_first_programs.md, program 3).
