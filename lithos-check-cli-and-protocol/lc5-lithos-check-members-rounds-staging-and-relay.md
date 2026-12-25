+++
id = "01MA67QC1QHGB830YQZAWR9SVE"
title = "LC5: lithos check members, rounds, staging and relay"
type = "task"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 8
parent = "01MANYAH96HRXNARYH62JDK7NA"
reporter = "logandapp"
created = "2026-12-19T04:07:25Z"
updated = "2026-12-25T08:31:19Z"
idempotency_key = "plan-2026-12-19-LC5"
labels = ["creates:conformance/lithos/R26206_*/**", "creates:conformance/lithos/R26207_*/**"]
scope = ["crates/lithos/lithos-cli/src/**", "crates/lithos/lithos-cli/tests/**", "crates/lithos/lithos-io/src/**", "crates/lithos/lithos-io/tests/**", "conformance/lithos/R26206_*/**", "conformance/lithos/R26207_*/**"]

[[links]]
kind = "blocked-by"
target = "01MA5NRM0VBHKY49S4046WSTGJ"

[[links]]
kind = "blocked-by"
target = "01MA67PXW4Z2QHM5Z96MR0CZKD"

[[links]]
kind = "blocked-by"
target = "01MA67Q5DAWHAD5Q4MKRM2KXY7"

[[acceptance]]
text = "nextest lithos-cli::check_rounds passes"
bound = false

[[acceptance]]
text = "nextest lithos-io::staging_swap passes"
bound = false

[[acceptance]]
text = "a refused run leaves .lithos/run/ byte-identical"
bound = false

[[acceptance]]
text = "derived/ unchanged after a plain check"
bound = false

[[acceptance]]
text = "cases R26206 and R26207 flip stub -> full (red first)"
bound = false
+++

Plan: docs/notes/LITHOS_CHECK_PLAN_2026-12-19.md section 3. Needs cargo: yes. Fail closed; every unrun check named; no invented codes (grep CODES.md first, STOP and report if absent). (LC5, size L). Depends on: LC2 ~46WSTGJ, LC3 ~MR0CZKD, LC4 ~RM2KXY7 (LC6 ~KG40E01 may land after; needed by LC7). Spawn members, schedule rounds (bound carry ids + 1, else R26206 schedule_unsettled), duplicate id R26207 carry_id_duplicate, atomic swap .lithos/run.next.<pid>/ -> .lithos/run/ under .lithos/run.lck, --deny-unchecked with a nonempty unrun list = M00129 class 1 nothing written, one 'join:<step> not run' line per unrun step on stderr (plan R8), member crash or bad stream or absent binary = class 3 naming the product (plan R9). Handle PATH, .exe suffix, CRLF.
