+++
id = "01M9VVF4673YGVG71RC7TY6GKN"
title = "grimble: skip internal tools, model the real capability uses and stale sorries, bound the nightly mutants job"
type = "bug"
category = "in-progress"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-15T03:20:48Z"
updated = "2026-12-15T03:20:50Z"
labels = ["no-story"]
scope = ["grimble.toml", "design/**", ".github/workflows/nightly.yml", "changelog.d/**"]

[[acceptance]]
text = "grimble check reports no finding under tools/ or COMMS/"
bound = false

[[acceptance]]
text = "grimble check reports no CAP001 error and frob check no CI005"
bound = false

[[acceptance]]
text = "no design sorry names code that exists; remaining PLAN005 and PLAN015 findings are unwritten code"
bound = false
+++
