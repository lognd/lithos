+++
id = "01M9WFSNQ3G61YYXDVB1R78AA0"
title = "spec: handle parameters in task bodies and the committed duty write (D11..D15)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T09:16:05Z"
updated = "2026-12-25T06:39:37Z"
scope = ["docs/spec", "conformance", "crates/lithos/lithos-conformance/tests/corpus.rs", "crates/lithos/lithos-conformance/src/**"]

[[acceptance]]
text = "Given the D11..D15 patch, when the conformance corpus lint test runs, then every conformance case stanza parses and lints, including the D11..D15 stubs"
bound = true
+++
