+++
id = "01MAP5XDRKGYJV2G8NMZTPMCFS"
title = "The fuses that a program relies on are read at the start and compared"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:38Z"
updated = "2026-12-25T08:43:38Z"
idempotency_key = "plan-1-0-H-257"
aliases = ["plan H-257"]
labels = ["1.0", "area-h", "creates:crates/quartzite/qz/tests/avr_run.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/quartzite-mid/src/rt/units.rs", "conformance/quartzite/Q07004*/**", "crates/quartzite/qz/tests/avr_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WXA9BE6FF091DBT6NZF6"

[[links]]
kind = "blocked-by"
target = "01MAP5X91YV2Z91SRXABV7B6CM"

[[links]]
kind = "blocked-by"
target = "01MAP5XDEBQ6DW9ZXGGTDKMTSG"

[[acceptance]]
text = "`fuses { clock: crystal, bod: 2.7V }` of uno_button is compared with the clock of its board: an ATmega on its inner oscillator is Q07004 at the item; the start reads the fuse bytes and parks with the cause `fuses` when they differ; on the G474 the same item names brown-out level, boot source and watchdog option; the case runs."
bound = false
+++

Part of: From reset to the first task each step has its order, its longest time and its settings.

Rules: 16.1; 26.

Red test: conformance/quartzite/Q07004_fuse_clock_disagreement.

Codes: Q07004.

Rulings: H-Q10 (docs/spec/quartzite/1.0/RULINGS.md).

An ATmega reads its fuses by `lpm` in the window after a write to SPMCSR, the G474 has FLASH_OPTR. A boot loader cannot write fuses: `lithos flash` says what a programmer has to set. An Uno has 2.7 V, too low for 16 MHz: the report says so.
