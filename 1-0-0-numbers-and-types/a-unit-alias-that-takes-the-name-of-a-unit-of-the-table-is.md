+++
id = "01MAP563XTDZ8RZYXH6HWT9AAC"
title = "A `unit` alias that takes the name of a unit of the table is refused"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54Y79XVNXGFS6H1HQ1S4F"
reporter = "logandapp"
created = "2026-12-25T08:30:54Z"
updated = "2026-12-25T08:30:54Z"
idempotency_key = "plan-1-0-N-052"
aliases = ["plan N-052"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "conformance/lithos/R25315_unit_alias_collision/**"]

[[links]]
kind = "blocked-by"
target = "01MA67Q60E1F15E3JCAH17WTSR"

[[links]]
kind = "blocked-by"
target = "01MAP50TDQKXJAXDQ5SFVYW8GZ"

[[acceptance]]
text = "`unit m = ft;` is R25315 at the `m` and names the unit it would hide, two aliases of one name are R25315 at the second, and `unit dps = deg/s;` is accepted and equal to `[deg/s]` in every place."
bound = false
+++

Part of: A quantity is a number that knows its unit.

Rules: lithos 3.3; 7.1.

Red test: conformance/lithos/R25315_unit_alias_collision.

Codes: R25315.

~H17WTSR reads the item; without this check an alias silently changes the meaning of every `5m` after it.
