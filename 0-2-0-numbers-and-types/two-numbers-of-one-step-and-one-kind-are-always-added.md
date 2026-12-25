+++
id = "01MAP518JXGMR4Y417BT5S8SX3"
title = "Two numbers of one step and one kind are always added, compared and stored"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:28:15Z"
updated = "2026-12-25T08:28:15Z"
idempotency_key = "plan-1-0-N-025"
aliases = ["plan N-025"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/pairs.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/pct.rs", "crates/quartzite/quartzite-front/src/items/fnbody.rs", "crates/quartzite/quartzite-mid/src/body/duty.rs", "crates/quartzite/quartzite-mid/src/body/pid.rs", "crates/quartzite/quartzite-front/tests/fn_pct_refusals.rs", "crates/quartzite/quartzite-front/tests/numerics.rs", "crates/quartzite/quartzite-front/src/typer/pairs.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50H3SQBRJJ06D6X7EW79C"

[[links]]
kind = "blocked-by"
target = "01MAP50KK0K3J0B8BSZ7Z0YMNP"

[[acceptance]]
text = "A test takes every pair of number types and every operator and finds the four rules: signed beside unsigned fixed of one step adds, percent beside fixed is Q25505, volts beside amperes R25301; no crate source holds Q25517, Q25519 or Q25523."
bound = false
+++

Part of: A value enters a place whole or by a written word.

Rules: 8.1.

Red test: quartzite-front::typer::one_law_for_every_pair_of_number_types.

Rulings: N-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Q25517 stands in body.rs, fnbody.rs and in body/duty.rs and body/pid.rs of the mid end; the other six codes stand in no source. The toolchain already accepts `fixed` times a run-time integer, which the text refuses as Q25523.
