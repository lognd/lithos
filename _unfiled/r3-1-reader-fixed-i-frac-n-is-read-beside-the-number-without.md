+++
id = "01MANRGPQ6QDR7J8GNHAE5YV6T"
title = "R3-1 reader: fixed<I, frac: n> is read, beside the number without a label"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANY4BR1KPYK5MS8T34NXADV"
reporter = "logandapp"
created = "2026-12-25T04:49:29Z"
updated = "2026-12-25T06:27:37Z"
idempotency_key = "designer-r3-1"
labels = ["designer-r3", "standalone"]
scope = ["crates/quartzite/quartzite-front/**"]

[[acceptance]]
text = "fixed<i16, frac: 11> gives the type that fixed<i16, 11> gives today, in a parameter, a result, a static, a let, a layout field and a .to(..) target; fixed<int<0..=8192>, frac: 13> likewise"
bound = true

[[acceptance]]
text = "the text TYPES of items/body.rs names the labelled form; dec: is read as before"
bound = true
+++

Code: ty_of_text, scale_digits, fixed_int_read and TYPES in items/body.rs. Both spellings are read until R3-4. Red test: frac_label_is_the_same_type.

Standalone: Release 3 of the designer (messages 0018, 0019): binary fixed point has one spelling
