+++
id = "01MAP502D9H1VJRXNQNJ5HV0YM"
title = "A constant array is read at an index whose range is proved"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z7WEFRGT0HZ5J31HK596"
reporter = "logandapp"
created = "2026-12-25T08:27:36Z"
updated = "2026-12-25T08:27:36Z"
idempotency_key = "plan-1-0-N-008"
aliases = ["plan N-008"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/tree.rs", "crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-mid/src/body/mod.rs", "examples/fade/fade/fade.qz", "conformance/quartzite/Q45302_index_may_be_out_of_range/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z89BTB99AF5H3ABEXZNF"

[[links]]
kind = "blocked-by"
target = "01MAP4ZHCWGRJ9BENJ65GNDS2T"

[[links]]
kind = "blocked-by"
target = "01MAP4ZJTM03SZJ7BWTX4X67K2"

[[links]]
kind = "blocked-by"
target = "01MAP5005DNAK6XH7D2GFSHTP9"

[[acceptance]]
text = "examples/fade writes `const steps: [8]pct<u16>` and `l.duty(steps[i])` in place of its seven branches, its image holds the 16 bytes of the table in flash and its test passes; with `i: int<0..=8>` the index is Q45302 and names 0..=8 and 0..8."
bound = false
+++

Part of: The first programs can write the numbers of their first page.

Rules: 14.0; 3.1.

Red test: quartzite-front::numerics::an_index_inside_its_array_is_read.

Codes: Q45302.

The range of `steps[i]` is the hull of the eight constants (0% to 100%), not that of `pct<u16>`, or the duty is Q25513. `path_form` in tree.rs reads only `[int..int]` after a name; the case of today has a constant index.
