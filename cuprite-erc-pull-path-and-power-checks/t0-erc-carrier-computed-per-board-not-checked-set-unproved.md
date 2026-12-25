+++
id = "01MA3K8B0R7NTT4BYCX2GDEMZ3"
title = "T0 ERC carrier: computed per-board not-checked set; unproved and no-subject (R1, R2)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-18T03:31:12Z"
updated = "2026-12-25T06:43:35Z"
labels = ["creates:conformance/cuprite/reports/erc_incomplete_netlist/**", "creates:crates/cuprite/cup/src/erc_report.rs", "creates:crates/cuprite/cuprite-board/src/erc.rs", "creates:crates/cuprite/cuprite-board/tests/erc_complete.rs"]
scope = ["crates/cuprite/cuprite-board/**", "crates/cuprite/cup/**", "conformance/cuprite/_erc_report/**", "docs/spec/cuprite/7_3_board_model.md", "docs/spec/cuprite/7_5_erc_obligations.md", "changelog.d/**", "docs/notes/ERC_RULINGS.md", "conformance/cuprite/reports/erc_incomplete_netlist/**", "crates/cuprite/cup/src/erc_report.rs", "crates/cuprite/cuprite-board/src/erc.rs", "crates/cuprite/cuprite-board/tests/erc_complete.rs", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "an unproved erc row prints erc:E<n> unproved and counts as unchecked under --deny-unchecked (M00129)"
bound = true

[[acceptance]]
text = "an empty subject on a complete netlist prints checked: no subject; otherwise the row stays unchecked"
bound = true
+++
