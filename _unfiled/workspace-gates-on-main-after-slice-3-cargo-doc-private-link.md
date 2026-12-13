+++
id = "01M9RDSZ97J4YZ2JN09X08RCG5"
title = "Workspace gates on main after slice 3: cargo doc private link, cargo shear qz deps, typos test misspellings and part names"
type = "chore"
category = "in-progress"
priority = "high"
points = 1
reporter = "logandapp"
created = "2026-12-13T19:24:20Z"
updated = "2026-12-13T19:24:22Z"
scope = ["crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/qz/Cargo.toml", "typos.toml", "Cargo.lock", "changelog.d/**"]

[[acceptance]]
text = "Given main, when RUSTDOCFLAGS=-D warnings cargo doc --workspace --no-deps, cargo shear and typos run, then each exits 0"
bound = false
+++
