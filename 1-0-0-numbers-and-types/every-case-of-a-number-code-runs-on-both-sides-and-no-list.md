+++
id = "01MAP55CT1NKS39NNN6BTE5V84"
title = "Every case of a number code runs on both sides, and no list says pending"
type = "chore"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54Y79XVNXGFS6H1HQ1S4F"
reporter = "logandapp"
created = "2026-12-25T08:30:30Z"
updated = "2026-12-25T08:30:30Z"
idempotency_key = "plan-1-0-N-064"
aliases = ["plan N-064"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/qz/tests/numeric_cases.rs", "crates/quartzite/qz/tests/fn_cases_full.rs", "crates/quartzite/qz/tests/pwm_cases.rs", "crates/lithos/lithos-conformance/tests/corpus.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP518JXGMR4Y417BT5S8SX3"

[[links]]
kind = "blocked-by"
target = "01MAP52DF220KY5VKM4WQJXB43"

[[links]]
kind = "blocked-by"
target = "01MAP52Z0KF2AF3QR7CNGD0KR8"

[[links]]
kind = "blocked-by"
target = "01MAP534A8TRYWE4JQJRNZ4E8Q"

[[links]]
kind = "blocked-by"
target = "01MAP536QDRQD1MAN92K65HFRZ"

[[acceptance]]
text = "`PENDING` in numeric_cases.rs and fn_cases_full.rs is empty, the 58 codes of this area that are in 1.0 have no stub case left, and a case whose accept side is broken on purpose fails the run."
bound = false
+++

Part of: The rules of numbers are frozen, tested by machines and written once.

Rules: 32.

Red test: qz::numeric_cases::nothing_is_pending.

`status = full` says today that the files exist, not that qz gives the code: numeric_cases.rs runs 0 of 6 and fn_cases_full.rs 0 of 17.
