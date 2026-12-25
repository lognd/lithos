+++
id = "01MAP4YVWTWQ9QYWSNVYP26FMV"
title = "A random function gives the same trace in the interpreter and as machine code in the emulator"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:26:56Z"
updated = "2026-12-25T08:26:56Z"
idempotency_key = "plan-1-0-B-013"
aliases = ["plan B-013"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-corpus/src/random.rs", "creates:crates/quartzite/quartzite-native/tests/random.rs"]
scope = ["crates/quartzite/quartzite-corpus/src/lib.rs", "crates/quartzite/quartzite-native/Cargo.toml", "crates/quartzite/quartzite-corpus/src/random.rs", "crates/quartzite/quartzite-native/tests/random.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVB89916B99GF7X6D82W"

[[acceptance]]
text = "2,000 functions with branches, loops, calls, slots, memory and traps agree in CI in under a minute. A failure prints its seed and is shrunk to at most 12 operations. With the carry between the two halves of a 64-bit sum taken out of the back end the test fails within 1,000 functions."
bound = false
+++

Part of: A wrong instruction is found by a program that does not share our tables.

Rules: 29.5.1.

Red test: quartzite-native::random::two_thousand_functions_agree.

quartzite-corpus depends on no crate under test, so the generator writes the text form. Build forward from typed values, end each loop by a count, draw corner values often. regolith-rng gives the numbers. The operations come from ops.tsv.
