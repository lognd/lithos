+++
id = "01MAP52HN815RDTJNZ6TA5FDH7"
title = "The grammar page holds closed forms for fact files: registers, groups, sequences and part facts"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP52387CME3BH0T18KQ3AZ6"
reporter = "logandapp"
created = "2026-12-25T08:28:57Z"
updated = "2026-12-25T08:45:49Z"
idempotency_key = "plan-1-0-F-036"
aliases = ["plan F-036"]
labels = ["1.0", "area-f"]
scope = ["docs/spec/lithos/03_syntax/grammar.ebnf.md", "tools/grammar/peg.py", "tools/grammar/indep/peg.py", "docs/spec/lithos/registry/facts.tsv"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZKNWF6AAAD8P5R4W60V8"

[[links]]
kind = "blocked-by"
target = "01MAP5WSH1BJE9M6QYJWEG7THW"

[[links]]
kind = "blocked-by"
target = "01MAP5WSTXH4Z6C9GR2H0316F7"

[[links]]
kind = "blocked-by"
target = "01MAP5WT4P7ZB3QDPFNHJSJTPE"

[[acceptance]]
text = "Each item of a `.qzp` and `.qzf` file has one production; a register row without an access word, a field without a width and a sequence step without its `;` are refused by both engines; every fact file of the repository parses."
bound = false
+++

Part of: Every other file of a workspace is read by the same parser.

Rules: quartzite 16.1b, 17.1, 18; grammar check 14.

Red test: tools/grammar/tests::test_closed_forms::the_wrong_lines_of_a_fact_file_are_refused.

Rulings: F-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

facts.tsv holds nine rows; 17.1 lists more access kinds (`w1t rc rs wset`): only those a processor of 1.0 has.
