+++
id = "01MAP5WH7EB1FDC707A6RFM58E"
title = "The file of the Cortex-M4F gives the cycles of each instruction class and of an exception, at both ends"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:08Z"
updated = "2026-12-25T08:43:08Z"
idempotency_key = "plan-1-0-H-037"
aliases = ["plan H-037"]
labels = ["1.0", "area-h", "creates:packages/lib.arm/**"]
scope = ["crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.arm/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1NM4RZGG1T17A81VB30"

[[links]]
kind = "blocked-by"
target = "01MAP5WEPQAK2Y1TJKKMB3SA7V"

[[acceptance]]
text = "Each class that the Thumb back end emits has its least and its greatest number of cycles; entry, return and the longest entry of an exception have theirs, with and without float registers; the float unit is a row; the part file names the revision of its core and the published faults of that revision that concern code."
bound = false
+++

Part of: The numbers of the STM32G474 that the first boards and the motor read come from its documents.

Rules: 16.1b; B-Q3; C-Q4.

Red test: quartzite-front::facts::each_emitted_class_has_cycles_at_both_ends.

Cortex-M4 TRM (DDI 0439) table of instruction timing, DDI 0403E.e B1.5, errata notice of Arm for the revision in DBGMCU_IDCODE or DS12288. For ~PNG23C0 (C-081), ~RG0F417 (B-024), ~T7AQY2N (B-047), ~5R210BG (B-072) and ~C21BZGM (B-092). The waits of the flash are rows of the part (~JGP4JN2 (H-031)).
