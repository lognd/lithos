+++
id = "01M9P8QVNT537HJDV0KN02V00V"
title = "regolith-store: content-addressed blob store, BlobRef, gc_plan (T06, IC-STORE)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-12T23:17:19Z"
updated = "2026-12-25T06:34:02Z"
scope = ["crates/regolith/regolith-store/**", "Cargo.lock", "design/model.grmb"]

[[acceptance]]
text = "cargo test and clippy -D warnings pass for regolith-store: M00106/M00118 unit exits, traversal and corrupt-blob refusals, gc_plan never lists a pinned blob, no write call in src"
bound = true
+++
