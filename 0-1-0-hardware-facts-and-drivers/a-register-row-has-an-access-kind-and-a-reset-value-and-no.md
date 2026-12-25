+++
id = "01MAP5WGKD40DJEMT64H86VZ16"
title = "A register row has an access kind and a reset value, and no step breaks the access kind"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:08Z"
updated = "2026-12-25T08:43:08Z"
idempotency_key = "plan-1-0-H-014"
aliases = ["plan H-014"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/quartzite-front/src/facts/syntax.rs", "conformance/quartzite/Q07010*/**", "conformance/quartzite/Q51001*/**", "conformance/quartzite/Q51002*/**", "crates/quartzite/quartzite-front/tests/facts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WEPQAK2Y1TJKKMB3SA7V"

[[acceptance]]
text = "A row without `= <reset>` or `= unknown` is Q07010 at the row; a step that writes an `ro` field is Q51001 and one that reads a `wo` field Q51002, each at the step in the block file; the four cases of Q07010 and both others run on both sides; each row of the G474 files has a reset value."
bound = false
+++

Part of: A fact file has one form for each fact, says where it comes from, and is checked before a driver reads it.

Rules: 17.1; 16.1b.

Red test: conformance/quartzite/Q51001_reg_write_to_ro.

Codes: Q07010 Q51001 Q51002.

facts/build.rs has the three checks of Q07010, its four cases are stubs. No program of 1.0 names a register, so Q51001 and Q51002 speak of sequences in block files. ~23ZM5S4 (V-011) and ~A5KSNRW (V-105) read the reset values.
