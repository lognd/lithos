+++
id = "01MAP55F8YPR3RM3MF1RWKBT71"
title = "Each operation of the low-level form has code on each processor, and those that nobody makes are gone"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54QCCCXZKEFK962S6H2JD"
reporter = "logandapp"
created = "2026-12-25T08:30:33Z"
updated = "2026-12-25T08:30:33Z"
idempotency_key = "plan-1-0-B-132"
aliases = ["plan B-132"]
labels = ["1.0", "area-b"]
scope = ["crates/quartzite/quartzite-lir/src/unit.rs", "crates/quartzite/quartzite-lir/src/text.rs", "crates/quartzite/quartzite-lir/src/verify.rs", "crates/quartzite/quartzite-lir/src/engine.rs", "crates/quartzite/quartzite-lir/tests/verify.rs", "conformance/quartzite/_toolchain/lir/**"]

[[links]]
kind = "blocked-by"
target = "01MAP51WM95QK0NYXYKK40TB6W"

[[links]]
kind = "blocked-by"
target = "01MAP51XX5J3S1MB5TNVCJWKGD"

[[links]]
kind = "blocked-by"
target = "01MAP525VXY62K8H7B8T7AQY2N"

[[links]]
kind = "blocked-by"
target = "01MAP53X42G34AJN4BCGV8PVHS"

[[links]]
kind = "blocked-by"
target = "01MAP53ZFX0RNBK1SF4AY2VJPP"

[[links]]
kind = "blocked-by"
target = "01MAP546NSXC14G7SBEG9JYQX6"

[[acceptance]]
text = "`ops.tsv` says `built` in every row that a program of 1.0 can reach. The modes `.sat` and `.trap` of sum, difference and product, `call_set`, `fcvt` and the type `f64` are gone from verifier, interpreter and text; a unit that writes one does not parse."
bound = false
+++

Part of: The back end is frozen with nothing left over.

Rules: 29.5.1.

Red test: quartzite-native::ops::no_operation_is_without_code.

Rulings: B-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

F-060 waits for it: no program may end with `not built` in the back end. Nothing in quartzite-mid or quartzite-rt makes these operations (searched). rt/lir.rs and the interpreter name them.
