+++
id = "01MAP50763GH9502RY6RG0F417"
title = "The known faults of the cores are worked around in the code that we emit"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:41Z"
updated = "2026-12-25T08:45:43Z"
idempotency_key = "plan-1-0-B-024"
aliases = ["plan B-024"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/tests/errata.rs"]
scope = ["crates/quartzite/quartzite-native/src/thumb.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "docs/spec/quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/02_29_5_toolchain_contracts.md", "crates/quartzite/quartzite-native/tests/errata.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZG8S32VGD4ZSS1HV858E"

[[links]]
kind = "blocked-by"
target = "01MAP5WH7EB1FDC707A6RFM58E"

[[acceptance]]
text = "A table lists each published fault of the Cortex-M4 of the G474 and of the Cortex-M0+ and AVR cores of the other parts that concerns instructions or exceptions, with `cannot happen` and the reason, or what we emit. Each handler on the Cortex-M4 ends with `dsb`, and the image check asks for it."
bound = false
+++

Part of: Every operation of the first programs has its instruction on Thumb.

Rules: 16.1a; 29.5.5.

Red test: quartzite-native::errata::a_handler_ends_with_a_barrier.

From memory, check them in the errata notice of Arm and the errata sheet of the part: 838869 (a store just before the return of a handler enters a wrong vector, `dsb` helps), 776924 (float divide under a very short handler), 752770 (load of sp).
