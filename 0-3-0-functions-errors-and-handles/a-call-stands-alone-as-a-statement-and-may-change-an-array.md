+++
id = "01MAP520MKXY8B38AEGZMH2NGA"
title = "A call stands alone as a statement and may change an array or a record behind `&mut`"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:39Z"
updated = "2026-12-25T08:28:39Z"
idempotency_key = "plan-1-0-E-017"
aliases = ["plan E-017"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50RA81FGH29SZVC90N699"

[[links]]
kind = "blocked-by"
target = "01MAP51ZEZAR3GT3EWTJBDA0MV"

[[links]]
kind = "blocked-by"
target = "01MAP51ZRGPY5DQNNCVXSJ5DKJ"

[[links]]
kind = "blocked-by"
target = "01MAP5201SDDB0S9N2S3VXJA8M"

[[acceptance]]
text = "`push(&mut h, x);` on a `static h: [8]u16` changes the array as the table says; `swap(&mut h, &mut h);` is refused at the second `h`; a call with one argument too few is refused with the list of the parameters."
bound = false
+++

Part of: A function has branches, loops, calls and handles, and a call is what the header says.

Rules: 15.1; 19.1.

Red test: quartzite-mid::body::a_call_changes_the_array_behind_its_mut.

One item twice behind `&mut` in one call is Q43006 for data and Q43005 for a handle (19.1a). A call that stands alone and gives an outcome is Q45801 (~9HNQHVM (E-041)).
