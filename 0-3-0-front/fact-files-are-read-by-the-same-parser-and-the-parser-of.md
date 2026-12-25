+++
id = "01MAP52PN80TB8X9DKZBN6VJV0"
title = "Fact files are read by the same parser, and the parser of facts/syntax.rs is gone"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP52387CME3BH0T18KQ3AZ6"
reporter = "logandapp"
created = "2026-12-25T08:29:02Z"
updated = "2026-12-25T08:45:52Z"
idempotency_key = "plan-1-0-F-033"
aliases = ["plan F-033"]
labels = ["1.0", "area-f", "creates:crates/regolith/regolith-syntax/src/tree.rs"]
scope = ["crates/quartzite/quartzite-front/src/facts/syntax.rs", "crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/quartzite-front/tests/facts.rs", "crates/regolith/regolith-syntax/src/tree.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50N4398DKVRAP39NM6VE6"

[[links]]
kind = "blocked-by"
target = "01MAP52HN815RDTJNZ6TA5FDH7"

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
text = "Every `.qzp` and `.qzf` file of the examples and of conformance gives the same fact base as before (its printed form is compared); a fact word misspelt in a register row is R10212 at that word."
bound = false
+++

Part of: Every other file of a workspace is read by the same parser.

Rules: quartzite 16.1b, 17, 18; lithos 3.6 register row.

Red test: quartzite-front::facts::a_misspelt_fact_word_is_r10212.

775 lines of own parser. Do it before the fact files of the AVR and the RP2040 are written, or they are written against the old reader.
