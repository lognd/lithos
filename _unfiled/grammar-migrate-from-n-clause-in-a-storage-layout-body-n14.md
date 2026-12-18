+++
id = "01MA5HCX77R1EGSDP6MXE9Z13R"
title = "grammar: migrate(from: n) clause in a storage layout body (N14-Q168)"
type = "task"
category = "todo"
priority = "medium"
reporter = "logandapp"
created = "2026-12-18T21:37:13Z"
updated = "2026-12-18T21:37:30Z"
labels = ["creates:conformance/quartzite/_examples/valid/s25_migrate*.qz"]
scope = ["docs/spec/lithos/03_syntax/grammar.ebnf.md", "docs/spec/quartzite/04_execution_model/s25_persistent_storage.md", "tools/grammar/cst_checks.py", "tools/grammar/tests/**", "conformance/quartzite/_examples/index.toml", "conformance/quartzite/_examples/valid/s25_migrate*.qz"]

[[acceptance]]
text = "grammar accepts the migrate clause per N14-Q168"
bound = false

[[acceptance]]
text = "grammar gate new_fail=0"
bound = false
+++
