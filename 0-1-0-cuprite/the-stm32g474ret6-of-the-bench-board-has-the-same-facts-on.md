+++
id = "01MAP4Z6RQ24ZKJWA6948V18ET"
title = "The STM32G474RET6 of the bench board has the same facts on its own 64 pads"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:07Z"
updated = "2026-12-25T08:27:07Z"
idempotency_key = "plan-1-0-U-192"
aliases = ["plan U-192"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-front/tests/real_parts.rs"]
scope = ["examples/hello_blink/pkgs/lib.st/facets.cupp", "crates/cuprite/cuprite-front/src/facet.rs", "crates/cuprite/cuprite-front/tests/real_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z3QGNWN3597CJ7FNTQG9"

[[acceptance]]
text = "The file gives the 64 pads of the LQFP64 and takes every fact of the chip from the same rows as the CEU6, so that a corrected number changes both; BOOT0 is on pb8, not on pb7 as the file of grow_node says; a test lists the pins that only one of the two packages has."
bound = false
+++

Part of: The processors and small parts of the reference boards have the facts of their data sheets.

Rules: 7.3b.

Red test: cuprite-front::real_parts::the_two_g474_packages_share_their_facts.

The two files of the G474 were written apart and differ. If sharing rows needs a new form, use one file with two packages and say so before building it. grow_node takes the new file in U-217, because its board uses pb8 as the I2C clock.
