+++
id = "01M9PF02PDTAHZY9GTNB124YDD"
title = "Grimble code model rework: generator reads 14.2 fences, layer lint"
type = "task"
category = "todo"
priority = "medium"
points = 5
reporter = "logandapp"
created = "2026-12-13T01:06:40Z"
updated = "2026-12-13T01:06:47Z"
labels = ["creates:tools/layer_lint.py", "creates:grimble.lock"]
scope = ["design/model.grmb", "design/caps/**", "tools/arch_to_grmb.py", "tools/layer_lint.py", "tools/tests/**", "grimble-vet.toml", "grimble.lock", "changelog.d/**"]

[[acceptance]]
text = "Given spec 14.2 crate-graph and crate-layers fences, when tools/arch_to_grmb.py runs, then design/model.grmb is generated from them (no copied tables) and --check holds"
bound = false

[[acceptance]]
text = "Given cargo metadata, when tools/layer_lint.py runs, then every built crate edge is checked against the 14.2 fences, with self-tests"
bound = false
+++

Per audit r2 grimble_code.md. Success measured by direct grimble check error counts.
