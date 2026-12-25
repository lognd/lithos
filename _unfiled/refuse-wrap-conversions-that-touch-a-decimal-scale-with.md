+++
id = "01MA5073GNH471D2WWMRGV5J9T"
title = "refuse .wrap conversions that touch a decimal scale with Q25517"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-18T16:36:58Z"
updated = "2026-12-25T06:44:59Z"
labels = ["creates:conformance/quartzite/Q25517_pct_form_not_built__wrap*/**", "creates:crates/quartzite/quartzite-front/tests/wrap_decimal.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/pct.rs", "conformance/quartzite/Q25517_pct_form_not_built__wrap*/**", "crates/quartzite/quartzite-front/tests/wrap_decimal.rs", "crates/quartzite/quartzite-front/tests/diag.rs"]

[[acceptance]]
text = ".to(T, .wrap) where the source or the target is a decimal-scale type (pct<u8>, pct<u16>) is refused in the front with Q25517 pct_form_not_built (fix-it names .sat or a rounding word); binary-only .wrap is unchanged; the uncoded mid failure for these programs is no longer reachable"
bound = true
+++
