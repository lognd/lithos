+++
id = "01MAP4Z7A1CEHQCR46RVWH9X8C"
title = "A name that is declared twice in one scope is refused, and both places are named"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 1
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:08Z"
updated = "2027-01-02T07:06:12Z"
idempotency_key = "plan-1-0-F-094"
aliases = ["plan F-094"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/fnbody.rs", "crates/quartzite/quartzite-front/tests/items.rs", "conformance/quartzite/C53126_block_name_taken__quartzite/accept/src/main.qz", "conformance/quartzite/C53126_block_name_taken__quartzite/card.md", "conformance/quartzite/C53126_block_name_taken__quartzite/expect.toml", "conformance/quartzite/C53126_block_name_taken__quartzite/refuse/src/main.qz"]

[[acceptance]]
text = "`task blink` twice in one file or in two, `let k` twice in one body and a `let` with the name of a parameter are refused at the second place, naming the first. Today the first two are `not built` and the last two are accepted."
bound = true
+++

Part of: A name means one thing, and an unknown one is answered with the nearest.

Rules: N14-L443; N14-M243 (the same rule for boards).

Red test: quartzite-front::items::a_name_declared_twice_names_both_places.

Rulings: F-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

`Reading::declare` has the first two. cuprite has C53126 for the same rule: one code for both products is the smaller registry. Register it here, with its full case.
