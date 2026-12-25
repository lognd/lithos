+++
id = "01MA5A0KNDE1TRS0VMNW072N53"
title = "quartzite: exact pct initial value of a shared object"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-18T19:28:11Z"
updated = "2026-12-25T06:45:17Z"
labels = ["creates:crates/quartzite/quartzite-front/src/items/pct_initial.rs", "creates:crates/quartzite/quartzite-front/tests/shared_pct.rs", "creates:crates/quartzite/quartzite-mid/tests/shared_pct.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-front/src/items/pct_initial.rs", "crates/quartzite/quartzite-front/tests/shared_pct.rs", "crates/quartzite/quartzite-mid/tests/shared_pct.rs"]

[[acceptance]]
text = "shared x: pct<u16> = 37.5%; (and pct8, ranged pct) builds with the exact mantissa stored (37.5% -> m=3750, bytes a6 0e); an excess-digit (R25009), out-of-interval (R25001) or bare-number (Q25512) initial is refused with its coded diagnostic; the run-time image holds the stored value"
bound = true
+++
