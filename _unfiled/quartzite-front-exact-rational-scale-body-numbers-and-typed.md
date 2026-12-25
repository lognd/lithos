+++
id = "01M9XDJSD00JZCCD99GEKAHSQN"
title = "quartzite front: exact rational-scale body numbers and typed fn bodies (D16-D23, step 2a)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T17:56:37Z"
updated = "2026-12-25T06:40:12Z"
scope = ["crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-front/src/items/fnbody.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/rat.rs", "crates/quartzite/quartzite-front/src/lib.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/tests/diag.rs", "crates/quartzite/quartzite-front/tests/fn_numerics.rs", "crates/quartzite/quartzite-front/tests/freeze.rs", "crates/quartzite/qz/tests/examples.rs", "docs/spec/DECISIONS.md", "examples/bldc_esc/firmware/prelude.qz", "crates/regolith/regolith-profile/src/iv.rs"]

[[acceptance]]
text = "given the bldc_esc prelude, when the front types clarke_park, then its d and q carry the hand-verified F, c and intervals"
bound = true

[[acceptance]]
text = "given the three bodies and the D16 vectors, when run in point mode, then every vector matches"
bound = true

[[acceptance]]
text = "given a constant index outside the array, when typed, then Q45302 index_may_be_out_of_range is raised at the index"
bound = true
+++
