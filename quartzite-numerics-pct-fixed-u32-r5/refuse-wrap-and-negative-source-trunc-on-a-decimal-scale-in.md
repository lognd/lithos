+++
id = "01MA59C15V6MW7SHP45BFSC7AP"
title = "Refuse .wrap and negative-source .trunc on a decimal scale in fn bodies with Q25517"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-18T19:16:57Z"
updated = "2026-12-25T06:45:15Z"
labels = ["creates:crates/quartzite/quartzite-front/tests/fn_pct_refusals.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/fnbody.rs", "crates/quartzite/quartzite-front/tests/fn_pct_refusals.rs", "crates/quartzite/quartzite-front/tests/diag.rs"]

[[acceptance]]
text = "In a fn body, .to(T, .wrap) where the source or the target is a pct (decimal-scale) value is refused with Q25517 pct_form_not_built; .to(pct<..>, .trunc) of a source whose mantissa interval can be negative is refused with Q25517; a non-negative source with .trunc is exact (as .floor, same result interval); binary-only .wrap and .trunc are unchanged."
bound = true
+++
