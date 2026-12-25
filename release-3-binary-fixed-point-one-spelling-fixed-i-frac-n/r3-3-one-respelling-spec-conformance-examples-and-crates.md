+++
id = "01MANRGQ66708KYTSVZK3WK6KS"
title = "R3-3 one respelling: spec, conformance, examples and crates, with the row N14-M240"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 5
parent = "01MANY4BR1KPYK5MS8T34NXADV"
reporter = "logandapp"
created = "2026-12-25T04:49:30Z"
updated = "2026-12-25T07:40:40Z"
idempotency_key = "designer-r3-3"
labels = ["designer-r3", "standalone"]
scope = ["docs/spec/**", "conformance/**", "examples/**", "crates/**"]

[[links]]
kind = "blocked-by"
target = "01MANRGPYV8P72QWSN84QW1NFS"

[[acceptance]]
text = "0018_notes/run_all.sh ran on the tree and printed 129 hunks, 262, 1,510 and 53 types, 63 and 63 columns, 23 and 16 undecided places (the counts of f55f17793); respell_fixed.py ran on crates"
bound = true

[[acceptance]]
text = "the row N14-M240 stands in DECISIONS.md in place of the name <R3-01>, and the 10 code rows of ROWS.md have the new words in CODES.md, quartzite s32 and lithos 4.11"
bound = true

[[acceptance]]
text = "the spec gates, the grammar gate and the crate tests pass, and no file of the four trees holds sq<, uq< or fixed< with a number behind the comma, the undecided places aside"
bound = true
+++

One change, because the columns of expect.toml move with the types. The undecided places are the ranged form (R3-02, held): they stay as written. The designer ran it on f55f17793: every hunk fits once, all gates pass, grammar gate 3,765 of 3,765. Red test: none, the gates and the crate tests.

Standalone: Release 3 of the designer (messages 0018, 0019): binary fixed point has one spelling
