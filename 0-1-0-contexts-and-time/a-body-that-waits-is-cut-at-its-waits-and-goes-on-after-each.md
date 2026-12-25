+++
id = "01MAP4YZ681M98PGKC0ABVF464"
title = "A body that waits is cut at its waits and goes on after each of them"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:00Z"
updated = "2026-12-25T08:27:00Z"
idempotency_key = "plan-1-0-C-041"
aliases = ["plan C-041"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/waits.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/tests/body.rs", "crates/quartzite/quartzite-mid/tests/waits.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YYMKNZPBC9B4FGA8XMD5"

[[acceptance]]
text = "A task body with one wait in an arm of an `if` and two waits after it runs on the interpreter to the end. Its locals keep their values across each wait, it holds no stack while it waits, and its frame is a static whose size the build prints."
bound = false
+++

Part of: A task can wait, and no wait lasts for ever unseen.

Rules: 20.1; 21.1.

Red test: quartzite-mid::waits.rs::a_local_lives_across_a_wait.

First step: every local of a waiting task lives in its frame, one resume number, a branch at the entry. No analysis of which locals live. In M1 only hello waits, so this chain may come last there.
