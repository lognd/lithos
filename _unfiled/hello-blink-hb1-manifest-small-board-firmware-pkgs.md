+++
id = "01MA5Y85C7M905CGRCHBHX0W2E"
title = "hello_blink HB1: manifest, small board, firmware, pkgs"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-19T01:21:50Z"
updated = "2026-12-25T06:46:33Z"
labels = ["creates:examples/hello_blink/lithos.toml", "creates:examples/hello_blink/board/*.cup", "creates:examples/hello_blink/blink/blink.qz", "creates:examples/hello_blink/pkgs/**", "creates:changelog.d/*hello_blink_example*", "creates:examples/hello_blink/README.md"]
scope = ["examples/hello_blink/lithos.toml", "examples/hello_blink/board/*.cup", "examples/hello_blink/blink/blink.qz", "examples/hello_blink/pkgs/**", "changelog.d/*hello_blink_example*", "crates/quartzite/qz/tests/examples.rs", "examples/hello_blink/README.md"]

[[acceptance]]
text = "cup check, qz check and qz build in examples/hello_blink exit 0 (run and recorded)"
bound = true
+++
