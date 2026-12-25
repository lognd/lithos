+++
id = "01MAP5WSH1BJE9M6QYJWEG7THW"
title = "A fact file holds the items of one closed list, and any other item is refused by name"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:17Z"
updated = "2026-12-25T08:43:17Z"
idempotency_key = "plan-1-0-H-016"
aliases = ["plan H-016"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/facts/**", "conformance/quartzite/Q07120*/**", "crates/quartzite/quartzite-front/tests/facts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WEPQAK2Y1TJKKMB3SA7V"

[[acceptance]]
text = "Each item of the list in H-Q1 is read and has a reader; `search`, `group`, `mode`, `bus`, `channel`, `erratum` and `cache` at the head of a line are refused by name; `region r: data[..] { rw, shared }` is Q07120 at `shared` with the nearest word; every fact file of the repository is read without a row that nobody uses."
bound = false
+++

Part of: A fact file has one form for each fact, says where it comes from, and is checked before a driver reads it.

Rules: 16.1; 16.1b; 24.1a.

Red test: quartzite-front::facts::an_item_outside_the_list_is_refused_by_name.

Codes: Q07120.

Rulings: H-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

`search` is skipped in silence today and the capability words of a region are stored unchecked (facts/build.rs). ~BN6VJV0 (F-033) and ~TA5FDH7 (F-036) build on this list, so it comes first. The case Q07120__cores is full, the main case a stub.
