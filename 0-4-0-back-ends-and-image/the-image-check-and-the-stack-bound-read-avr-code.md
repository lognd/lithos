+++
id = "01MAP54HS2WBMB6AQ40YJ4KN3X"
title = "The image check and the stack bound read AVR code"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:30:02Z"
updated = "2026-12-25T08:30:02Z"
idempotency_key = "plan-1-0-B-059"
aliases = ["plan B-059"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emit/src/stack.rs"]
scope = ["crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-emit/src/stage9/layout.rs", "crates/quartzite/quartzite-emit/tests/stage9.rs", "crates/quartzite/quartzite-emit/src/stack.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZEKF75F4Y1S4MQXCES50"

[[links]]
kind = "blocked-by"
target = "01MAP53XDJCWCVFRSM2P4MF6JC"

[[links]]
kind = "blocked-by"
target = "01MAP53Z6FHQMS1ZYW5KKN6ZNJ"

[[links]]
kind = "blocked-by"
target = "01MAP53ZFX0RNBK1SF4AY2VJPP"

[[acceptance]]
text = "The checks AN2 to AN6 and AN8 to AN11 run for the image of a small program for each ATmega part; a changed byte in a handler, a wrong `jmp` in the table and a frame that is one byte off are each found. The stack bound counts the return address of each call, the entry of a handler and the tasks that run at its end."
bound = false
+++

Part of: Functions and images run on ATmega328P and ATmega32U4.

Rules: 24.3; 29.5.3.

Red test: quartzite-emit::stage9::a_wrong_jump_in_the_avr_table_is_found.

29.5.3 leaves the AVR table unread; it is the one table where a slot is code, so AN8 compares the target of each `jmp`. Under `task_level: tail` tasks lie on top of the handler that released them (24.3 rule 4): ~P5T297H (C-142) has the order.
