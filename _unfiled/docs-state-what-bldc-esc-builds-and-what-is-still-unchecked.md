+++
id = "01M9YJ4QNG5D7A8HXVPT77P10F"
title = "docs: state what bldc_esc builds and what is still unchecked"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 1
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-16T04:35:34Z"
updated = "2026-12-25T06:41:02Z"
scope = ["README.md", "examples/bldc_esc/README.md", "changelog.d/*"]

[[acceptance]]
text = "Root README states bldc_esc builds with qz build and what stays unchecked"
bound = true

[[acceptance]]
text = "examples/bldc_esc/README.md quotes the real cup check, qz check and qz build output and lists what is not checked"
bound = true

[[acceptance]]
text = "No tracked doc outside docs/spec says bldc_esc does not build"
bound = true
+++
