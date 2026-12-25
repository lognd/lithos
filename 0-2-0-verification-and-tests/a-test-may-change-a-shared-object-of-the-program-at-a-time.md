+++
id = "01MAP5127K2MF8SXTTQP1GNCQP"
title = "A test may change a shared object of the program at a time that it names"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:08Z"
updated = "2026-12-25T08:28:08Z"
idempotency_key = "plan-1-0-V-028"
aliases = ["plan V-028"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/qz/src/runner.rs", "crates/quartzite/qz/tests/test_runner.rs", "crates/quartzite/quartzite-obj/src/annotation.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YYMKNZPBC9B4FGA8XMD5"

[[links]]
kind = "blocked-by"
target = "01MAP4ZB8ZRVTMNVKV24D4PMV2"

[[links]]
kind = "blocked-by"
target = "01MAP4ZDFSX22NJS1ZPHCW3XWM"

[[acceptance]]
text = "`drive refs.id: step(0A -> 5A, at: 1ms)` changes the field between two instructions at the first cycle after 1 ms. While a lock on the object is held it waits for the release, so the program never sees a torn value; the result lists the write."
bound = false
+++

Part of: The motor of bldc_esc turns in a test.

Rules: 21.1; 28.4.

Red test: qz::test_runner::a_step_on_a_shared_object_waits_for_the_lock.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Address, layout and lock come from the annotation file of the build, never from a guess at the symbol table. A field of a packed layout is a read and a write of its whole word.
