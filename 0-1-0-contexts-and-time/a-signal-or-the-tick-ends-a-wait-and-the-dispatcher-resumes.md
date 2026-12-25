+++
id = "01MAP4Z1CN1N10WHK3P5578J0Z"
title = "A signal or the tick ends a wait, and the dispatcher resumes the task once"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:02Z"
updated = "2026-12-25T08:45:36Z"
idempotency_key = "plan-1-0-C-042"
aliases = ["plan C-042"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/waits.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/waits.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YXZ0DJGW87X5HHTV6ZGQ"

[[links]]
kind = "blocked-by"
target = "01MAP4YZ681M98PGKC0ABVF464"

[[links]]
kind = "blocked-by"
target = "01MAP4YZF1V7CWWHDCFMKQXVMN"

[[links]]
kind = "blocked-by"
target = "01MAP5WFN5KFQ3TKMQ0P4TMMYN"

[[acceptance]]
text = "`sleep(d)` and a limit `within d` end after d at the earliest and after (ceil(d/T) + 1) * T at the latest. When signal and limit fall into one tick the task goes on once, with the signal. In hello with a queue of 8 bytes `print` waits for the driver, and all 13 bytes leave in order."
bound = false
+++

Part of: A task can wait, and no wait lasts for ever unseen.

Rules: 13.1; 21.1.

Red test: quartzite-mid::waits.rs::signal_and_limit_in_one_tick_resume_once.

One word per wait: idle, waiting, signalled, late; the first change wins in a masked step. The dispatcher counts releases today; a resume is no release and must not change the counts. A limit over 2^31 ticks is refused.
