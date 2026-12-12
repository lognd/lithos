+++
id = "01M9P55VQ8QBVJG5WGJXKCXE7M"
title = "regolith-num and regolith-units: exact numbers, intervals, dimensions, unit table"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
reporter = "logandapp"
created = "2026-12-12T22:15:04Z"
updated = "2026-12-12T22:34:17Z"
idempotency_key = "num-units-t01-t02"
scope = ["crates/regolith/regolith-num/**", "crates/regolith/regolith-units/**", "design/model.grmb"]

[[acceptance]]
text = "cargo test -p regolith-num -p regolith-units passes"
bound = true
+++
