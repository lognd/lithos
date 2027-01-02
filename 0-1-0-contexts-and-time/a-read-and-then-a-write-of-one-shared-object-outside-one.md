+++
id = "01MAP50BDEFHXXD95QQZB0H81F"
title = "A read and then a write of one shared object outside one lock is refused whatever is written"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 1
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:45Z"
updated = "2027-01-02T20:08:32Z"
idempotency_key = "plan-1-0-C-014"
aliases = ["plan C-014"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "docs/spec/CODES.md", "docs/spec/quartzite/06_diagnostics/s32_error_codes/**", "docs/spec/quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md"]

[[acceptance]]
text = "With a second writer of `x`, `let a = x.read(); x.write(0);` is Q34134 at the write. `lock x { x = x + 1; }`, a task that only writes and a task that only reads stay accepted."
bound = true
+++

Part of: Run lines are read in full and each context has one record.

Rules: 21.1.

Red test: quartzite-mid::graph.rs::a_write_after_a_read_of_one_object_needs_one_lock.

`rmw_split` and `split_write` in graph/mod.rs ask whether the written value depends on the value read, so a read and clear loses updates. The code is built; its condition and the text of its row change.
