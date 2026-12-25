+++
id = "01MA4SBC36P65535FYR7B0SJAP"
title = "E26 bridge netlist check, clauses 1-4 (cuprite-board bridge_netlist)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 8
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-18T14:36:58Z"
updated = "2026-12-25T06:44:40Z"
labels = ["creates:crates/cuprite/cuprite-board/src/bridge_netlist.rs", "creates:crates/cuprite/cuprite-board/tests/bridge_netlist.rs"]
scope = ["crates/cuprite/cuprite-board/src/bridge_netlist.rs", "crates/cuprite/cuprite-board/tests/bridge_netlist.rs", "crates/cuprite/cup/src/check.rs", "conformance/cuprite/C52601_bridge_netlist_mismatch*/**", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/src/lib.rs", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cup/tests/cli.rs", "conformance/cuprite/_fixtures/**", "conformance/cuprite/C52602_gate_float/**"]

[[acceptance]]
text = "for every std.half_bridges and std.chopper instance, the netlist agrees with the declared high/low/driver through the gate-driver and FET pin roles (gate pairing, every gate_*_out used or nc, foreign driver/FET refused, power topology), raising exactly one C52601 bridge_netlist_mismatch per bridge with the first failing FET gate (order high then low) as witness; clause 4 notes bridge_phase_pin:<bridge> when the driver facet states no phase_sh; clause 5 (C52602) stays unbuilt."
bound = true
+++
