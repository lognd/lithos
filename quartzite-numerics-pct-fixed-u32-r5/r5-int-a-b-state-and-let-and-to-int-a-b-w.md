+++
id = "01MA1X29D8A05Q743SCF99ZQB3"
title = "R5: int<a..=b> state and let, and .to(int<a..=b>, w)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-17T11:44:11Z"
updated = "2026-12-25T06:42:24Z"
scope = ["crates/quartzite/**", "conformance/lithos/**", "docs/using_qz.md", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "state/let of int<a..=b> builds; out-of-range init or store refused R25001"
bound = true

[[acceptance]]
text = "bad forms (non-literal, empty, past 32 bits) refused by name"
bound = true

[[acceptance]]
text = "conformance case, using_qz line, N14-L488"
bound = true
+++
