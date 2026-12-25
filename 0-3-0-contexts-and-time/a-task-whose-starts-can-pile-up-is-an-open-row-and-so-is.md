+++
id = "01MAP53JASQM0CHF9RWSR1C8YW"
title = "A task whose starts can pile up is an open row, and so is every row that rests on it"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:30Z"
updated = "2026-12-25T08:29:30Z"
idempotency_key = "plan-1-0-C-088"
aliases = ["plan C-088"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/rta_open.rs"]
scope = ["crates/quartzite/quartzite-mid/src/graph/**", "crates/quartzite/quartzite-mid/tests/rta_open.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZK3VF9PBHGZVWT4XJR5W"

[[links]]
kind = "blocked-by"
target = "01MAP52BNGHZ1RBGK6TYM4KJBH"

[[acceptance]]
text = "With two tasks that signal one event, the task it starts prints `starts_can_pile_up(<event>)` and the task below it `rests_on(<row>)`; with `every >= 100ms` on the arrow both have numbers. A build accepts open rows, a release does not without a waiver."
bound = false
+++

Part of: Each number of the response-time table comes from the program or from its code.

Rules: page 12, 12.5.

Red test: quartzite-mid::rta_open::two_signallers_leave_the_row_open.

A signal in a loop, a source with several events and a third signaller are the same case. The words are those of the vectors.
