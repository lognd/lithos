+++
id = "01MAP4ZGTZTGVPFKP0R71E3MVN"
title = "The solver of response times gives the numbers of the reference for every program of its vectors"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:18Z"
updated = "2026-12-25T08:27:18Z"
idempotency_key = "plan-1-0-C-086"
aliases = ["plan C-086"]
labels = ["1.0", "area-c", "creates:crates/regolith/regolith-sched/tests/data/response_times.txt"]
scope = ["crates/regolith/regolith-sched/**", "crates/regolith/regolith-sched/tests/data/response_times.txt"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZF5C9Q81QJ3QYHTV3542"

[[acceptance]]
text = "For all 409 programs of ref/response_times.txt the crate gives the same line: every R and W, or the row that misses with its number, or the reason of an open row. It ends on every one of 20,000 random programs, also with more load than processor, and no number falls when a cost grows."
bound = false
+++

Part of: Each number of the response-time table comes from the program or from its code.

Rules: page 12, 12.3 to 12.5.

Red test: regolith-sched::vectors::all_programs_agree.

The interface takes a whole program, because no row can be solved alone. The crate knows no language. Judge: python3 -I response_times.py --check. The rounds are part of the rule: they decide which row is reported.
