+++
id = "01M9XDJSD00JZCCD99GEKAHSQN"
title = "quartzite front: exact rational-scale body numbers and typed fn bodies (D16-D23, step 2a)"
type = "task"
category = "in-progress"
priority = "medium"
points = 8
reporter = "logandapp"
created = "2026-12-15T17:56:37Z"
updated = "2026-12-15T18:20:51Z"

[[acceptance]]
text = "given the bldc_esc prelude, when the front types clarke_park, then its d and q carry the hand-verified F, c and intervals"
bound = false

[[acceptance]]
text = "given the three bodies and the D16 vectors, when run in point mode, then every vector matches"
bound = false

[[acceptance]]
text = "given a constant index outside the array, when typed, then Q45302 index_may_be_out_of_range is raised at the index"
bound = false
+++
