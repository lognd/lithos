+++
id = "01MAP54YZVQR1C89SYAX5YE2RA"
title = "The report says as data who uses each pin of the processor"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:16Z"
updated = "2026-12-25T08:30:16Z"
idempotency_key = "plan-1-0-V-139"
aliases = ["plan V-139"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/quartzite-report/src/**", "crates/quartzite/qz/src/report.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZQVFFD0RG1QMYWDG7NKX"

[[acceptance]]
text = "`report.json` has one entry for each pin of the package: its net, its function, the direction and the item of the program that claims it, or `unused` with the state that the policy gives it. The sum of the entries is the number of pins of the package."
bound = false
+++

Part of: One list of rows carries every answer of a build.

Rules: page 18.

Red test: quartzite-report::pins::each_pin_once.

For `lithos show pins` (D-053).
