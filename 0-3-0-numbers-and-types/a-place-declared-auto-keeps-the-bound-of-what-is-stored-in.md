+++
id = "01MAP53GJ6MHWYNBSFCFK49F64"
title = "A place declared `+/- auto` keeps the bound of what is stored in it"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:28Z"
updated = "2026-12-25T08:29:28Z"
idempotency_key = "plan-1-0-N-079"
aliases = ["plan N-079"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50VD04SK04E6MHEH91A6K"

[[links]]
kind = "blocked-by"
target = "01MAP50YAS2C2KQZF43QD7X7WD"

[[acceptance]]
text = "`shared vbat: mV<u16> +/- auto` written by one task and printed by another shows the bound of the reading; a static with two stores keeps the larger bound and the report prints it; `last = v;` into a plain `mV<u16>` is R25401 and `last = v.nominal;` builds."
bound = false
+++

Part of: A reading keeps its unit and its bound until the program names one end.

Rules: 10.1.

Red test: quartzite-mid::body::a_shared_reading_keeps_its_bound.

The bound is computed over all writers before the readers are typed: two passes over the bodies. It costs no RAM.
