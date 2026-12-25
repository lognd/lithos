+++
id = "01MAGN2KJ070E4W762WMRKMABY"
title = "E3fix: resistor counts as a pull only to a rail; bus-derived nets get the E3 pull check"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-23T05:13:09Z"
updated = "2026-12-25T06:48:00Z"
labels = ["creates:crates/cuprite/cuprite-board/**", "creates:conformance/cuprite/**", "creates:changelog.d/**"]
scope = ["crates/cuprite/cuprite-board/**", "conformance/cuprite/**", "changelog.d/**"]

[[acceptance]]
text = "A resistor whose far end is ground or a signal net is no pull (C50302 pull_path_count); a bus-derived open_drain net with no pull is refused; tests prove both"
bound = true
+++
