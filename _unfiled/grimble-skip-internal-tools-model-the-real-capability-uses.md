+++
id = "01M9VVF4673YGVG71RC7TY6GKN"
title = "grimble: skip internal tools, model the real capability uses and stale sorries, bound the nightly mutants job"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-15T03:20:48Z"
updated = "2026-12-15T03:36:13Z"
labels = ["no-story", "creates:tools/tests/test_design_gate.py"]
scope = ["grimble.toml", "design/**", ".github/workflows/nightly.yml", "changelog.d/**", "tools/tests/test_design_gate.py"]

[[acceptance]]
text = "grimble check reports no finding under tools/ or COMMS/"
bound = true

[[acceptance]]
text = "grimble check reports no CAP001 error and frob check no CI005"
bound = true

[[acceptance]]
text = "no design sorry names code that exists; remaining PLAN005 and PLAN015 findings are unwritten code"
bound = true
+++
