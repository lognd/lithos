+++
id = "01M9P3MQSFK3G80PRW3V69TR2Y"
title = "Scaffold Cargo workspace and CI"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAPEKS2B92BHXZ2KESZ3P"
reporter = "logandapp"
created = "2026-12-12T21:48:14Z"
updated = "2026-12-25T06:31:11Z"
labels = ["no-story", "creates:Cargo.toml", "creates:Cargo.lock", "creates:crates/**", "creates:.github/**", "creates:rust-toolchain.toml", "creates:deny.toml", "creates:clippy.toml", "creates:rustfmt.toml", "creates:typos.toml", "creates:README.md", "creates:docs/README.md", "creates:LICENSE*", "creates:grimble-vet.toml", "creates:frob-baseline.toml"]
scope = ["Cargo.toml", "Cargo.lock", "crates/**", ".github/**", "rust-toolchain.toml", "deny.toml", "clippy.toml", "rustfmt.toml", "typos.toml", "frob.toml", "README.md", "docs/README.md", "docs/notes/**", "LICENSE*", "grimble-vet.toml", "frob-baseline.toml"]

[[acceptance]]
text = "Given a clean clone, when CI runs, then fmt clippy nextest and frob check pass"
bound = true
+++

Wave 1; parallel agent with exclusive scope.
