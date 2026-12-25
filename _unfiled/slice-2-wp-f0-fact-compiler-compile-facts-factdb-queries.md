+++
id = "01M9QJH4QFRM5FDNW86DPN59TS"
title = "Slice 2 WP-F0: fact compiler (compile_facts, FactDb queries; rows 79, 80)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T11:27:39Z"
updated = "2026-12-25T06:37:24Z"
idempotency_key = "slice2-wp-f0"
labels = ["creates:crates/quartzite/quartzite-front/tests/facts.rs"]
scope = ["crates/quartzite/quartzite-front/src/facts/**", "crates/quartzite/quartzite-front/tests/facts.rs"]

[[acceptance]]
text = "Given the g4 fixture set, when cargo test -p quartzite-front --test facts runs, then the_g4_fact_files_answer_the_blinky_queries and a_fact_form_outside_the_subset_is_unsupported_naming_it pass"
bound = true
+++

Package WP-F0 of docs/notes/slice2_plan.md section 8: compile .qzp and .qzf files of quartzite 16.1b into FactDb; rows 79 and 80 red then green.
