+++
id = "01MAP5WJ4XDRHBJPBY9XYBX90J"
title = "Faults, vectors and reset flags of the G474 have rows from the manuals"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:09Z"
updated = "2026-12-25T08:43:09Z"
idempotency_key = "plan-1-0-H-036"
aliases = ["plan H-036"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**", "creates:packages/lib.arm/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**", "packages/lib.arm/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1NM4RZGG1T17A81VB30"

[[links]]
kind = "blocked-by"
target = "01MAP5WEPQAK2Y1TJKKMB3SA7V"

[[acceptance]]
text = "CFSR, HFSR, MMFAR, BFAR, SHCSR, AIRCR, CPACR and FPCCR are rows of the core file; each interrupt source that is driven names its vector, its enable bit and its flag, and a vector with several sources lists them; each flag of RCC_CSR maps to a reset cause."
bound = false
+++

Part of: The numbers of the STM32G474 that the first boards and the motor read come from its documents.

Rules: 16.1b; 16.2; 20.2.

Red test: quartzite-front::facts::each_source_names_vector_enable_and_flag.

Arm DDI 0403E.e chapter B3, RM0440 Table 100 and 7.4.28. For ~Y4JZ0DM (E-116), ~9N0AEV2 (C-022) and ~6KA5388 (C-024). OBLRSTF, WWDGRSTF and LPWRRSTF have no cause today. The spare dispatch vectors are those of FDCAN2 and FDCAN3: no driver of 1.0 uses them.
