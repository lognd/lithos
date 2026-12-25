+++
id = "01MAP55AD5MKDKTRWKV2CE32CK"
title = "A form that comes later is refused at its word with the tier code"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54RZ8JEKNWFW2RW25X543"
reporter = "logandapp"
created = "2026-12-25T08:30:28Z"
updated = "2026-12-25T08:30:28Z"
idempotency_key = "plan-1-0-E-226"
aliases = ["plan E-226"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-front/src/outcome.rs", "crates/quartzite/quartzite-front/tests/diag.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5142P62YX4BV4D9CX5MGQ"

[[acceptance]]
text = "Each of `|>`, `!>`, `with { }`, `const fn`, `pure fn`, `no_trap`, a lambda, `atomic { }`, `unreachable`, `anytime`, `on_panic { }`, `on .fault -> restart(..)` and an error with a payload ends with exit 1 and the tier code at its word, never with `not built`."
bound = false
+++

Part of: The pages, the cases and the tier codes of this area say only what 1.0 does.

Rules: 15; 19; 23.

Red test: quartzite-front::diag::every_later_form_of_this_area_ends_in_the_tier_code.

Rulings: E-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

The words stay reserved, so that a later form breaks no program. The message names the form that does the work in 1.0, for example `lock` for `atomic`.
