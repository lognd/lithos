+++
id = "01MAP52KR3002DDQQQTME1D991"
title = "`arm` closes the arm element and reads the load before the channel counts as armed"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:59Z"
updated = "2026-12-25T08:45:50Z"
idempotency_key = "plan-1-0-E-072"
aliases = ["plan E-072"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/quartzite-mid/tests/body.rs", "docs/spec/quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/**"]

[[links]]
kind = "blocked-by"
target = "01MAP520XQQ3GRZ2RH0BM74W1W"

[[links]]
kind = "blocked-by"
target = "01MAP52C8RQK90CFQB52Y72WGS"

[[links]]
kind = "blocked-by"
target = "01MAP52CWEJKP6SEGY336MC4B9"

[[links]]
kind = "blocked-by"
target = "01MAP52D5QVXJDZ52SCDFSPMDQ"

[[links]]
kind = "blocked-by"
target = "01MAP5WM9RYRZVCDS1JWCEPXJ1"

[[acceptance]]
text = "`sq.arm(hold: 10s) within 50ms catch { return; };` drives the arm pin and goes on in `Armed` when the sense chain reads a load; an open or a shorted load ends in `error.Open` or `error.Short` with the arm pin back at its safe level."
bound = false
+++

Part of: A pyro channel fires only after it was armed, in a mode that allows it, and every fault opens it.

Rules: 19.4.

Red test: quartzite-mid::body::arm_with_an_open_load_leaves_the_arm_pin_safe.

Rulings: E-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

The headers join the table of R8-3, with the states of E-Q7. A channel with `sense: none(..)` skips the reading and the report says so.
