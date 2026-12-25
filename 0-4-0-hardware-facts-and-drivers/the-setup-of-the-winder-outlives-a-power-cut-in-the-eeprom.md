+++
id = "01MAP5XCTA9ZYRET094PF0TRXK"
title = "The setup of the winder outlives a power cut in the EEPROM of its processor"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:37Z"
updated = "2026-12-25T08:43:37Z"
idempotency_key = "plan-1-0-H-259"
aliases = ["plan H-259"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-mid/src/store.rs", "creates:crates/quartzite/quartzite-mid/src/eeprom.rs", "creates:crates/quartzite/qz/tests/avr_run.rs"]
scope = ["crates/quartzite/quartzite-mid/src/store.rs", "crates/quartzite/quartzite-mid/src/eeprom.rs", "crates/quartzite/qz/tests/avr_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP53QQ4GK1987X9V9P0KCRW"

[[links]]
kind = "blocked-by"
target = "01MAP548ESWKEW2XRXVWRK92HC"

[[links]]
kind = "blocked-by"
target = "01MAP5X0QA2YW8AFGZ3ZSN1X9P"

[[links]]
kind = "blocked-by"
target = "01MAP5X91YV2Z91SRXABV7B6CM"

[[acceptance]]
text = "The same claim and the same rule with bytes in place of 8-byte words: `st.save(s)` writes one byte at each tick that finds the EEPROM ready, 3.4 ms each, and the task waits; a cut at every byte of three saves in a row keeps a record; an equal byte is not written again; the report prints how many saves the bytes last."
bound = false
+++

Part of: What a program keeps outlives a reset or a power cut, and no function calls itself.

Rules: 25; 18.

Red test: qz::avr_run::a_cut_at_every_byte_keeps_a_setup.

Rulings: H-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

Registers EEAR, EEDR, EECR: EEMPE, then EEPE within 4 clocks, interrupts masked. A write below the voltage of the brown-out fuse can spoil another byte: name it as an assumption (H-257). The handler of nobody may touch EEAR in between.
