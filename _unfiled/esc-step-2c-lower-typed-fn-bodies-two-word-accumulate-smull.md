+++
id = "01M9XKPG0RS6XTYSY5D8Y6ZQVX"
title = "ESC step 2c: lower typed fn bodies (two-word accumulate, smull/smlal)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T19:43:30Z"
updated = "2026-12-25T06:40:15Z"
scope = ["crates/quartzite/**", "docs/spec/DECISIONS.md", "docs/spec/quartzite/**", "docs/notes/**", "examples/bldc_esc/**", "conformance/quartzite/**", "conformance/lithos/**", "changelog.d/**", "design/caps/**", "tools/quartzite_body_vectors.py"]

[[acceptance]]
text = "given a typed fn of the prelude, when the front types it, then it exports a typed op list whose exact evaluation equals the point-mode vectors"
bound = true

[[acceptance]]
text = "given a typed fn, when the mid lowers it, then a verified LIR unit holds one function per built fn and the interpreter returns the hand-computed vectors"
bound = true

[[acceptance]]
text = "given a two-word accumulate, when the Thumb backend lowers it with the smull and smlal rows, then the emulator returns the same values as the interpreter"
bound = true

[[acceptance]]
text = "given a unit that needs smull on an architecture without the row, then the backend reports hardware_absent naming the row"
bound = true

[[acceptance]]
text = "given a fn still unbuilt, then it stays a refusal naming its form"
bound = true
+++
