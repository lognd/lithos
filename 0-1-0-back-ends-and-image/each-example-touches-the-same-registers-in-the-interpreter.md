+++
id = "01MAP506AGWW0J3BTYQTB6V2WA"
title = "Each example touches the same registers in the interpreter and as an image"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:40Z"
updated = "2026-12-25T08:27:40Z"
idempotency_key = "plan-1-0-B-015"
aliases = ["plan B-015"]
labels = ["1.0", "area-b"]
scope = ["crates/quartzite/qz/tests/source.rs", "crates/quartzite/qz/tests/examples.rs"]

[[acceptance]]
text = "For every example that has an image the run from reset to the second wait and one run of each bound vector give in the emulator the accesses of the interpreter: same address, width, value and order. A difference prints both lines and the line of the source."
bound = false
+++

Part of: A wrong instruction is found by a program that does not share our tables.

Rules: 29.5.1.

Red test: qz::source::every_example_runs_the_same_in_both_engines.

The cases under e2e do this for a few small programs. TimModel, IwdgModel and HwWorld in qz/tests/source.rs answer polls; flags of PLL, regulator, ADC and I2C are missing. The emulator cannot tell `volatile` from `mmio1`: leave the class out.
