+++
id = "01MAP5WJET8PJ1994H4RE10EZQ"
title = "A block is not touched before its clock has arrived"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:10Z"
updated = "2026-12-25T10:37:07Z"
idempotency_key = "plan-1-0-H-231"
aliases = ["plan H-231"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "conformance/lithos/differential/qz_g1_noclaims/golden.txt", "conformance/lithos/differential/qz_g1_rename/golden.txt", "conformance/quartzite/_fixtures/differential/esc_noclaims/golden.txt", "conformance/quartzite/_toolchain/e2e/baseline/trace.txt", "conformance/quartzite/_toolchain/e2e/blinky/trace.txt", "crates/quartzite/qz/tests/differential.rs"]

[[acceptance]]
text = "After each gate the start reads the gate register back before the next access; the image of blinky has one load more for each gate; a test with scripted registers fails when a block is written between the store of the gate and its read."
bound = true
+++

Part of: From reset to the first task each step has its order, its longest time and its settings.

Rules: 17.1; 20.0.

Red test: quartzite-mid::runtime::a_gate_is_read_back_before_the_block_is_used.

RM0440 chapter 7 asks for two clocks between a gate and the first access; the read back is the usual way and costs one load. The gate steps in rt/units.rs only write. A first store that is lost shows as a port in its reset state, on some boards only.
