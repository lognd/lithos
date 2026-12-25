+++
id = "01MAP4ZZAS7MVSVMFDSBWVB9HR"
title = "A task that is not done by its deadline ends in the panic path at the next tick"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:32Z"
updated = "2026-12-25T08:45:41Z"
idempotency_key = "plan-1-0-C-102"
aliases = ["plan C-102"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/types.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YYMKNZPBC9B4FGA8XMD5"

[[links]]
kind = "blocked-by"
target = "01MAP4ZKYWTRPSSS31TWN1ACPZ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZS7QMX0HZVM4TBS7FBZG"

[[acceptance]]
text = "With a deadline of 1 ms on a tick of 1 kHz a body that needs 1.1 ms enters the panic path at the next tick, and the record of the reset names it. For a task that an interrupt starts this is at most two ticks after its deadline. A body that ends in time never does."
bound = false
+++

Part of: The runtime of a Cortex-M4F keeps every release and stops at a late one.

Rules: 20.2; 21.3.

Red test: quartzite-mid::runtime.rs::a_late_release_enters_the_panic_path.

Rulings: C-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

One release count and one served count exist for each task (rt/units.rs); add the tick count at the release. A new release while the old one is open is late as well. The panic path sets safe levels and resets. A task whose run line counts errors goes on instead: the tick counts one error when it finds the release late and one for each further period (~H0VYXR5 (C-015)). The judge is ref/run_line.py.
