+++
id = "01MAP510JDWS9D48H01E3G008C"
title = "A FET whose gate floats while its driver has no supply is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50S4WP16V81319S4K203Q"
reporter = "logandapp"
created = "2026-12-25T08:28:07Z"
updated = "2026-12-25T08:28:07Z"
idempotency_key = "plan-1-0-U-096"
aliases = ["plan U-096"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/bridge_netlist.rs", "conformance/cuprite/C52602_gate_float/**", "examples/bldc_esc/board/esc_a.cup", "examples/bldc_esc/pkgs/*/facets.cupp", "crates/cuprite/cuprite-board/tests/corpus.rs"]

[[acceptance]]
text = "A bridge whose driver file does not say that its outputs are low without supply, and whose gates have no resistor to the source, is C52602 and names the FET; 10 kohm from gate to source, or `gate_out_state` low for `unpowered`, `uvlo` and `reset`, passes; esc_a gets one of the two."
bound = false
+++

Part of: The motor board tells the program its times and limits, and the program is checked against them.

Rules: 7.5 E26 clause 5 (N14-L623).

Red test: conformance/cuprite/C52602_gate_float.

Codes: C52602.

facet.rs already reads gate_out_state. bridge_netlist.rs runs clauses 1 to 4 and leaves erc:E26 on the list of rules not run (check.rs, ERC_NOT_RUN): take it off.
