+++
id = "01M9P6CEAV0626ZWFCWRW50NXZ"
title = "regolith-hash: CN, K7 semantic hash encoding, JCS, K8 hash (T04)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-12T22:36:08Z"
updated = "2026-12-25T06:33:04Z"
idempotency_key = "hash-t04"
scope = ["crates/regolith/regolith-hash/**", "Cargo.lock", "design/model.grmb"]

[[acceptance]]
text = "cargo test -p regolith-hash passes and reproduces docs/spec/lithos/04_regolith/vectors byte for byte"
bound = true
+++
