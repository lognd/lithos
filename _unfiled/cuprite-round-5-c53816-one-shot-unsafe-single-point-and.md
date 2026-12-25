+++
id = "01M9Y8WPZSMSM7NH1NP3DBMEDE"
title = "cuprite round 5: C53816 one_shot_unsafe single_point and inline solve"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-16T01:53:54Z"
updated = "2026-12-25T06:40:49Z"
scope = ["crates/cuprite/**", "conformance/**", "changelog.d/**"]

[[acceptance]]
text = "C53816 single_point: a driver pin that reaches the closing nets of both fire and arm is refused; two drivers are accepted (refuse and accept case)"
bound = true

[[acceptance]]
text = "C53816 no_fire and under_fire: the inline solve over the case points refuses a load current outside 0..=i_no_fire with fire or arm open, and below i_all_fire with both closed (refuse and accept cases)"
bound = true

[[acceptance]]
text = "the corpus test fails on a deliberately wrong expectation for C53816"
bound = true
+++
