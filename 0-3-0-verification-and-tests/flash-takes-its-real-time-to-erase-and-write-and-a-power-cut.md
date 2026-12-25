+++
id = "01MAP52PYMNFGFYPWFEJB96A76"
title = "Flash takes its real time to erase and write, and a power cut leaves the word undefined"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:29:02Z"
updated = "2026-12-25T08:45:52Z"
idempotency_key = "plan-1-0-V-041"
aliases = ["plan V-041"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/g4/flash.rs", "creates:crates/quartzite/quartzite-world/tests/flash.rs"]
scope = ["crates/quartzite/quartzite-world/src/g4/flash.rs", "crates/quartzite/quartzite-world/tests/flash.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z9XE0W1RKXNS4GKQZ2DR"

[[links]]
kind = "blocked-by"
target = "01MAP5WYHHK1TR60FDZJNS4YFE"

[[links]]
kind = "blocked-by"
target = "01MAP5X0QA2YW8AFGZ3ZSN1X9P"

[[acceptance]]
text = "An erase of the page beside the running code stalls the core as the bank rule of the part says. A power cut in the middle of a write leaves that double word with an ECC error at the next read, and the store of grow_node still gives the older record."
bound = false
+++

Part of: Buses, storage and sleep exist on the simulated board.

Rules: 25; 24.1.

Red test: quartzite-world::flash::a_cut_write_is_an_ecc_error_after_the_restart.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

To write the same double word twice is an error of the part. After a cut the word may hold the old bits, the new ones or a mix: run the test for all three. A cut during an erase leaves the whole page undefined.
