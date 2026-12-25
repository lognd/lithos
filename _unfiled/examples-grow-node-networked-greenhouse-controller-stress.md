+++
id = "01M9ZYXZBFSGKZP435W1AY3FV7"
title = "examples/grow_node: networked greenhouse controller stress example"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-16T17:38:18Z"
updated = "2026-12-25T06:41:20Z"
labels = ["creates:examples/grow_node/**"]
scope = ["examples/grow_node/**"]

[[acceptance]]
text = "examples/grow_node has board/, firmware/, pkgs/, lithos.toml, README in the template layout"
bound = true

[[acceptance]]
text = "cup check and qz check/build outputs on a temp copy are recorded in the README, with exit codes"
bound = true

[[acceptance]]
text = "every unsupported construct is a README gap and a finding in the stress notes"
bound = true
+++
