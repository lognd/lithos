+++
id = "01MAP55DQ36SXESA8ZS85QQJPJ"
title = "No crate, page or case of 1.0 speaks of a code of this area that was cut"
type = "chore"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:31Z"
updated = "2026-12-25T08:30:31Z"
idempotency_key = "plan-1-0-V-098"
aliases = ["plan V-098"]
labels = ["1.0", "area-v", "creates:conformance/_later/**"]
scope = ["docs/spec/CODES.md", "docs/spec/lithos/04_regolith/4_11_diagnostic_registry.md", "conformance/lithos/**", "conformance/quartzite/**", "crates/lithos/lithos-conformance/tests/corpus.rs", "crates/regolith/regolith-carry/src/error.rs", "conformance/_later/**"]

[[links]]
kind = "blocked-by"
target = "01MAP555K874RNC06ZGSP6KRM8"

[[acceptance]]
text = "Each code with the verdict 1.x, later or retire in the plan of area V has that tier in CODES.md. No crate raises one of them, their 231 stub cases are deleted, their 61 full cases stand under conformance/_later, and the page Later names each 1.x code with its rule."
bound = false
+++

Part of: Every case of the corpus runs and is scored.

Rules: lithos 4.11.

Red test: lithos-conformance::corpus::no_case_of_a_cut_code_is_left.

The list is CODES_1_0.tsv of area V. regolith-carry/src/error.rs holds many of the R codes and loses them with the file kinds that go. A retired number is never used again.
