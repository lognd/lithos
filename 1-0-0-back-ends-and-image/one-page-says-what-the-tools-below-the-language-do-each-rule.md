+++
id = "01MAP55J3N9MPFRPB92KW6TM34"
title = "One page says what the tools below the language do, each rule with the test that holds it"
type = "docs"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54QCCCXZKEFK962S6H2JD"
reporter = "logandapp"
created = "2026-12-25T08:30:36Z"
updated = "2026-12-25T08:30:36Z"
idempotency_key = "plan-1-0-B-134"
aliases = ["plan B-134"]
labels = ["1.0", "area-b"]
scope = ["docs/spec/quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/**", "docs/spec/lithos/10_tools/10_1_lithos_cli.md"]

[[links]]
kind = "blocked-by"
target = "01MAP548ESWKEW2XRXVWRK92HC"

[[links]]
kind = "blocked-by"
target = "01MAP54DSANZB7Z0APYA712F13"

[[links]]
kind = "blocked-by"
target = "01MAP54V49CJ3WFHPWWRMHA02N"

[[acceptance]]
text = "The page describes the low-level form, the object, the record, the instruction tables, the order of the start, the files of a build and how a part is written. The text of `sim` on the interpreter (29.5.6), of QMIR and HAIR, of the build order S1 to S4 and of soft float is gone from 29; links and gates pass."
bound = false
+++

Part of: The back end is frozen with nothing left over.

Rules: 29.1; 29.5; lithos 10.1.

Red test: tools/gates.py, with a list of the names of tests that the page gives.

Rulings: B-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

Section 29 has 132 KB. Write from the tests, not from the old text. The readers are the people who work on the back end; a user needs only the files of a build, which lithos 10.1 has.
