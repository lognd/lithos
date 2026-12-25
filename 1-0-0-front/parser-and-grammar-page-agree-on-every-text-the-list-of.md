+++
id = "01MAP550MT39WARD3CNX0RBW8G"
title = "Parser and grammar page agree on every text: the list of differences is empty"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5505M3YX66THCNHZ7VADQ"
reporter = "logandapp"
created = "2026-12-25T08:30:18Z"
updated = "2026-12-25T08:30:18Z"
idempotency_key = "plan-1-0-F-034"
aliases = ["plan F-034"]
labels = ["1.0", "area-f"]
scope = ["tools/grammar/indep/rs_compare.py", "crates/regolith/regolith-syntax/src/parser.rs", "crates/regolith/regolith-syntax/src/check.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZSGNR2MP4Y36S0VGYTPS"

[[links]]
kind = "blocked-by"
target = "01MAP50ZQT0NTJAQMN10SJSTFF"

[[links]]
kind = "blocked-by"
target = "01MAP52PN80TB8X9DKZBN6VJV0"

[[acceptance]]
text = "rs_differences.tsv has no row, the comparison runs over the specification of 1.0, all cases, all 13 programs and one million copies with one token changed, and the option to list a difference is gone."
bound = false
+++

Part of: Every other file of a workspace is read by the same parser.

Rules: grammar page.

Red test: tools/grammar/indep/tests::test_rs_compare::the_list_is_empty.

This is what freezes the syntax (exit criterion X9). A difference is settled by the page, unless the lead designer changes the page.
