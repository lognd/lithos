+++
id = "01MAP5037M6XATQBWRXF2EDEEZ"
title = "A fault resets the part by itself and does not wait for the watchdog"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YX919MGZ6J50V76FXNVD"
reporter = "logandapp"
created = "2026-12-25T08:27:36Z"
updated = "2026-12-25T08:27:36Z"
idempotency_key = "plan-1-0-E-113"
aliases = ["plan E-113"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/src/rt/mod.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "examples/*/pkgs/lib.arm/scb.qzp", "conformance/quartzite/_fixtures/g4/scb.qzp"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z8V4EM6R31E0W886QMG2"

[[links]]
kind = "blocked-by"
target = "01MAP4ZG8S32VGD4ZSS1HV858E"

[[acceptance]]
text = "The last store of the panic path is the reset request of the core (AIRCR at 0xE000ED0C, value 0x05FA0004), and an emulator run that starts at `rt.panic.enter` ends there; a fault before the first kick resets too."
bound = false
+++

Part of: A fault makes the pins safe, keeps its cause and resets the part, on each of the four processors.

Rules: 23.3.

Red test: quartzite-mid::runtime::the_panic_path_ends_with_a_reset_request.

Rulings: E-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

Today the path loops until the watchdog bites, and for ever when it has not started. scb.qzp has ICSR, VTOR and SHPR3; source for the new row: Arm DDI 0403E.e B3.2.6. A barrier before and behind the store, then the loop.
