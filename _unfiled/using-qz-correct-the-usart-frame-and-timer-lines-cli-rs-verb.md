+++
id = "01MA1M1V34X5S0RGSWMKWY827K"
title = "using_qz: correct the usart frame and timer lines; cli.rs verb comments"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 1
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-17T09:06:39Z"
updated = "2026-12-25T06:42:14Z"
scope = ["crates/quartzite/**", "docs/using_qz.md", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "usart frame line states the 9-bit word limit"
bound = true

[[acceptance]]
text = "timer line names only refusals the code makes"
bound = true

[[acceptance]]
text = "cli.rs comments say test is routed to the runner"
bound = true
+++
