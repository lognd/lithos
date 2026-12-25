+++
id = "01MAP5WYHHK1TR60FDZJNS4YFE"
title = "Erase, write and lock of the inner flash follow the key rule and report each error"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:22Z"
updated = "2026-12-25T08:43:22Z"
idempotency_key = "plan-1-0-H-253"
aliases = ["plan H-253"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-front/src/items/flash.rs", "creates:crates/quartzite/quartzite-mid/src/flash.rs", "creates:crates/quartzite/qz/tests/flash_run.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/flash.rs", "crates/quartzite/quartzite-mid/src/flash.rs", "crates/quartzite/qz/tests/flash_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1CN1N10WHK3P5578J0Z"

[[links]]
kind = "blocked-by"
target = "01MAP50QRCMW95055098T0TQFB"

[[links]]
kind = "blocked-by"
target = "01MAP5WECRGRM1WTHZGHH5CWW9"

[[links]]
kind = "blocked-by"
target = "01MAP5WF1BF1EYZC2P8SPC12QV"

[[links]]
kind = "blocked-by"
target = "01MAP5WXA9BE6FF091DBT6NZF6"

[[acceptance]]
text = "`f.unlock()`, `f.erase(254)`, `f.write(at: .., data: ..)` and `f.lock()` of Release 8 drive KEYR, CR and SR in the order of the manual; a protected page is `error.Protected`, a failed program `error.Failed`; the task waits by the tick when the page lies in the other bank; a page that holds code or constants is refused at the claim."
bound = false
+++

Part of: What a program keeps outlives a reset or a power cut, and no function calls itself.

Rules: 19.1a; 24.1; 25.

Red test: qz::flash_run::an_erase_follows_the_key_sequence.

Registers KEYR, CR (PER PNB BKER STRT PG LOCK), SR with its error flags, all cleared by a 1. An erase of about 22 ms in the bank of the running code stops the core and its interrupts: ~BT6NZF6 (H-056) says which bank. 8 bytes are two stores with a barrier.
