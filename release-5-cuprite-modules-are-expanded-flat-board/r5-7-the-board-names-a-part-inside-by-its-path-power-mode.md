+++
id = "01MANV4MFW4XT1JJ2392NCXJAX"
title = "R5-7 the board names a part inside by its path: power_mode, axis, refdes, bond, boot, sense_chain, assumed on an instance"
type = "task"
category = "in-progress"
priority = "medium"
class = "expedite"
points = 5
parent = "01MANY4BZK9Y7S6M0WSPF29VTS"
reporter = "logandapp"
created = "2026-12-25T05:35:19Z"
updated = "2027-01-02T00:05:40Z"
idempotency_key = "designer-r5-7"
labels = ["designer-r5", "standalone"]
scope = ["crates/cuprite/cuprite-front/**", "crates/cuprite/cuprite-board/**"]

[[links]]
kind = "blocked-by"
target = "01MANV4GJR8ZMT5SF3X5Z8FR21"

[[acceptance]]
text = "power_mode run { l1.q1: run }, axis gangs and the on of an axis, refdes parts, the at of a bond, a boot record, host(..) and the stages of a sense_chain take a path into an instance and reach the part of the flat board"
bound = false

[[acceptance]]
text = "assumed(net_unreachable, ..) on an instance covers the nets whose name begins with its path and a dot and no other (N14-L901)"
bound = false
+++

Rules: 7.3 What a module may hold, 7.3a, 7.5 E16. Today power_mode with a path is not built and refdes with a path is C53120. Red tests: power_mode_takes_a_path; refdes_takes_a_path; bond_at_a_part_inside; boot_of_a_part_inside; waiver_on_an_instance_covers_its_nets.

Standalone: Release 5 of the designer: cuprite modules are expanded
