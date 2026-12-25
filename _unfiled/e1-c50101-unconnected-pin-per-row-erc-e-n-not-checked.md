+++
id = "01MA3FFF99VWBQTCY8WHG1T3SV"
title = "E1 C50101 unconnected_pin; per-row erc:E<n> not-checked entries (N14-L505)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-18T02:25:12Z"
updated = "2026-12-25T06:43:28Z"
scope = ["crates/cuprite/cuprite-board/**", "crates/cuprite/cup/**", "conformance/cuprite/**", "examples/**", "docs/spec/cuprite/7_3_board_model.md", "docs/spec/cuprite/7_5_erc_obligations.md", "changelog.d/**", "crates/cuprite/cuprite-front/src/board.rs", "docs/spec/DECISIONS.md", "docs/spec/CODES.md", "conformance/quartzite/_fixtures/bldc_esc/**"]

[[acceptance]]
text = "cup check over every board runs E1 C50101 unconnected_pin (part pins, required port roles, single-pin nets) and the not-checked line names one erc:E<n> entry per v0 row with no running code"
bound = true

[[acceptance]]
text = "the deny-unchecked flag lists erc:E<n> rows and passes only when no erc row and no skipped row remains"
bound = true
+++
