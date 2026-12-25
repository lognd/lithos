+++
id = "01MA3F8ZMJPT6AMKCX0GC5MA6F"
title = "qz example tests: scratch dir collision gives os error 32 in clear_dir"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 1
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-18T02:21:39Z"
updated = "2026-12-25T06:43:26Z"
scope = ["crates/quartzite/qz/tests/**"]

[[acceptance]]
text = "qz examples tests never share a scratch dir; nextest of package qz green"
bound = true
+++
