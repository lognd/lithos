+++
id = "01MAP50B467VA47FGKJ8KK3EKS"
title = "The policy of 1.0 has only entries that a check reads"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:45Z"
updated = "2026-12-25T08:27:45Z"
idempotency_key = "plan-1-0-V-085"
aliases = ["plan V-085"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/quartzite-front/src/items/policy.rs", "crates/quartzite/quartzite-front/tests/items.rs", "docs/spec/quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/01_27_5_policy_rule_17.md", "crates/lithos/magnetite/src/read.rs", "conformance/lithos/R25908_spread_kind_differs/**"]

[[acceptance]]
text = "`std.policy` holds the entries of the answer to V-Q7. `time.tick_tolerance`, `retire_waivers`, `min_serials` and `retests` are refused as reserved, an unknown key names the nearest one, and `..board.runtime` in a policy is R25908; none of these ends as `not built`."
bound = false
+++

Part of: Claims and waivers are counted, dated and answered by one thing each.

Rules: 27.5.

Red test: quartzite-front::items::every_policy_entry_is_read_by_a_check.

Codes: R25908.

Rulings: V-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

policy.rs has 14 std entries, OTHER_KEYS and DELETED; the [policy] table of lithos.toml has its own list. Seen on main: an unknown key and `..board.runtime` both end as an uncoded `not built`, exit 3.
