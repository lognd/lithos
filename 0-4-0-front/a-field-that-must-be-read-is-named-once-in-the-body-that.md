+++
id = "01MAP54K9DTEDX90MX0GZX5YC4"
title = "A field that must be read is named once in the body that takes the value, or the body is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54AGG0744GVZ6DQHK7RNY"
reporter = "logandapp"
created = "2026-12-25T08:30:04Z"
updated = "2026-12-25T08:30:04Z"
idempotency_key = "plan-1-0-F-144"
aliases = ["plan F-144"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/fnbody.rs", "crates/quartzite/quartzite-front/src/types.rs", "conformance/quartzite/Q45802_must_use_field_unread"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4YX0K198THXH682Q9S8PB"

[[acceptance]]
text = "`let r = rx.take() orelse return;` without a word on `r.lost` is Q45802 at the `let`, naming the field; `_ = r.lost;`, a pattern that binds it and passing `r` on whole are accepted; `r.bits()` is not enough."
bound = false
+++

Part of: Numbers, truth values and words are settled for 1.0.

Rules: quartzite 2.2, 20.2.

Red test: conformance/quartzite/Q45802_must_use_field_unread.

Codes: Q45802.

Rulings: F-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

The first program that takes bytes with a `lost` field is the winder. The smaller rule of F-Q9 needs no analysis of paths.
