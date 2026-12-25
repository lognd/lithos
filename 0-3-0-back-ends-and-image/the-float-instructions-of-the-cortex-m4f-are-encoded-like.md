+++
id = "01MAP522YFAFCDHFYXP8ZME682"
title = "The float instructions of the Cortex-M4F are encoded like LLVM does it and run in the emulator"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP51W6VEX5QG0YYA52HZMSG"
reporter = "logandapp"
created = "2026-12-25T08:28:42Z"
updated = "2026-12-25T08:28:42Z"
idempotency_key = "plan-1-0-B-045"
aliases = ["plan B-045"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/tests/float.rs"]
scope = ["crates/quartzite/quartzite-mc/src/layout.rs", "conformance/quartzite/_toolchain/mc/thumb/gen_vectors.py", "conformance/quartzite/_toolchain/mc/thumb/vectors.tsv", "crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-emu/tests/float.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z35809DW9FKAJ76GRS15"

[[links]]
kind = "blocked-by"
target = "01MAP4Z5YDW0F63BNQ6N24FVVC"

[[links]]
kind = "blocked-by"
target = "01MAP522BNRVFKDB8YT01ZPFAG"

[[acceptance]]
text = "Load, store, move, add, subtract, multiply, divide, root, negate, absolute value, compare, convert (both ways, toward zero), push and pop of single precision have rows with the words of LLVM. The emulator gives the bits of the interpreter; one of them before the unit is on is a fault."
bound = false
+++

Part of: Wide values, records and `f32` have code on the Cortex-M4F.

Rules: 29.5.4.

Red test: quartzite-emu::float::each_float_instruction_has_the_bits_of_the_interpreter.

FPv4-SP has no double precision: no row for it. Read the chapter on the FP extension of DDI 0403E. The emulator models the default NaN bit, `vmrs` into the flags, and the extended frame with lazy stacking (FPCCR, FPCAR, CONTROL.FPCA).
