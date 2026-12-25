+++
id = "01MAP54ZK64RCGQMJXWZ478ZX3"
title = "`lithos show pins` prints each pin of the processor with its net and its use in the program"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:17Z"
updated = "2026-12-25T08:30:17Z"
idempotency_key = "plan-1-0-D-053"
aliases = ["plan D-053"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/tests/show_verb.rs"]
scope = ["crates/lithos/lithos-cli/src/**", "crates/lithos/lithos-cli/tests/show_verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z5D5NAPJ970VJB2HQAKT"

[[links]]
kind = "blocked-by"
target = "01MAP54VECCS3G96ADTTCZT02Z"

[[links]]
kind = "blocked-by"
target = "01MAP54YZVQR1C89SYAX5YE2RA"

[[acceptance]]
text = "For bldc_esc one line for each pad: pin, net, function, level in reset, and the claim or task that uses it; free pins stand at the end with the functions they could have. The table is a golden file, and netlist and report say the same."
bound = false
+++

Part of: Layout, explanations, pin table and release are verbs of the same command.

Rules: lithos 10.1.

Red test: lithos-cli::show_verb::the_pins_of_bldc_esc_are_the_committed_table.

What an engineer opens CubeMX for. No drawing, only the table.
