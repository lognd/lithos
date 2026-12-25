+++
id = "01MAP50N4398DKVRAP39NM6VE6"
title = "The program of the motor has a tree: arrows, claims, error terms, functions and locked sections"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:27:55Z"
updated = "2026-12-25T08:27:55Z"
idempotency_key = "plan-1-0-F-031"
aliases = ["plan F-031"]
labels = ["1.0", "area-f", "creates:crates/regolith/regolith-syntax/src/tree.rs", "creates:crates/regolith/regolith-syntax/tests/tree.rs", "creates:crates/regolith/regolith-syntax/tests/tree/esc.txt"]
scope = ["crates/regolith/regolith-syntax/src/tree.rs", "crates/regolith/regolith-syntax/tests/tree.rs", "crates/regolith/regolith-syntax/tests/tree/esc.txt"]

[[links]]
kind = "blocked-by"
target = "01MANVH21QDDTK16Y4QZS1H9GF"

[[links]]
kind = "blocked-by"
target = "01MANVH9QZG1D8FH12KDBQVA4G"

[[links]]
kind = "blocked-by"
target = "01MAP4YW5PVV8EKD1A3ZDXBZG7"

[[acceptance]]
text = "esc.qz and prelude.qz print as committed trees: `adc1.eos -> run ..`, `plant`, `unmodelled`, `require .. observe .. proves`, `progress`, `variant`, three functions. `lock q budget 5us { }`, `atomic budget 2us { }` and `catch` parse as 21.1 and release 7 write them."
bound = false
+++

Part of: Every other file of a workspace is read by the same parser.

Rules: quartzite 15, 21.1, 22.2, 23; lithos 3.6.

Red test: regolith-syntax::tree::the_tree_of_the_motor_program_is_the_fixed_text.

The K34 lines (`unmodelled`, `variant within`) have their own reference on the grammar page. Only forms a reference program writes; a form of a later release gets R10213 (F-079).
