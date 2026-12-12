+++
id = "01M9P53PV66RKKNY9Y23HHK3X9"
title = "regolith-diag: diagnostic object, exit classes, text/JSON rendering, code registry"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
reporter = "logandapp"
created = "2026-12-12T22:13:53Z"
updated = "2026-12-12T22:22:49Z"
idempotency_key = "regolith-diag-impl-1"
scope = ["crates/regolith/regolith-diag/**", "Cargo.lock"]

[[acceptance]]
text = "cargo test -p regolith-diag passes"
bound = true
+++
