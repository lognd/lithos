+++
id = "01MAP515724JCTNGFW69XSQX5W"
title = "`lithos release` checks the board and then runs the release gate"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50XMHZJ690ARCEJF0NVG3"
reporter = "logandapp"
created = "2026-12-25T08:28:11Z"
updated = "2026-12-25T08:28:11Z"
idempotency_key = "plan-1-0-D-054"
aliases = ["plan D-054"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/tests/release_verb.rs"]
scope = ["crates/lithos/lithos-cli/src/**", "crates/lithos/lithos-cli/tests/release_verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZRYS13PDJG9XH5T8F52R"

[[acceptance]]
text = "It runs `cup check`, then `qz build --release`, prints the folder that came out and ends with 0. When qz refuses, its text and exit code come through and no folder is left. No other verb puts anything into derived/release/."
bound = false
+++

Part of: Layout, explanations, pin table and release are verbs of the same command.

Rules: lithos 10.1.

Red test: lithos-cli::release_verb::a_refused_release_leaves_no_folder.

`qz build --release` is refused with M00113 today, which is enough for the first test. Gate, folder and report are area V. The verb is ruled: `lithos release`, not `build --release`.
