+++
id = "01MA2E0YD02469RRC0RP77R57G"
title = "cup: C50302 pull_path_count at least one with computable limits; C50401 port-role list refused"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-17T16:40:33Z"
updated = "2026-12-25T06:42:43Z"
scope = ["crates/cuprite/**", "changelog.d/**", "conformance/cuprite/**", "docs/spec/cuprite/**", "docs/spec/CODES.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "pull_at_least_one: C50302 refuses zero pulls only; two pulls pass when the sink limit is provable, are refused by name when it is not computable"
bound = true

[[acceptance]]
text = "port_role_list_refused: from [j1.vin, j2.vin] is C50401 rail_source naming the rule"
bound = true

[[acceptance]]
text = "gates_green: cuprite tests, clippy, fmt, five examples"
bound = true
+++
