+++
id = "01MA17ACMWZP3Q5GE3RXJF0M1S"
title = "cup: E4 rail from [..] list form and C50401 rail_source source count; split C50301 message by cause"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-17T05:24:08Z"
updated = "2026-12-25T06:41:59Z"
scope = ["crates/cuprite/**", "changelog.d/**", "conformance/cuprite/**", "docs/spec/CODES.md", "docs/spec/cuprite/**", "docs/spec/cuprite/cards/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "rail_list_form: a rail written from [a, b, ..] is read and its entries enter the netlist, a pin in two member lists still refused"
bound = true

[[acceptance]]
text = "rail_extra_source: a rail member that is a port source role or a power_out pin and is not listed after from is refused as C50401 rail_source with the count, and the listed form is accepted"
bound = true

[[acceptance]]
text = "rail_source_unread: a rail with a listed entry that is not a port source role or a power_out pin is named in skipped as rail_source, never refused"
bound = true

[[acceptance]]
text = "contention_cause: C50301 driver_contention names its cause, a net or a rail or ground, in the message and shows no placeholder"
bound = true

[[acceptance]]
text = "rail_list_conduct: every entry of a from list is a member of the rail in the conduction groups and the layout view"
bound = true
+++
