+++
id = "01MA5B9RAGMP2YVEC03Q5P55TA"
title = "lithos check: CLI skeleton (LC2) and staged-check design note (LC0)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAH96HRXNARYH62JDK7NA"
reporter = "logandapp"
created = "2026-12-18T19:50:39Z"
updated = "2026-12-25T06:45:21Z"
labels = ["creates:docs/spec_review/LC0_*"]
scope = ["crates/lithos/lithos-cli/**", "crates/lithos/lithos-protocol/**", "crates/lithos/lithos-conformance/src/exit.rs", "docs/spec_review/LC0_*"]

[[acceptance]]
text = "lithos binary parses the core grammar (verb, --format, --workspace, --version), exits by one shared exit-class table, answers each unbuilt verb with 'lithos: not built: <verb>' exit 3, M00104 argument_unresolved for unknown flags, M00125 manifest_incomplete without lithos.toml; panic caught as class 3; lithos-conformance imports the lifted table"
bound = true
+++
