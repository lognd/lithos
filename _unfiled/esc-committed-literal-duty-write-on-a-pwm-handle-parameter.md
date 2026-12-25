+++
id = "01M9WNFFVY5BYB6H582PBN2A1S"
title = "esc: committed literal duty write on a Pwm handle parameter (D15)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T10:55:23Z"
updated = "2026-12-25T06:39:39Z"
scope = ["conformance/quartzite/Q03301_route_none__duty_commit_other_timer/accept/src/main.qz", "conformance/quartzite/Q03301_route_none__duty_commit_other_timer/card.md", "conformance/quartzite/Q03301_route_none__duty_commit_other_timer/expect.toml", "conformance/quartzite/Q03301_route_none__duty_commit_other_timer/refuse/src/main.qz", "conformance/quartzite/_fixtures/g4/tim_adv.qzp", "crates/lithos/lithos-conformance/tests/corpus.rs", "crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/duty.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/pwm.rs", "crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/tests/facts.rs", "crates/quartzite/quartzite-front/tests/freeze.rs", "crates/quartzite/quartzite-mid/Cargo.toml", "crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-mid/src/pwm.rs", "crates/quartzite/quartzite-mid/tests/body.rs", "crates/quartzite/qz/tests/examples.rs", "crates/quartzite/qz/tests/pwm_cases.rs", "examples/bldc_esc/pkgs/lib.st/tim_adv.qzp", "examples/blinky/pkgs/lib.st/tim_adv.qzp"]

[[acceptance]]
text = "Given a task whose Pwm parameter is written with a literal duty committed at its own timer's update, when the workspace test suite runs, then the write lowers to one whole-register store of the compare value, a commit at another timer is Q03301 route_none, and every test passes"
bound = true
+++
