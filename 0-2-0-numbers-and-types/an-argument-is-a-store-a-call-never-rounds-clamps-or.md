+++
id = "01MAP51MCX7SSHJ1FRJCWTC0TS"
title = "An argument is a store: a call never rounds, clamps or rescales a typed value by itself"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:28:27Z"
updated = "2026-12-25T08:28:27Z"
idempotency_key = "plan-1-0-N-023"
aliases = ["plan N-023"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-mid/src/body/field.rs", "crates/quartzite/quartzite-mid/src/body/call.rs", "crates/quartzite/quartzite-mid/tests/body.rs", "examples/bldc_esc/firmware/esc.qz"]

[[links]]
kind = "blocked-by"
target = "01MAP50YAS2C2KQZF43QD7X7WD"

[[acceptance]]
text = "A field of step 2^-11 given to a parameter of step 2^-4 is R25009, an `i16` field given to an `i8` parameter is R25001 and a `V` field given to an `A` parameter is R25301, each at the argument; bldc_esc keeps its bytes."
bound = false
+++

Part of: A value enters a place whole or by a written word.

Rules: 3.1; 8.1; 12.1.

Red test: quartzite-mid::body::an_argument_is_never_rounded_silently.

Rulings: N-Q10 (docs/spec/quartzite/1.0/RULINGS.md).

Fail open today: `rescale` in body/field.rs rounds and clamps without a word (N14-L460, against N14-Q298), and the `V` field ends in exit 3. The steps of bldc_esc are equal at every call, so it needs no change.
