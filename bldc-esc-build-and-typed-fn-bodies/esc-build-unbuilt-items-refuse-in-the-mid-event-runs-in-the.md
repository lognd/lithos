+++
id = "01M9WVWHSV2Z621W0RK4JFPNC2"
title = "esc build: unbuilt items refuse in the mid; event runs in the graph"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T12:47:22Z"
updated = "2026-12-25T06:39:48Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "changelog.d/**", "docs/spec_review/**", "COMMS/**", "docs/notes/**", "examples/*/pkgs/lib.st/adc_v2.qzp"]

[[acceptance]]
text = "The mid refuses an unbuilt const, shared or fn at its line; plant and layout are carried and reported"
bound = true

[[acceptance]]
text = "An adc1.eos event run builds: an rt.adc1.eos event unit clears its flag and releases the task to its dispatch level"
bound = true

[[acceptance]]
text = "qz build of the ESC takes plus an event run succeeds"
bound = true
+++
