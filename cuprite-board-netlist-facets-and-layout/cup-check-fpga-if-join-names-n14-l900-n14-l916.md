+++
id = "01MAHF6G3B8EAFJ5G5341E6YRS"
title = "cup check: fpga_if join names (N14-L900, N14-L916)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-23T12:49:40Z"
updated = "2026-12-25T06:48:15Z"
scope = ["crates/cuprite/cup/**", "crates/cuprite/cuprite-board/src/**", "crates/cuprite/cuprite-board/tests/**", "conformance/cuprite/C50301_driver_contention__fpga_*/**", "conformance/cuprite/C51102_io_standard_illegal*/**", "conformance/cuprite/C50101_unconnected_pin*/**", "docs/spec/cuprite/**", "docs/spec/DECISIONS.md", "docs/spec/CODES.md", "docs/spec/lithos/**", "changelog.d/**", "crates/cuprite/cuprite-front/src/board.rs"]

[[acceptance]]
text = "A board with an fpga_if member prints join:E1_fpga_port_set and join:E11_io_standard (and the E2/E3 direction names where direction decides) once each, cup reads no carry, and erc:E11 unproved is not printed for it; spec rows N14-L900 and N14-L916 recorded"
bound = true
+++
