+++
id = "01M9YXVWCAXJJ6R7W0AW9A3KN0"
title = "std.control.pid refuses an error argument wider than the difference of two Q"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-16T08:00:26Z"
updated = "2026-12-25T06:41:08Z"
scope = ["crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-front/tests/**", "crates/quartzite/qz/tests/pwm_cases.rs", "crates/lithos/lithos-conformance/tests/corpus.rs", "conformance/lithos/R25001_narrowing_without_mode__pid_error_too_wide/**", "docs/spec/DECISIONS.md", "docs/notes/d16_d23_cases_2026-12-16.md", "changelog.d/**"]

[[acceptance]]
text = "qz check refuses pid(2 * (rf.id - i.d), ..) with R25001 naming -131070..=131070"
bound = true

[[acceptance]]
text = "G.1 line and examples/bldc_esc still check and build"
bound = true
+++
