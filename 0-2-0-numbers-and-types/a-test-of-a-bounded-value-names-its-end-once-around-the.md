+++
id = "01MAP51MZ3XP6QWHAHS371Q3WT"
title = "A test of a bounded value names its end once, around the whole operand"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:28:27Z"
updated = "2026-12-25T08:28:27Z"
idempotency_key = "plan-1-0-N-078"
aliases = ["plan N-078"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-mid/src/body/compare.rs", "conformance/lithos/R25406_side_as_bool/**", "docs/spec/lithos/03_syntax/3_4_quantities.md"]

[[links]]
kind = "blocked-by"
target = "01MAP50YAS2C2KQZF43QD7X7WD"

[[acceptance]]
text = "`v < 3.3V` is R25406 and offers `v.hi < 3.3V` and `v.lo < 3.3V`; `(5V - v).hi < 2V` builds and takes the low end of `v`; `5V - v.hi` is refused, because which end is safe depends on the sign."
bound = false
+++

Part of: A reading keeps its unit and its bound until the program names one end.

Rules: 10.1; lithos 3.4.

Red test: conformance/lithos/R25406_side_as_bool.

Codes: R25406.

Rulings: N-Q11 (docs/spec/quartzite/1.0/RULINGS.md).

rich.rs raises R25406 already, its case is a stub. lithos 3.4 advises to take the end of a name inside the operand; `12000 / f.lo >= 1ms` is then true where `(12000 / f).lo >= 1ms` is false.
