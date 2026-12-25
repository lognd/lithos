+++
id = "01MA02RC8Q1FC1RDXY2QMZ733H"
title = "quartzite: register examples quad_fc, apogee_fc and grow_node in the examples test like bldc_esc"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-16T18:45:09Z"
updated = "2026-12-25T06:41:30Z"
scope = ["crates/quartzite/qz/tests/**", "examples/**", "changelog.d/**"]

[[acceptance]]
text = "quad_fc, apogee_fc and grow_node are registered in qz/tests/examples.rs as bldc_esc is: cup check exit 0, qz check exit 0, qz build exit 0 with the ELF, as their READMEs state"
bound = true

[[acceptance]]
text = "the tests assert no more than the READMEs claim (no claim of correctness)"
bound = true
+++
