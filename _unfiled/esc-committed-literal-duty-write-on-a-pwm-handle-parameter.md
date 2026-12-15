+++
id = "01M9WNFFVY5BYB6H582PBN2A1S"
title = "esc: committed literal duty write on a Pwm handle parameter (D15)"
type = "task"
category = "in-progress"
priority = "medium"
points = 8
reporter = "logandapp"
created = "2026-12-15T10:55:23Z"
updated = "2026-12-15T11:11:14Z"

[[acceptance]]
text = "Given a task whose Pwm parameter is written with a literal duty committed at its own timer's update, when the workspace test suite runs, then the write lowers to one whole-register store of the compare value, a commit at another timer is Q03301 route_none, and every test passes"
bound = false
+++
