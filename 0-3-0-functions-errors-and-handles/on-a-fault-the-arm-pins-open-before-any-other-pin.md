+++
id = "01MAP533CZ038T1XV7TP9DT9QP"
title = "On a fault the arm pins open before any other pin"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:15Z"
updated = "2026-12-25T08:29:15Z"
idempotency_key = "plan-1-0-E-076"
aliases = ["plan E-076"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/src/rt/mod.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZN3101X68603SZR4V86B"

[[links]]
kind = "blocked-by"
target = "01MAP52D5QVXJDZ52SCDFSPMDQ"

[[acceptance]]
text = "In apogee_fc the first pin stores of the panic path are the safe levels of the arm nets, then those of the fire nets, then those of all other pins."
bound = false
+++

Part of: A pyro channel fires only after it was armed, in a mode that allows it, and every fault opens it.

Rules: 19.4; 23.5.

Red test: quartzite-mid::runtime::the_panic_path_opens_the_arm_pins_first.

Behind the break stores of 23.5, which apogee_fc has none of for these pins. No generated code writes one of the two nets active, startup included.
