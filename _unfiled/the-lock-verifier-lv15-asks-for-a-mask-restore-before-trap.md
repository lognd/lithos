+++
id = "01MAPRC0NEBJSDPWQCTZ52FMBQ"
title = "The lock verifier (LV15) asks for a mask restore before trap; it must restore only on each path to ret"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
reporter = "logandapp"
created = "2026-12-25T14:06:10Z"
updated = "2026-12-31T15:31:05Z"
idempotency_key = "lv15-no-restore-before-trap"
labels = ["standalone", "creates:crates/quartzite/quartzite-lir"]
scope = ["crates/quartzite/quartzite-lir", "changelog.d/01MB6AK0Z52FMBQLV15TRAP00.fixed.md", "conformance/quartzite/_toolchain/lir/accept/mask_open_to_trap.lir", "crates/quartzite/quartzite-mid/tests/lock_exits.rs"]

[[acceptance]]
text = "A lock body that reaches trap with the mask still raised is accepted by the verifier; a path to ret without the restore is still refused"
bound = true

[[acceptance]]
text = "The tests with ret stay as they are and pass"
bound = true
+++

A panic inside a lock goes to the panic path with the mask still raised; a restore before trap would let a handler see the half-changed object. First check whether the landed LV15 check (from the lock-return bug fix) requires a restore before trap; if it does, take that half out. If it does not, close as wont-fix with that finding.

Standalone: standalone verifier correction from designer note
