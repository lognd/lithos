+++
id = "01MAJ76509V5QZWDRKENYTQJWD"
title = "R2-08 element type first: vec<f32, 3>, mat<f32, 3, 4>; Q25715 element_type_not_first"
type = "task"
category = "in-progress"
priority = "medium"
class = "expedite"
reporter = "logandapp"
created = "2026-12-23T19:48:54Z"
updated = "2026-12-23T19:49:03Z"

[[acceptance]]
text = "The old order vec<3, f32> and mat<3, 4, f32> (also qr, banded, chol, spd) is refused with Q25715 element_type_not_first; spec, conformance, examples, crate tests and tools spell the element type first; decision row R2-08 added"
bound = false
+++
