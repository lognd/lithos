+++
id = "01MAP53T7B1BZ6NRVDWD7XV7BR"
title = "Every AVR instruction that we emit has the bytes of LLVM and the cycles of the manual"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:29:38Z"
updated = "2026-12-25T08:29:38Z"
idempotency_key = "plan-1-0-B-051"
aliases = ["plan B-051"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-mc/src/avr.rs", "creates:conformance/quartzite/_toolchain/mc/avr/**", "creates:crates/quartzite/quartzite-mc/tests/assembler.rs"]
scope = ["crates/quartzite/quartzite-mc/src/lib.rs", "crates/quartzite/quartzite-mc/src/avr.rs", "conformance/quartzite/_toolchain/mc/avr/**", "crates/quartzite/quartzite-mc/tests/assembler.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z35809DW9FKAJ76GRS15"

[[acceptance]]
text = "The AVR table has a row for each instruction that back end and startup use. Its words equal those of the assembler in the pinned rustc for both parts, over all registers and drawn constants, and each row states its number of cycles with the page of the instruction set manual."
bound = false
+++

Part of: Functions and images run on ATmega328P and ATmega32U4.

Rules: 29.5.4.

Red test: quartzite-mc::assembler::every_avr_row_equals_llvm.

The assembler takes `--target avr-none`, the cpu name and `asm_experimental_arch` (tried with rustc 1.100). Cycles differ between AVR cores: read the column for AVRe+. Relocations: call, relative jump and branch, data address, low and high byte.
