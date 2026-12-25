+++
id = "01MAP4Z35809DW9FKAJ76GRS15"
title = "Every instruction row gives the bytes that LLVM gives for its text"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:04Z"
updated = "2026-12-25T08:27:04Z"
idempotency_key = "plan-1-0-B-011"
aliases = ["plan B-011"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-mc/tests/assembler.rs"]
scope = ["conformance/quartzite/_toolchain/mc/thumb/gen_vectors.py", "crates/quartzite/quartzite-mc/src/layout.rs", "crates/quartzite/quartzite-mc/tests/thumb.rs", ".github/workflows/ci.yml", "crates/quartzite/quartzite-mc/tests/assembler.rs"]

[[acceptance]]
text = "For each row of the Thumb table and 200 drawn sets of operands (all sets, where a row has fewer) `encode` gives the words that the assembler inside the pinned rustc makes of the text of the row. CI runs it for thumbv7em and thumbv6m; a row with two fields exchanged fails."
bound = false
+++

Part of: A wrong instruction is found by a program that does not share our tables.

Rules: 29.5.4.

Red test: quartzite-mc::assembler::every_row_equals_llvm.

gen_vectors.py has 100 hand picked vectors and names one Windows toolchain. Give each row a text form. Tried with rustc 1.100: the same no_core file assembles FPv4-SP too, and AVR with `asm_experimental_arch` for avr-none.
