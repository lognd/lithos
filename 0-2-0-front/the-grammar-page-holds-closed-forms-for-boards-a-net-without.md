+++
id = "01MAP50WGXQEC6S4MY1XBCFZQD"
title = "The grammar page holds closed forms for boards: a `net` without a kind or a `part` without a type is refused"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:02Z"
updated = "2026-12-25T08:28:02Z"
idempotency_key = "plan-1-0-F-035"
aliases = ["plan F-035"]
labels = ["1.0", "area-f", "creates:tools/grammar/tests/test_closed_forms.py"]
scope = ["docs/spec/lithos/03_syntax/grammar.ebnf.md", "tools/grammar/peg.py", "tools/grammar/indep/peg.py", "tools/grammar/tests/test_closed_forms.py"]

[[links]]
kind = "blocked-by"
target = "01MANV4GJR8ZMT5SF3X5Z8FR21"

[[links]]
kind = "blocked-by"
target = "01MANV4MFW4XT1JJ2392NCXJAX"

[[links]]
kind = "blocked-by"
target = "01MAP4ZKNWF6AAAD8P5R4W60V8"

[[acceptance]]
text = "Each item of a board (`part`, `port`, `ref`, `rail`, `net`, `unused`, `boot`, `power_mode`, `carry`, `require`, `test`, `module`, `inst`) has one production; `net led: { u2.pa5 }`, `part u2;` and `rail v from { a.b }` are refused by both engines, and the ten boards and all board cases parse."
bound = false
+++

Part of: Every other file of a workspace is read by the same parser.

Rules: cuprite 7.2, 7.3; lithos 3.3.

Red test: tools/grammar/tests::test_closed_forms::the_wrong_lines_of_a_board_are_refused.

Rulings: F-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Release 5 (modules, one-sided wires) changes these forms: land behind it. Without closed forms the freeze of the syntax (X9) says nothing for boards.
