+++
id = "01MAP53M68KA35JQM8A1Z78RJ5"
title = "`.to(T, .trap)` stops the program at a named place when the value does not fit"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:32Z"
updated = "2026-12-25T08:29:32Z"
idempotency_key = "plan-1-0-N-027"
aliases = ["plan N-027"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/convert.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/fnlower.rs", "crates/quartzite/quartzite-mid/tests/fnlower.rs", "crates/quartzite/quartzite-front/src/typer/convert.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50M4H3ED54T7Q7GCBHN3Q"

[[links]]
kind = "blocked-by"
target = "01MAP53BEK6V6Y1WPN0V57DJYC"

[[acceptance]]
text = "A value outside `T` reaches the panic path with the file and line of the `.to`; the report lists the site, and a `.trap` whose range is proved to fit is no site and costs no instruction."
bound = false
+++

Part of: A value enters a place whole or by a written word.

Rules: 3.1; 23.2.

Red test: quartzite-mid::fnlower::a_trap_is_a_listed_panic_site.

`.trap` is the fix for `this cannot happen`; without it people write `.sat` and hide the fault. `x.assume(T)` of 3.1 is the same check under a misleading name (N-Q17).
