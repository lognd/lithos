+++
id = "01MAP5424MMXTMW19GQDFT1GZD"
title = "A stream from a data register into a ring is read, typed and owned once"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP541P43S5A2CZKSNPX66J7"
reporter = "logandapp"
created = "2026-12-25T08:29:46Z"
updated = "2026-12-25T08:46:05Z"
idempotency_key = "plan-1-0-C-031"
aliases = ["plan C-031"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "conformance/quartzite/Q31301_*/**", "conformance/quartzite/Q43006_*/**", "crates/quartzite/quartzite-mid/tests/graph.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP520XQQ3GRZ2RH0BM74W1W"

[[links]]
kind = "blocked-by"
target = "01MAP5270KARRM0X0HG9N0AEV2"

[[links]]
kind = "blocked-by"
target = "01MAP54077X9GR0PWXYPCFK9VK"

[[links]]
kind = "blocked-by"
target = "01MAP5XAMAW46WYE76895AM0ZC"

[[acceptance]]
text = "`board.adc.data -> samples: ring<u16, 64> { half -> pack; error -> adc_fault; };` is accepted. A ring of `u32` on that register is Q31301, and a second stream or a second borrower of `samples` is Q43006."
bound = false
+++

Part of: A stream moves a data register into a ring without the core.

Rules: 19.1; 22.2.

Red test: conformance/quartzite/Q31301_stream_element_layout_mismatch.

Codes: Q31301 Q43006.

The element of a ring is the type of the register, so an element that is no plain bits cannot be written (Q43206 is not needed). The ring stands in memory that the channel reaches.
