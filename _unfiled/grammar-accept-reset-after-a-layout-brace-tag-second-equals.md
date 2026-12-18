+++
id = "01MA4JW4Z1XEDYKMH3AATATEAP"
title = "grammar: accept = reset after a layout brace; tag second_equals refusal"
type = "bug"
category = "todo"
priority = "high"
reporter = "logandapp"
created = "2026-12-18T12:43:47Z"
updated = "2026-12-18T12:43:52Z"
scope = ["docs/spec/lithos/03_syntax/**", "conformance/quartzite/_fixtures/**", "conformance/quartzite/_toolchain/src/facts_reset*/**", "tools/grammar/**", "changelog.d/**"]

[[acceptance]]
text = "grammar gate (check_grammar.py docs/spec --corpus conformance) new_fail=0 on the tree"
bound = false
+++
