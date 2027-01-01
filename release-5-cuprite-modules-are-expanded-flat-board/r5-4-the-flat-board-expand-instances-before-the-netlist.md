+++
id = "01MANV4GJR8ZMT5SF3X5Z8FR21"
title = "R5-4 the flat board: expand instances before the netlist, every row of 7.5 reads it"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 8
parent = "01MANY4BZK9Y7S6M0WSPF29VTS"
reporter = "logandapp"
created = "2026-12-25T05:35:15Z"
updated = "2027-01-01T21:56:47Z"
idempotency_key = "designer-r5-4"
labels = ["designer-r5", "standalone", "creates:crates/cuprite/cuprite-board/tests/twins/**"]
scope = ["crates/cuprite/cuprite-front/**", "crates/cuprite/cuprite-board/**", "crates/cuprite/cup/**", "docs/spec/cuprite/7_3_board_model.md", "docs/spec/cuprite/7_5_erc_obligations.md", "crates/cuprite/cuprite-board/tests/twins/**", "conformance/cuprite/reports/erc_incomplete_netlist/expect_report.txt", "crates/regolith/regolith-diag/src/render.rs", "crates/regolith/regolith-diag/tests/render.rs"]

[[links]]
kind = "blocked-by"
target = "01MANV4FPTYPPA7AX7RBDARQ15"

[[acceptance]]
text = "for each of the 38 directories of RELEASE_5/twins the values of board_netlist of modular.cup and of flat.cup are equal, order of the members and of the bonds included, when __ is read as . (h_phys and the source hash aside), and both print the same findings"
bound = true

[[acceptance]]
text = "the entry module is gone from the not checked line, and a board with instances can print checked: no subject; the tests a_module_instance_makes_the_board_incomplete and a_signal_role_of_an_instance_port_is_a_net_member say the opposite"
bound = true

[[acceptance]]
text = "the 14 cases of hunk W32 that wait for it leave NOT_RUN, the codes C53133 and C53136 to C53141 join CHECKED, and corpus.rs passes on both sides of every case"
bound = true
+++

Rule: 7.3 The flat board. The step is a function from the board as read to a board without instances; netlist and rows stay as they are, but a safe on a rail is kept. Names carry the path with a dot; arrays, connectors, unused, boot, testpoints, parasitics, bonds, claims and std patterns inside go along, and a net they name is the flat net that holds it. Parameters are replaced wherever a value stands. With it hunks_r5.py apply <root> 4 goes in. Oracle: cupflat.py netlist. Red test: twins_have_one_netlist.

Standalone: Release 5 of the designer: cuprite modules are expanded
