+++
id = "01MA4JW4Z1XEDYKMH3AATATEAP"
title = "grammar: accept = reset after a layout brace; tag second_equals refusal"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-18T12:43:47Z"
updated = "2026-12-25T06:44:25Z"
scope = ["docs/spec/lithos/03_syntax/**", "conformance/quartzite/_fixtures/**", "conformance/quartzite/_toolchain/src/facts_reset*/**", "changelog.d/**"]

[[acceptance]]
text = "grammar gate (check_grammar.py docs/spec --corpus conformance) new_fail=0 on the tree"
bound = true
+++
