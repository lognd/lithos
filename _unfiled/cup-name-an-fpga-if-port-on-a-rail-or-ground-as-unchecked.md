+++
id = "01MA1EKJ8EX5SA6K7B1R2FGG7Y"
title = "cup: name an fpga_if port on a rail or ground as unchecked (C50301 supply case)"
type = "task"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 1
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-17T07:31:29Z"
updated = "2026-12-25T06:42:06Z"
scope = ["crates/cuprite/**", "changelog.d/**", "conformance/cuprite/**", "docs/spec/CODES.md", "docs/spec/cuprite/**"]

[[acceptance]]
text = "fpga_if_on_supply_named: a rail or ground member that is a port role of an fpga_if port is not refused and board.skipped names rail_output_port"
bound = false

[[acceptance]]
text = "no_port_no_skip: a board with no port role on a rail or ground does not name it"
bound = false

[[acceptance]]
text = "cup_prints_it: cup check prints the name in its not-checked line"
bound = false
+++
