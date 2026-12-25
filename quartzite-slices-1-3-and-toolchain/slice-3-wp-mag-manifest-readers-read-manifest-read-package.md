+++
id = "01M9R3AERASQAAMHMB0F9EQPAN"
title = "Slice 3 WP-MAG: manifest readers read_manifest, read_package (rows 41, 101 to 103)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T16:21:06Z"
updated = "2026-12-25T06:38:19Z"
idempotency_key = "slice3-wp-mag"
scope = ["crates/lithos/magnetite/**"]

[[acceptance]]
text = "Given the Blinky manifests and the E1, E3 and member edits, when cargo test -p magnetite --test manifest runs, then unknown_key_is_m00104, a_missing_required_key_is_m00125_naming_the_line_to_add, the_blinky_manifests_read_to_their_values and a_member_manifest_without_its_package_keys_is_m00125 pass"
bound = true
+++

Package WP-MAG of docs/notes/slice3_plan.md section 8: the two IC-MAGNETITE readers (N14-L419); rows 41, 101 to 103 red then green.
