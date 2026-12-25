+++
id = "01M9VF5RYNY93HR2SCB5XG25BM"
title = "Base CI red since 15ce67dd9: fix or revert the land range after 4e82d68c8"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
parent = "01MANYAPEKS2B92BHXZ2KESZ3P"
reporter = "logandapp"
created = "2026-12-14T23:45:57Z"
updated = "2026-12-25T06:39:13Z"
idempotency_key = "culprit-15ce67dd97a087d9fd885a865b52195a01695659"
labels = ["blocks-lands"]
scope = ["crates/cuprite/cuprite-board/Cargo.toml", "Cargo.lock"]

[[acceptance]]
text = "given the experimental branch, when cargo shear runs, then it reports no issues"
bound = true
+++

Base CI is red. Land commits between the last green run and the first red run:
