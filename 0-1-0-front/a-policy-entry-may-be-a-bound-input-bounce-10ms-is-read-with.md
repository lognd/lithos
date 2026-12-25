+++
id = "01MAP4ZQ9KXCWMCRFZF5S7TAG0"
title = "A policy entry may be a bound: `input.bounce: ..=10ms` is read with its unit"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:24Z"
updated = "2026-12-25T08:27:24Z"
idempotency_key = "plan-1-0-F-121"
aliases = ["plan F-121"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/policy.rs", "crates/quartzite/quartzite-front/src/items/tree.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/tests/items.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[acceptance]]
text = "The button program (its gaps file) gets past line 2 and the checked policy holds the bound 0 s to 10 ms; `input.bounce: ..=10` is refused for its unit, `input.bounce: 10ms` for its form, and `input.bounce: ..=10ms` without a use of the bound is no error."
bound = false
+++

Part of: The policy block says what the program decides, and nothing that cannot be otherwise.

Rules: quartzite 27.5; 10.2.

Red test: quartzite-front::items::a_policy_entry_may_be_a_bound.

The first of the refusals that keep button from being built. PolicyValue has words, integers, quantities and waivers; add the closed interval with a unit.
