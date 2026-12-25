+++
id = "01M9R3AJQVB5SVTZN0741X9ES9"
title = "Slice 3 WP-IO: Writer::write_artifact, temp and rename under derived/ (rows 51, 104, 105)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T16:21:10Z"
updated = "2026-12-25T06:38:22Z"
idempotency_key = "slice3-wp-io"
scope = ["crates/lithos/lithos-io/**"]

[[acceptance]]
text = "Given a scratch workspace, when cargo test -p lithos-io --test io runs, then one_writer_atomic_rename, write_artifact_refuses_a_path_outside_derived and a_failed_write_leaves_the_earlier_file_whole pass"
bound = true
+++

Package WP-IO of docs/notes/slice3_plan.md section 8: IC-IO Writer::new and write_artifact (N14-L428, N14-L427); rows 51, 104, 105 red then green.
