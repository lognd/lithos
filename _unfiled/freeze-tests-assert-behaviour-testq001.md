+++
id = "01MAN2B6A4S6WJ3R1CBRVVXSAJ"
title = "freeze tests assert behaviour (TESTQ001)"
type = "chore"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 1
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-24T22:22:00Z"
updated = "2026-12-25T06:49:28Z"
labels = ["standalone"]
scope = ["crates/lithos/magnetite/tests/freeze.rs", "crates/quartzite/quartzite-front/tests/freeze.rs", "crates/quartzite/quartzite-mid/tests/freeze.rs", "crates/quartzite/qz/tests/freeze.rs", "crates/regolith/regolith-tir/tests/freeze.rs"]

[[acceptance]]
text = "the nine freeze tests flagged TESTQ001 each carry a runtime assertion that fails if the frozen behaviour breaks; frob check reports no TESTQ001"
bound = true
+++

Standalone: standalone test hardening from frob check
