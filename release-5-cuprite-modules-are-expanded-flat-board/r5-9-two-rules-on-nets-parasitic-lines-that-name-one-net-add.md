+++
id = "01MANV4PGCYQHY401JZBG7MGDD"
title = "R5-9 two rules on nets: parasitic lines that name one net add, an open_drain net of one pin owes no pull"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 1
parent = "01MANY4BZK9Y7S6M0WSPF29VTS"
reporter = "logandapp"
created = "2026-12-25T05:35:21Z"
updated = "2027-01-02T04:10:17Z"
idempotency_key = "designer-r5-9"
labels = ["designer-r5", "standalone"]
scope = ["crates/cuprite/cuprite-board/**"]

[[links]]
kind = "blocked-by"
target = "01MANV4DC6EEQ8DH3Z8R5NNEBY"

[[acceptance]]
text = "C51002_bus_rise_time_slow__two_pieces_of_copper and C50302_pull_path_count__one_pin leave NOT_RUN and pass on both sides"
bound = true
+++

Rules: 7.3 Objects (parasitic), 7.5 E3. No module in it. pull_rise.rs reads the first parasitic line of a net and no other today, so a second line hides capacitance. Red tests: the two cases.

Standalone: Release 5 of the designer: cuprite modules are expanded
