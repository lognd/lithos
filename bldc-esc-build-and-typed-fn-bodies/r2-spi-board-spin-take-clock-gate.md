+++
id = "01MA14NVF8T2Y3GA9HQHZSHR1W"
title = "R2 spi: board.spiN.take() clock gate"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-17T04:37:58Z"
updated = "2026-12-25T06:41:57Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/spec/quartzite/**", "docs/using_qz.md", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "spi take parses and lowers to the clock gate, the Spi handle value is frozen"
bound = true

[[acceptance]]
text = "every argument and every use of the handle is refused by name, undeclared spi is Q07009, a second take is Q43001"
bound = true

[[acceptance]]
text = "startup S4 writes the peripheral gate for the spi take, example output unchanged"
bound = true
+++
