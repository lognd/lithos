+++
id = "01MAP4ZG8S32VGD4ZSS1HV858E"
title = "A barrier, the mask of all interrupts, a wait under it and a new stack pointer have instructions"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:17Z"
updated = "2026-12-25T08:27:17Z"
idempotency_key = "plan-1-0-B-023"
aliases = ["plan B-023"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/tests/masks.rs"]
scope = ["crates/quartzite/quartzite-lir/src/unit.rs", "crates/quartzite/quartzite-lir/src/text.rs", "crates/quartzite/quartzite-lir/src/verify.rs", "crates/quartzite/quartzite-lir/src/engine.rs", "crates/quartzite/quartzite-mc/src/layout.rs", "conformance/quartzite/_toolchain/mc/thumb/vectors.tsv", "crates/quartzite/quartzite-native/src/thumb.rs", "crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-native/tests/masks.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z4J7GPAQS17JK33FFBKA"

[[acceptance]]
text = "`barrier` is `dsb` and `isb`; `mask_raise all` saves PRIMASK and is `cpsid i`; `mask_open` is `cpsie i`; `sp_set` writes MSP; `wait` is `dsb` and `wfi`; `wait_open` sleeps with the mask up and then opens it, so an interrupt that comes before the `wfi` is not slept over. All parts of the tool know them."
bound = false
+++

Part of: Every operation of the first programs has its instruction on Thumb.

Rules: 29.5.1; 29.5.5; 21.1.

Red test: quartzite-native::masks::an_interrupt_before_the_wait_is_not_slept_over.

Rulings: B-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

E-113 needs the barrier in M1, C-044, C-123 and C-131 the rest. BASEPRI cannot do it: an interrupt that it holds back does not end a `wfi` on ARMv7-M (read the wake-up rules of `wfi` in DDI 0403E). On AVR `wait_open` is `sei` and `sleep`.
