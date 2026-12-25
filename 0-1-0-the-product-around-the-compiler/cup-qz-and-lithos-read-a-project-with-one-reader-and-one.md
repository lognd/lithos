+++
id = "01MAP504Y7AE0K6VQVP4DA2DD7"
title = "cup, qz and lithos read a project with one reader, and one mistake has one message"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:38Z"
updated = "2026-12-25T08:27:38Z"
idempotency_key = "plan-1-0-D-012"
aliases = ["plan D-012"]
labels = ["1.0", "area-d"]
scope = ["crates/lithos/magnetite/**", "crates/quartzite/qz/src/workspace.rs", "crates/cuprite/cup/src/check.rs", "crates/lithos/lithos-cli/src/lib.rs", "conformance/lithos/M00125_manifest_incomplete/**"]

[[acceptance]]
text = "A project file without `members`, one whose member directory does not exist and one with two firmware members are each refused by all three programs with the same code, sentence and place; both sides of M00125 run."
bound = false
+++

Part of: One command checks, builds and tests a board with its firmware and ends with one answer.

Rules: lithos 10.2.

Red test: magnetite::workspace::one_mistake_has_one_message.

Codes: M00125.

Three finders exist: qz/src/workspace.rs, cup/src/check.rs, lithos-cli/src/lib.rs. A dependency without a path is `not built` in qz and skipped without a word in cup; a missing package directory is M00117 in one and M00125 in the other.
