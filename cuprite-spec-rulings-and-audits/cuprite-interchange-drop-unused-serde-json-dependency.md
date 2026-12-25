+++
id = "01M9Y6MK40JM9YEAQRT7HD1SFX"
title = "cuprite-interchange: drop unused serde_json dependency"
type = "chore"
category = "done"
outcome = "done"
priority = "medium"
points = 1
parent = "01MANYAJB7YH9ZP964FEN2BM20"
reporter = "logandapp"
created = "2026-12-16T01:14:30Z"
updated = "2026-12-25T06:40:44Z"
labels = ["creates:changelog.d/*"]
scope = ["crates/cuprite/cuprite-interchange/Cargo.toml", "Cargo.lock", "changelog.d/*"]

[[acceptance]]
text = "cargo-shear reports no unused dependency in cuprite-interchange"
bound = true
+++
