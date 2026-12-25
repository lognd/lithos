+++
id = "01MAP4Z40PGA5CFA523ERQRGM8"
title = "A C compiler computes what the interpreter computes for the same random function"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:05Z"
updated = "2026-12-25T08:27:05Z"
idempotency_key = "plan-1-0-B-014"
aliases = ["plan B-014"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emit/src/cc.rs", "creates:crates/quartzite/quartzite-emit/tests/cc.rs"]
scope = ["crates/quartzite/quartzite-emit/src/lib.rs", "crates/quartzite/quartzite-emit/Cargo.toml", ".github/workflows/ci.yml", "crates/quartzite/quartzite-emit/src/cc.rs", "crates/quartzite/quartzite-emit/tests/cc.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVWTWQ9QYWSNVYP26FMV"

[[acceptance]]
text = "The `cc` oracle writes C99 for a unit without floats. gcc and clang of the CI machine give the trace of the interpreter for 2,000 random functions and for each case of `_toolchain/interp`, with wrapped sums, shifts at and over the width and traps of a division among them."
bound = false
+++

Part of: A wrong instruction is found by a program that does not share our tables.

Rules: 29.1; 29.5.1.

Red test: quartzite-emit::cc::the_c_compiler_agrees_on_random_functions.

It judges the meaning of the low-level form, not our encodings. Each operation is a C function over unsigned types: no signed overflow, no shift by the width, no cast of a pointer. Memory is one array of bytes behind functions that write the trace.
