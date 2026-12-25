+++
id = "01MAP5WF1BF1EYZC2P8SPC12QV"
title = "A write of one field leaves every flag beside it as it is"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:06Z"
updated = "2026-12-25T09:54:24Z"
idempotency_key = "plan-1-0-H-013"
aliases = ["plan H-013"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-mid/src/rt/mmio.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[acceptance]]
text = "`a.ISR.JEOS = true` on the converter stores 0x40 and nothing else; `t.SR.UIF = false` on a timer stores ones everywhere but in bit 0; a field beside a write-one-to-clear flag is stored with that flag at 0; a register with a `wo` field is not read before the store."
bound = true
+++

Part of: A fact file has one form for each fact, says where it comes from, and is checked before a driver reads it.

Rules: 17.1; 16.1b.

Red test: quartzite-mid::runtime::a_field_write_keeps_the_flags_beside_it.

`write` in rt/mmio.rs loads, changes and stores the whole word, so a flag that reads 1 is written back as 1 and is lost. 17.1 has the neutral value of each access kind. The AVR needs this in ADCSRA, UCSR0A and WDTCSR.
