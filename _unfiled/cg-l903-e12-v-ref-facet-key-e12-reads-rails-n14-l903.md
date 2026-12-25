+++
id = "01MAGYE8ZGXFXVXADZ1BM4ZFXY"
title = "CG-L903 E12 v_ref facet key, E12 reads rails (N14-L903)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANYAJB7YH9ZP964FEN2BM20"
reporter = "logandapp"
created = "2026-12-23T07:56:49Z"
updated = "2026-12-25T06:48:05Z"
scope = ["crates/cuprite/cuprite-board/src/ground_reference.rs", "crates/cuprite/cuprite-board/src/erc.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-front/src/facet.rs", "crates/cuprite/cuprite-board/tests/ground_reference.rs", "conformance/cuprite/C51201_ground_reference*/**", "conformance/cuprite/_fixtures/pkgs/lib.fx/**", "docs/spec/DECISIONS.md", "docs/spec/cuprite/**", "docs/spec/CODES.md"]

[[acceptance]]
text = "A facet pin row or part may state v_ref; E12 reads the ground ref of each member pin of a net and of a rail; two unbonded refs refuse with C51201 ground_reference; a pin with two unbonded grounds and no v_ref is unproved: missing_fact <part>.<pin>.v_ref; rail_ground_reference is subject-free"
bound = true
+++
