+++
id = "01MA5NRM0VBHKY49S4046WSTGJ"
title = "lithos-cli skeleton and shared exit classes (LC2)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAH96HRXNARYH62JDK7NA"
reporter = "logandapp"
created = "2026-12-18T22:53:32Z"
updated = "2026-12-25T06:46:26Z"
labels = ["creates:crates/lithos/lithos-cli/**", "creates:crates/lithos/lithos-protocol/**"]
scope = ["crates/lithos/lithos-conformance/src/exit.rs", "Cargo.lock", "crates/lithos/lithos-cli/**", "crates/lithos/lithos-protocol/**", "design/caps/lithos.grmb", "design/model.grmb"]

[[acceptance]]
text = "lithos-cli exit_classes and cli_args: arg grammar, --version prints 'lithos <version> build=none', --format text|json, --workspace; unknown verb or flag, missing value, repeat, no verb are M00104 argument_unresolved (span null); no lithos.toml with [workspace] is M00125 manifest_incomplete; every other verb prints 'lithos: not built: <verb>' and exits 3; a panic is one tool-defect line and exit 3"
bound = true

[[acceptance]]
text = "lithos-protocol exit_table: the class 2..5 table exists once in lithos-protocol; lithos-conformance exit.rs imports it and holds no literal table"
bound = true
+++
