+++
id = "01M9VNDPJYSWHJ5JK6SQB80T61"
title = "cup check forms the netlist of the blinky sensor board (unpicked generic parts, strap boot mode)"
type = "story"
category = "done"
outcome = "done"
priority = "high"
points = 8
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-15T01:35:10Z"
updated = "2026-12-25T06:39:22Z"
scope = ["crates/cuprite/**", "examples/blinky/**", "docs/spec/**", "crates/quartzite/qz/tests/**", "crates/quartzite/quartzite-front/**", "README.md", "crates/lithos/magnetite/tests/**", "crates/quartzite/qz/Cargo.toml", "docs/build.md", "docs/using_qz.md", "Cargo.lock"]

[[acceptance]]
text = "cup check in examples/blinky writes BoardNetlist@1 and every non-fixture-hash leaf of the authored sensor_board_b fixture matches"
bound = true

[[acceptance]]
text = "qz build reads the published netlist; the hand-written derived/cuprite file and its README caveat are gone"
bound = true

[[acceptance]]
text = "generic resistor, capacitor, inductor and gpio_out parts follow the decision row; a respelled value keeps h_phys"
bound = true
+++
