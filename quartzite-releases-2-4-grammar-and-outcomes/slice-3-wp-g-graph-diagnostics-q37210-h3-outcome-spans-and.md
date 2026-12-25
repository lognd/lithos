+++
id = "01M9R39GAA3CG525RMT8VTRG0B"
title = "Slice 3 WP-G: graph diagnostics: Q37210, H3 outcome, spans and filled templates (rows 126, 127, 88)"
type = "task"
category = "done"
outcome = "done"
priority = "high"
points = 3
parent = "01MANYAMPW4SYD74S6S9W6DPSZ"
reporter = "logandapp"
created = "2026-12-13T16:20:35Z"
updated = "2026-12-25T06:38:12Z"
idempotency_key = "slice3-wp-g"
scope = ["crates/quartzite/quartzite-mid/src/graph/**", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/qz/tests/source.rs"]

[[acceptance]]
text = "given blinky with leaf blink; deleted, when stage 3 runs, then exactly one Q37210 unsupervised_context at the run line (row 126, E12)"
bound = true

[[acceptance]]
text = "given one input per code the graph raises, when stage 3 runs, then the diagnostic renders with render_text, holds no unfilled placeholder and its span lies inside the input; an unsupported form carries its place (row 127)"
bound = true

[[acceptance]]
text = "given blinky with tick: deleted, when stage 3 runs, then Q34401 runtime_entry_missing, the one code of N14-Q264 (row 88, E10)"
bound = true
+++

Package WP-G of docs/notes/slice3_plan.md section 8. Red half first (tests), green half on the same ticket.
