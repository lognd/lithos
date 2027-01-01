+++
id = "01MAP4YXZ0DJGW87X5HHTV6ZGQ"
title = "One table holds the header of every operation of std: what it takes, what it gives, whether it waits"
type = "task"
category = "done"
outcome = "done"
priority = "high"
class = "expedite"
points = 2
parent = "01MAP4YX919MGZ6J50V76FXNVD"
reporter = "logandapp"
created = "2026-12-25T08:26:58Z"
updated = "2027-01-01T03:38:28Z"
idempotency_key = "plan-1-0-E-056"
aliases = ["plan E-056"]
labels = ["1.0", "area-e", "creates:crates/quartzite/quartzite-front/src/ops.rs"]
scope = ["crates/quartzite/quartzite-front/src/lib.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/tests/freeze.rs", "crates/quartzite/quartzite-front/src/ops.rs"]

[[acceptance]]
text = "`set`, `pressed`, `read`, `get`, `duty`, `split` and `print` stand in one table (quartzite-front ops) with the types of their arguments and results, their states and the mark `waits`; the readers of today take their method words from it, and the examples still build and pass the image self-check."
bound = true
+++

Part of: Whether a function waits is known where it is called.

Rules: 15.1; 19.1; 19.1a.

Red test: quartzite-front::freeze::the_headers_of_std_stand_in_one_table.

body.rs and rich.rs know each method by its own piece of code today. The table that R8-3 makes for Flash, DmaChannel and Transfer is this one; the drivers of area H add their rows. A message about an unknown method lists the rows of the type.
