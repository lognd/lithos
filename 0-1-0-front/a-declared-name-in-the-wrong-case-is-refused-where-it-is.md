+++
id = "01MAP50BZ4H0T50T7HC277MA3A"
title = "A declared name in the wrong case is refused where it is declared, with the right spelling"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:45Z"
updated = "2026-12-25T08:27:45Z"
idempotency_key = "plan-1-0-F-018"
aliases = ["plan F-018"]
labels = ["1.0", "area-f"]
scope = ["crates/regolith/regolith-syntax/src/check.rs", "crates/regolith/regolith-syntax/tests/parser.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YW5PVV8EKD1A3ZDXBZG7"

[[acceptance]]
text = "`task blinkLed(..)` (accepted today), `let Cause = ..`, `layout frame { .. }` and a parameter `Led` are R10106 at the name with `blink_led`, `cause`, `Frame` and `led` as the fix; `PA5` in a `.qzp` file stays accepted."
bound = false
+++

Part of: The files of the six first programs are read by one parser, and a wrong form is refused where it stands.

Rules: quartzite 2.1; grammar check 1.

Red test: regolith-syntax::parser::a_declared_name_in_the_wrong_case_is_r10106.

Codes: R10106.

cst_checks.py has check 1; the Rust side refuses only a leading `_`. A leading `_` gives one message, not two.
