+++
id = "01MAP51PZA3684T6RRXXHQN78M"
title = "`lithos check --deny-open` ends with exit 1 when a row is open and names each one"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50XMHZJ690ARCEJF0NVG3"
reporter = "logandapp"
created = "2026-12-25T08:28:29Z"
updated = "2026-12-25T08:28:29Z"
idempotency_key = "plan-1-0-D-017"
aliases = ["plan D-017"]
labels = ["1.0", "area-d"]
scope = ["crates/quartzite/qz/src/cli.rs", "crates/quartzite/qz/tests/deny_unchecked.rs", "crates/cuprite/cup/src/main.rs", "crates/lithos/lithos-cli/src/**", "conformance/lithos/M00129_unchecked_denied/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZM7PR457KM0WY78E9SXJ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZNC9QP865W9FBA735JFN"

[[links]]
kind = "blocked-by"
target = "01MAP4ZPR5M686M8ZZH9RCQ551"

[[acceptance]]
text = "In a copy of hello_blink in which one number of a part file is taken out the run ends with M00129 and prints each open row with the fact that would close it. Without the flag the same run ends with 0. Both sides of the case run."
bound = false
+++

Part of: One command checks, builds and tests a board with its firmware and ends with one answer.

Rules: lithos 10.1.

Red test: conformance/lithos/M00129_unchecked_denied.

Codes: M00129.

cup and qz have the flag `--deny-unchecked` for rules without code. In 1.0 every rule has code, so the flag speaks of open rows and gets that word. It is for the CI of a user; the release gate needs no flag.
