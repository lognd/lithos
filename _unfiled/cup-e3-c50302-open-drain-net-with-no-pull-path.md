+++
id = "01MA1ENN6QQ33W2YN0VJCYT922"
title = "cup: E3 C50302 open-drain net with no pull path"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-17T07:32:37Z"
updated = "2026-12-25T06:42:07Z"
scope = ["crates/cuprite/**", "changelog.d/**", "conformance/cuprite/**", "docs/spec/CODES.md", "docs/spec/cuprite/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "pull_path_zero_refused: an open_drain net with only fully read members and no resistor, no internal pull is C50302 pull_path_count naming the net"
bound = true

[[acceptance]]
text = "pull_path_counts_accepted: an external resistor, gpio.in_pu, a pull(up) suffix or a reset pull_up pin with no stated function each count as a pull path"
bound = true

[[acceptance]]
text = "pull_path_unread_named: a connector or port-role member leaves the net unchecked by name pull_path, never refused"
bound = true

[[acceptance]]
text = "corpus_cases_pass: the C50302 peripheral_pull and program_pull cases run both sides"
bound = true
+++
