+++
id = "01MAP5WZS7T1WTDZVB9JFNAPWB"
title = "A torn word in the store is skipped at the start and never resets the part"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:23Z"
updated = "2026-12-25T08:43:23Z"
idempotency_key = "plan-1-0-H-255"
aliases = ["plan H-255"]
labels = ["1.0", "area-h", "creates:crates/quartzite/qz/tests/flash_run.rs"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/qz/tests/flash_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZS7QMX0HZVM4TBS7FBZG"

[[links]]
kind = "blocked-by"
target = "01MAP5WJ4XDRHBJPBY9XYBX90J"

[[links]]
kind = "blocked-by"
target = "01MAP5WXA9BE6FF091DBT6NZF6"

[[acceptance]]
text = "A double error of the flash code inside the two pages of the store marks that copy as unreadable and the start goes on; the same error in code or constants enters the panic path with the cause `flash`; the interrupt that nothing can mask is bound in each image that has a store."
bound = false
+++

Part of: What a program keeps outlives a reset or a power cut, and no function calls itself.

Rules: 25; 23.5.

Red test: qz::flash_run::a_torn_word_is_no_reset.

Rulings: H-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

NOT VERIFIED: on the G4 a double error raises NMI and FLASH_ECCR has the address (RM0440 chapter 3, error code correction). Without this ticket a device whose power failed during a save would reset for ever at its start. ECCD is cleared by a 1.
