+++
id = "01MAP50NCRFSMW2MXVNCD82JSF"
title = "Function bodies go through the one typer and keep the bytes of the motor"
type = "task"
category = "todo"
priority = "high"
points = 5
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:27:55Z"
updated = "2026-12-25T08:27:55Z"
idempotency_key = "plan-1-0-N-016"
aliases = ["plan N-016"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/fnbody.rs", "crates/quartzite/quartzite-front/tests/fn_numerics.rs", "crates/quartzite/qz/tests/fn_cases_full.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50M4H3ED54T7Q7GCBHN3Q"

[[acceptance]]
text = "fnbody.rs has no lexer and no parser of its own, bldc_esc keeps its bytes, a function may write `/_`, `%`, `0x1F`, `.wrap`, `+|` and call another function, and the cases of Q25207, Q25208 and Q25209 move from PENDING to RUN in fn_cases_full.rs."
bound = false
+++

Part of: Every expression is read once, typed once and lowered once.

Rules: 15.1; 3.1.

Red test: quartzite-front::fn_numerics::a_function_reads_what_a_task_reads.

A body outside the present small form is skipped (`Fail::Skip`) and ends as `fn is read and not built`. `Dq`, `AlphaBeta`, `Duty3` and the bounds `+/- auto` move over unchanged.
