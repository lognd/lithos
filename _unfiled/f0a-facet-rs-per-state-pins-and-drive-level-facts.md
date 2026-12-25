+++
id = "01MA7DCGDBKJKN6HHVFEGS6YTM"
title = "F0a: facet.rs per-state pins and drive/level facts"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-19T15:05:35Z"
updated = "2026-12-25T06:47:56Z"
labels = ["creates:crates/cuprite/cuprite-front/tests/facet_pins.rs"]
scope = ["crates/cuprite/cuprite-front/src/facet.rs", "crates/cuprite/cuprite-board/tests/facet_elements.rs", "changelog.d/*", "crates/cuprite/cuprite-front/tests/facet_pins.rs"]

[[acceptance]]
text = "facet reader carries voh_min, vil_max, vih_min, ioh, role, gate_out_state per power state and per-state pins key as written; absent stays empty; unknown pin keys still accepted; malformed value is R10201 syntax_unexpected"
bound = true
+++
