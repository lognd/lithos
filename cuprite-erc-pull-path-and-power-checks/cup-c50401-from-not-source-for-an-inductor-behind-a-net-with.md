+++
id = "01MA28GFVD9VN12PQR1SWWJMBN"
title = "cup: C50401 from_not_source for an inductor behind a net with a rail-anode diode"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-17T15:04:11Z"
updated = "2026-12-25T06:42:34Z"
scope = ["crates/cuprite/**", "changelog.d/**", "conformance/cuprite/**", "docs/spec/cuprite/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "catch_diode: a single from entry that is an inductor pin whose other pin is on a net holding a diode cathode with its anode on a rail is refused C50401 note from_not_source"
bound = true

[[acceptance]]
text = "unread_named: any other from entry kind is not read and stays named rail_source"
bound = true

[[acceptance]]
text = "five_examples_identical: cup check of the five examples is unchanged"
bound = true
+++
