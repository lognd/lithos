+++
id = "01MA5FPN66NX6674VFXDMYJ7PY"
title = "cup: accept --version and --format text|json (lithos 10.1 global flags)"
type = "task"
category = "in-progress"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-18T21:07:36Z"
updated = "2026-12-18T21:08:11Z"
scope = ["crates/cuprite/cup/**"]

[[acceptance]]
text = "cup --version prints 'cup <version> build=none' and exits 0, as qz does; cup check --format json prints one JSON object per line ending in one summary object; --format text is the default; a bad or missing --format value, a repeated flag, and --version with a verb are M00104; tests pin each"
bound = false
+++
