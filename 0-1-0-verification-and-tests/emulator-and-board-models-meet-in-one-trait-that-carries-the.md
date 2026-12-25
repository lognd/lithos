+++
id = "01MAP4Z2WFY3JZMBQWNXJPJDBR"
title = "Emulator and board models meet in one trait that carries the time in cycles"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:03Z"
updated = "2026-12-25T08:27:03Z"
idempotency_key = "plan-1-0-V-003"
aliases = ["plan V-003"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/Cargo.toml", "creates:crates/quartzite/quartzite-world/src/lib.rs", "creates:crates/quartzite/quartzite-emu/tests/board_trait.rs"]
scope = ["crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emu/Cargo.toml", "docs/spec/quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/02_29_5_toolchain_contracts.md", "docs/spec/lithos/14_implementation_plan/14_2_dependency_dag_and_layers.md", "crates/quartzite/quartzite-world/Cargo.toml", "crates/quartzite/quartzite-world/src/lib.rs", "crates/quartzite/quartzite-emu/tests/board_trait.rs"]

[[acceptance]]
text = "The trait has four calls: load, store, the cycle of the next event, and advance to a cycle, which returns the interrupt lines and a reset request. A program that polls a flag leaves its loop at the first poll after the cycle at which the model sets it."
bound = false
+++

Part of: `qz test` executes the tests of the first six programs.

Rules: 29.5.1; lithos 14.2.

Red test: quartzite-emu::board_trait::a_poll_loop_ends_at_the_cycle_the_model_names.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Area B builds exceptions, priorities and WFI against this trait: agree on it first. InterpWorld in quartzite-lir/src/interp.rs has no time, leave it to the interpreter. 29.5 calls the emulator test-only; change that line.
