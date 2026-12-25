+++
id = "01MAP5XG37XP8DKN0KPPBXBPQR"
title = "A program can claim a block that std does not drive and call its sequences by name"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5XENDPDNAXQM0GCQNY1RN"
reporter = "logandapp"
created = "2026-12-25T08:43:40Z"
updated = "2026-12-25T08:43:40Z"
idempotency_key = "plan-1-0-H-106"
aliases = ["plan H-106"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/facts/**", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-front/tests/facts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WECRGRM1WTHZGHH5CWW9"

[[links]]
kind = "blocked-by"
target = "01MAP5WT4P7ZB3QDPFNHJSJTPE"

[[acceptance]]
text = "A package of the program holds a block file for the CORDIC unit of the G474; `let c = board.cordic.claim();` and `let y = c.sine(x);` run its sequence and give the value it reads; a second claim is Q43001, an argument that does not fit is refused at the call, and the report lists each such sequence as written by the user."
bound = false
+++

Part of: Each driver is one record that all areas read, and a pin is what the board says it is.

Rules: 16.1b; 17.

Red test: quartzite-front::facts::a_sequence_of_a_user_block_is_called_by_name.

Rulings: H-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The only way of 1.0 to a block without a driver: no program names a register, and C functions only compute (V-Q9). Sequences with a result come from ~HJSJTPE (H-018). The package adds the row of the peripheral when the part file lacks it.
