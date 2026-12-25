+++
id = "01MAP516AWXEV2DWQZN6SN08YH"
title = "QEMU computes what our emulator computes, and takes exceptions in the same order"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50JX8NDF89T86HA0VQRFW"
reporter = "logandapp"
created = "2026-12-25T08:28:12Z"
updated = "2026-12-25T08:28:12Z"
idempotency_key = "plan-1-0-B-016"
aliases = ["plan B-016"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/tests/qemu.rs"]
scope = [".github/workflows/ci.yml", "crates/quartzite/quartzite-emu/tests/qemu.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVWTWQ9QYWSNVYP26FMV"

[[links]]
kind = "blocked-by"
target = "01MAP4Z3E6MHA5C1G9TH6D9H9Y"

[[acceptance]]
text = "In CI 2,000 random functions and 200 programs that set exceptions pending at random places run on a Cortex-M4 board of `qemu-system-arm`. Results, order of entries, stacked words and masks are those of our emulator; two pending exceptions taken in the wrong order by ours are found."
bound = false
+++

Part of: A wrong instruction is found by a program that does not share our tables.

Rules: 29.5.1; 29.5.4.

Red test: quartzite-emu::qemu::qemu_agrees_on_random_functions.

Rulings: B-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

Back end, image check and emulator share our reading of the manual; this run does not. QEMU is GPL: a program of the CI machine, started as a process. Results come out by semihosting. Check first whether the board mps2-an386 has its float unit on.
