+++
id = "01MB7EVZC4A8BCD9G6E1506M2J"
title = "R7-5c emitter: call lowering, source items and interrupt fn body, Q34123 interrupt case, Q20324/Q25818/Q25815 cases"
type = "task"
category = "todo"
priority = "medium"
points = 8
reporter = "logandapp"
created = "2027-01-01T01:47:13Z"
updated = "2027-01-01T01:47:13Z"
idempotency_key = "r7-5c-emitter-calls"
labels = ["standalone"]

[[acceptance]]
text = "a call statement lowers so the four Q34123 match cases accept with exit 0"
bound = false

[[acceptance]]
text = "the Q34123 interrupt case is refused (source items, interrupt fn body)"
bound = false

[[acceptance]]
text = "an empty handler in a background task gives no finding, once a background run form exists"
bound = false

[[acceptance]]
text = "the 14 Q20324, 4 Q25818 and Q25815 cases are refused at the word"
bound = false
+++

Standalone: split from R7-5b
