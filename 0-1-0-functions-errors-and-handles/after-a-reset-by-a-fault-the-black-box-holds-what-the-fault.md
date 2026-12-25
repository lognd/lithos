+++
id = "01MAP4ZS7QMX0HZVM4TBS7FBZG"
title = "After a reset by a fault the black box holds what the fault was"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YX919MGZ6J50V76FXNVD"
reporter = "logandapp"
created = "2026-12-25T08:27:26Z"
updated = "2026-12-25T08:45:40Z"
idempotency_key = "plan-1-0-E-115"
aliases = ["plan E-115"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/src/rt/mod.rs", "crates/quartzite/quartzite-front/src/items/runtime.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "docs/spec/quartzite/04_execution_model/s23_errors_optionals_cleanup_panics/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z8V4EM6R31E0W886QMG2"

[[links]]
kind = "blocked-by"
target = "01MAP4ZB8ZRVTMNVKV24D4PMV2"

[[links]]
kind = "blocked-by"
target = "01MAP4ZKYWTRPSSS31TWN1ACPZ"

[[acceptance]]
text = "Whoever enters the panic path hands over a kind and a number. The path writes them into `noinit` with a mark, the hash of the image and a sum; the record survives the reset, and the memory of a cold start is not taken for one."
bound = false
+++

Part of: A fault makes the pins safe, keeps its cause and resets the part, on each of the four processors.

Rules: 23.3.

Red test: quartzite-mid::runtime::the_panic_path_writes_a_record_that_survives_the_reset.

Rulings: E-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

Pins first, record second, reset last (E-Q4). `noinit` exists in the low-level form (DataKind) and in the linker. The stray vectors and the late tasks of area C enter here. `panic: reset_system` writes no record. Fields and kinds of the record are those of page 14, part 7.
