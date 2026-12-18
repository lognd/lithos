+++
id = "01MA3SBJZ1HBG1BSR1MBJF9MDC"
title = "C6: bind NMI and HardFault vector words to a fail-closed trap"
type = "task"
category = "in-progress"
priority = "medium"
points = 2
reporter = "logandapp"
created = "2026-12-18T05:17:50Z"
updated = "2026-12-18T05:31:39Z"

[[acceptance]]
text = "Given a built Thumb example image, when its vector words 2 and 3 are read, then both are non-zero, carry the Thumb bit and point into an executable segment"
bound = false
+++
