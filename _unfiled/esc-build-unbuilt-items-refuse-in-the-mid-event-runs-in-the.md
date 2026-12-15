+++
id = "01M9WVWHSV2Z621W0RK4JFPNC2"
title = "esc build: unbuilt items refuse in the mid; event runs in the graph"
type = "task"
category = "in-progress"
priority = "medium"
points = 5
reporter = "logandapp"
created = "2026-12-15T12:47:22Z"
updated = "2026-12-15T13:03:59Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "changelog.d/**", "docs/spec_review/**", "COMMS/**", "docs/notes/**"]

[[acceptance]]
text = "The mid refuses an unbuilt const, shared or fn at its line; plant and layout are carried and reported"
bound = false

[[acceptance]]
text = "An adc1.eos event run builds: an rt.adc1.eos event unit clears its flag and releases the task to its dispatch level"
bound = false

[[acceptance]]
text = "qz build of the ESC takes plus an event run succeeds"
bound = false
+++
