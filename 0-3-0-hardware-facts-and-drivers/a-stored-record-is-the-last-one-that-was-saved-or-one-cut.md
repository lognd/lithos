+++
id = "01MAP5X0QA2YW8AFGZ3ZSN1X9P"
title = "A stored record is the last one that was saved, or one cut after it, whatever power cuts come"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:24Z"
updated = "2026-12-25T08:43:24Z"
idempotency_key = "plan-1-0-H-254"
aliases = ["plan H-254"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-mid/src/store.rs", "creates:crates/quartzite/quartzite-front/src/items/store.rs", "creates:crates/quartzite/qz/tests/flash_run.rs"]
scope = ["crates/quartzite/quartzite-mid/src/store.rs", "crates/quartzite/quartzite-front/src/items/store.rs", "crates/quartzite/qz/tests/flash_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[links]]
kind = "blocked-by"
target = "01MAP534A8TRYWE4JQJRNZ4E8Q"

[[links]]
kind = "blocked-by"
target = "01MAP53QQ4GK1987X9V9P0KCRW"

[[links]]
kind = "blocked-by"
target = "01MAP5WYHHK1TR60FDZJNS4YFE"

[[links]]
kind = "blocked-by"
target = "01MAP5WZS7T1WTDZVB9JFNAPWB"

[[acceptance]]
text = "`let st = board.store.claim(Settings);` `st.load()` gives the record or `none`, `st.save(s)` writes it; on the flash of the test cuts at each step of three saves in a row never lose a record whose save returned; a record of another layout reads as `none`; an equal record writes nothing; the report prints how many saves the pages last."
bound = false
+++

Part of: What a program keeps outlives a reset or a power cut, and no function calls itself.

Rules: 25.

Red test: qz::flash_run::cuts_at_every_step_keep_a_record.

Rulings: H-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

The rule and its search over all states stand in H-Q7 (store_ref.py, store_all.py): two slots with a counter lose the record after two cuts. Read each word once, into RAM. One behaviour with one proof, so 5 points. ~JB96A76 (V-041) cuts the power in its model.
