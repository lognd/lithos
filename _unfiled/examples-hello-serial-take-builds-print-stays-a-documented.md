+++
id = "01MA3JNNGJ645BJZJJ5VWE186P"
title = "examples/hello: serial take builds, print stays a documented gap"
type = "task"
category = "in-progress"
priority = "medium"
points = 2
reporter = "logandapp"
created = "2026-12-18T03:21:01Z"
updated = "2026-12-18T03:21:40Z"
labels = ["creates:examples/hello/**"]
scope = ["examples/hello/**", "crates/quartzite/qz/tests/examples.rs"]

[[acceptance]]
text = "qz build of examples/hello exits 0 and prints the usart1 take line; the designed program stops at named not-built messages (nextest in qz examples)"
bound = false
+++
