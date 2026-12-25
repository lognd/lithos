+++
id = "01MAP56N59GF6D5FJ08TPAATWS"
title = "A return inside a lock restores the interrupt mask"
type = "bug"
category = "done"
outcome = "done"
priority = "critical"
class = "expedite"
points = 3
reporter = "logandapp"
created = "2026-12-25T08:31:11Z"
updated = "2026-12-25T09:12:49Z"
idempotency_key = "designer-bug-lock-return"
labels = ["1.0", "standalone", "creates:crates/quartzite/quartzite-mid/tests/lock_exits.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-lir/src/verify.rs", "crates/quartzite/quartzite-mid/tests/lock_exits.rs"]

[[acceptance]]
text = "For a lock with `return`, `orelse return` and `catch return` in it, alone and inside an `if`, every `ret` of the low-level text is behind the restore of the mask that the region read, and in the emulator BASEPRI after each release is what it was before it."
bound = true

[[acceptance]]
text = "The verifier refuses a unit in which one path from mask_raise reaches ret or trap without mask_restore, and names the block."
bound = true
+++

Reported on Dec 25. Program: examples/blinky with a lock whose body returns early. The images of the ten examples do not change: none of them leaves a lock early.

Standalone: a bug on main, not part of the plan
