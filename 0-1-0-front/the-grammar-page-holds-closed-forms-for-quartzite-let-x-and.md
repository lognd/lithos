+++
id = "01MAP4ZKNWF6AAAD8P5R4W60V8"
title = "The grammar page holds closed forms for quartzite: `let x = ;` and `3 = a;` no longer parse"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:21Z"
updated = "2026-12-25T08:27:21Z"
idempotency_key = "plan-1-0-F-011"
aliases = ["plan F-011"]
labels = ["1.0", "area-f", "creates:tools/grammar/tests/test_closed_forms.py"]
scope = ["docs/spec/lithos/03_syntax/grammar.ebnf.md", "tools/grammar/peg.py", "tools/grammar/indep/peg.py", "tools/grammar/baseline.tsv", "tools/grammar/tests/test_closed_forms.py"]

[[links]]
kind = "blocked-by"
target = "01MAP4YS71TKKG5BVXB4WN3J26"

[[acceptance]]
text = "check_grammar.py refuses `let x = ;`, `let x;`, `3 = a;`, `f() = a;`, `f(), g();`, `if on f();`, `run t() every;`, `run t() every 5ms every 6ms;`, `task t(p) { }` and `test { }` (all accepted today) and still parses every quartzite block, case and example; both engines agree."
bound = false
+++

Part of: The files of the six first programs are read by one parser, and a wrong form is refused where it stands.

Rules: lithos 3.3; grammar page; quartzite 2.0.

Red test: tools/grammar/tests::test_closed_forms::the_ten_lines_are_refused.

Rulings: F-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The page comes as a package of the designer (page 02): one closed set of productions for programs, boards, part files and fact files, with accepted and refused lines and a generator of random programs. The ticket puts it into the tree, lets both engines read it and makes the gate check the blocks of the new pages, the examples and the cases with it.
