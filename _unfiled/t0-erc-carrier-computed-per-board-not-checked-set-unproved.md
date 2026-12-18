+++
id = "01MA3K8B0R7NTT4BYCX2GDEMZ3"
title = "T0 ERC carrier: computed per-board not-checked set; unproved and no-subject (R1, R2)"
type = "task"
category = "in-progress"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-18T03:31:12Z"
updated = "2026-12-18T03:31:15Z"
scope = ["crates/cuprite/cuprite-board/**", "crates/cuprite/cup/**", "conformance/cuprite/_erc_report/**", "docs/spec/cuprite/7_3_board_model.md", "docs/spec/cuprite/7_5_erc_obligations.md", "changelog.d/**", "docs/notes/ERC_RULINGS.md"]

[[acceptance]]
text = "an unproved erc row prints erc:E<n> unproved and counts as unchecked under --deny-unchecked (M00129)"
bound = false

[[acceptance]]
text = "an empty subject on a complete netlist prints checked: no subject; otherwise the row stays unchecked"
bound = false
+++
