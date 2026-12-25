+++
id = "01MA585PV8AKHY827P63VC6B1P"
title = "examples: adc_batt, fade, button workspaces for first programs 2-4 (NB-01)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-18T18:56:01Z"
updated = "2026-12-25T06:45:11Z"
labels = ["creates:examples/adc_batt/**", "creates:examples/fade/**", "creates:examples/button/**"]
scope = ["examples/adc_batt/**", "examples/fade/**", "examples/button/**", "crates/quartzite/qz/tests/examples.rs"]

[[acceptance]]
text = "examples/adc_batt, examples/fade are kept live only if qz accepts them (check run, exit 0; a test pins it), else a .gap file records the first refusal verbatim; examples/button is a .gap record with the first refusal; each has a README stating built or gap"
bound = true
+++
