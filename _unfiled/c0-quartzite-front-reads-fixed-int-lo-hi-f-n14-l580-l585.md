+++
id = "01MA4CMMWNH7T1GP2QPZ3MEGNM"
title = "C0: quartzite-front reads fixed<int<lo..=hi>, f> (N14-L580..L585 follow-up)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-18T10:54:50Z"
updated = "2026-12-18T13:27:02Z"
labels = ["creates:conformance/lithos/R25001_narrowing_without_mode__fixed_int_range_target/**", "creates:changelog.d/*.md"]
scope = ["crates/quartzite/quartzite-front/**", "conformance/lithos/R25001_narrowing_without_mode__fixed_int_range_target/**", "changelog.d/*.md"]

[[acceptance]]
text = "fixed<int<lo..=hi>, f> is read in state, let, fn param, fn result and .to target with the exact interval; every refused spelling fails closed; whole-package tests green"
bound = true
+++
