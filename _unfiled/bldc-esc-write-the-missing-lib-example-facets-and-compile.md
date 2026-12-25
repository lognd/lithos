+++
id = "01M9VGSFXV28A52YF9Y4QNX54S"
title = "bldc_esc: write the missing lib.example facets and compile esc_a with cup check"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-15T00:14:13Z"
updated = "2026-12-25T06:39:18Z"
scope = [".gitignore", "conformance/cuprite/_fixtures/pkgs/lib.example/facets.cupp", "conformance/lithos/DEFECTS.md", "crates/cuprite/cup/tests/cli.rs", "examples/bldc_esc/README.md", "examples/bldc_esc/pkgs/lib.example/facets.cupp"]

[[acceptance]]
text = "given examples/bldc_esc, when cup check runs, then board_netlist is formed for esc_a or the first unbuilt construct is named"
bound = true
+++

Nine lib.example facets esc_a places are unwritten, so cup check cannot read the board. Fixture values, byte-identical in the example and the conformance fixtures; then fix whatever else refuses the board.
