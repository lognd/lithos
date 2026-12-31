+++
id = "01MANV4FPTYPPA7AX7RBDARQ15"
title = "R5-3 the five rules of a wire, read scope by scope (C50101 both sides, C53133, C53136, C53138 to C53140, C50401)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 5
parent = "01MANY4BZK9Y7S6M0WSPF29VTS"
reporter = "logandapp"
created = "2026-12-25T05:35:14Z"
updated = "2026-12-31T23:30:00Z"
idempotency_key = "designer-r5-3"
labels = ["designer-r5", "standalone", "creates:crates/cuprite/cuprite-board/tests/data/wires.txt"]
scope = ["crates/cuprite/cuprite-board/**", "conformance/cuprite/reports/erc_incomplete_netlist/**", "crates/cuprite/cuprite-board/tests/data/wires.txt", "crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cuprite-front/src/lib.rs", "crates/cuprite/cuprite-front/src/waiver.rs", "docs/spec/CODES.md"]

[[links]]
kind = "blocked-by"
target = "01MANV4ENKVPGW253MGAH5QKSQ"

[[acceptance]]
text = "a test runs the refuse sides of C53133_*, C53136_*, C53138_*, C53139_*, C53140_*, C50201_undriven_input__ground_against_safe, C50401_rail_source__nothing_behind_a_port, C50401_rail_source__fed_by_an_instance_too, C50101_unconnected_pin__module_* and C50101_unconnected_pin__net_of_open_roles"
bound = true

[[acceptance]]
text = "on each of the 214 boards of wires.txt the first finding is one of those listed for it, with its position, and a board listed as accepted gets none of these codes"
bound = true

[[acceptance]]
text = "erc_incomplete_netlist has unused { din.sig }: nc; in its module and keeps its report"
bound = true
+++

Rules: 7.3 Two sides of one wire (a) to (e). One pass over the instances of each scope, no expansion: a few facts are kept for each net of a module that a port leads out of (kind, safe, edge, feeding pins, no pin or one or more, may that one be left open, named by an entry or not), inner modules first (PROOF.md 8). Oracle: RELEASE_5/cupflat.py check. Red tests: wires_txt_agrees; refuse_sides_of_release_5_wires.

Standalone: Release 5 of the designer: cuprite modules are expanded
