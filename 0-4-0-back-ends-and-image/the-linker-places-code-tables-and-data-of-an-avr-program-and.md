+++
id = "01MAP53XDJCWCVFRSM2P4MF6JC"
title = "The linker places code, tables and data of an AVR program and writes its files"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:29:42Z"
updated = "2026-12-25T08:29:42Z"
idempotency_key = "plan-1-0-B-058"
aliases = ["plan B-058"]
labels = ["1.0", "area-b"]
scope = ["crates/quartzite/quartzite-link/src/lib.rs", "crates/quartzite/quartzite-link/src/layout.rs", "crates/quartzite/quartzite-link/src/resolve.rs", "crates/quartzite/quartzite-link/src/elf.rs", "crates/quartzite/quartzite-link/tests/link.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZE1G4ZCC15TNVRSQ00KV"

[[links]]
kind = "blocked-by"
target = "01MAP53T7B1BZ6NRVDWD7XV7BR"

[[acceptance]]
text = "Objects for AVR give an ELF file that `llvm-objdump` reads as AVR code with every call at its target, and a .hex file with the code from address 0 and the first values of `.data` behind it. RAM starts at the address of the part file, and an address of code in a table counts words."
bound = false
+++

Part of: Functions and images run on ATmega328P and ATmega32U4.

Rules: 24.1; 29.5.2.

Red test: quartzite-link::link::an_avr_image_is_read_by_llvm.

`check_arch` in lib.rs refuses all but Thumb (Q07122), `EF_ARM` and `EM_ARM` are fixed in elf.rs. llvm-objdump needs the cpu name to read AVR (tried). Both parts reach all their flash with `call`; `rcall` where it reaches saves 2 bytes.
