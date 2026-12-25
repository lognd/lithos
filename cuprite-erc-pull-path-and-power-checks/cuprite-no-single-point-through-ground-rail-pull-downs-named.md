+++
id = "01MA067E6KXENFNXWMX7N6NS6N"
title = "cuprite: no single_point through ground/rail pull-downs, named one_shot_solve notes, pin-in-two-lists message (R10a)"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-16T19:45:48Z"
updated = "2026-12-25T06:41:34Z"
scope = ["crates/cuprite/cuprite-board/src/conduct.rs", "crates/cuprite/cuprite-board/src/one_shot.rs", "crates/cuprite/cuprite-board/src/one_shot_solve.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/tests/one_shot.rs", "crates/cuprite/cuprite-board/tests/netlist.rs", "conformance/cuprite/C53816_one_shot_unsafe*/**", "docs/spec/cuprite/7_3_board_model.md", "docs/spec/cuprite/7_18_diagnostics.md", "docs/spec/DECISIONS.md", "conformance/cuprite/_fixtures/pkgs/lib.pyro/**", "crates/cuprite/cuprite-front/src/facet.rs", "crates/cuprite/cuprite-board/src/lib.rs", "changelog.d/*7N6NS6N*", "changelog.d/01MA067E6KXENFNXWMX7N6NS6N.*", "crates/cuprite/cuprite-board/tests/data/**"]

[[acceptance]]
text = "A pull-down resistor from a firing gate net to a ground or rail reference no longer joins that net to the drivers of other nets on the reference: no false C53816 single_point; a driver that really closes both channels is still refused"
bound = true

[[acceptance]]
text = "The one_shot_solve notes name the instance and the missing fact (supply v_oc source, or the channel and its switching rds_on row); a switch element reads its paths r band; the supply is read from the rail's feeding port, not an order-dependent member"
bound = true

[[acceptance]]
text = "A pin placed in two member lists is refused naming both lists and both lines"
bound = true

[[acceptance]]
text = "Spec: conduction rule 1 states that a series path ends at a rail or ground reference; one DECISIONS row"
bound = true
+++
