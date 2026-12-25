+++
id = "01MAP50PXKFNVM6WSR01VPXE3D"
title = "Every number type of 1.0 may stand wherever a type may stand"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:27:57Z"
updated = "2026-12-25T08:27:57Z"
idempotency_key = "plan-1-0-N-018"
aliases = ["plan N-018"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/ty.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-front/src/typer/ty.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50M4H3ED54T7Q7GCBHN3Q"

[[acceptance]]
text = "One reader takes `bool`, `uN` and `iN` with N from 1 to 64, `int<0..=N>` with a named bound, `fixed`, `pct`, `rot2<u16>` and `<unit><T>` for a const, static, let, parameter, result, shared object and layout field; the test tries every pair."
bound = false
+++

Part of: Every expression is read once, typed once and lowered once.

Rules: 3.1; 4.1; 7.1.

Red test: quartzite-front::typer::every_type_in_every_position.

`ty_of_text` (body.rs), `parse_ty` (decl.rs), `tp` (fnbody.rs) and `layout()` (shared.rs) each know another subset: a shared or a parameter `int<0..=9>` is exit 3. A type that the lowering does not carry yet stays `not built`.
