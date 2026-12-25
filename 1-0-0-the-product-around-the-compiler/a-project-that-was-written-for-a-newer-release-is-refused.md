+++
id = "01MAP55Z7SVJAR7WFED6KS5NZ4"
title = "A project that was written for a newer release is refused with the release it needs"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:49Z"
updated = "2026-12-25T08:30:49Z"
idempotency_key = "plan-1-0-D-018"
aliases = ["plan D-018"]
labels = ["1.0", "area-d"]
scope = ["crates/lithos/magnetite/**", "crates/quartzite/qz/src/cli.rs", "conformance/lithos/M00113_toolchain_mismatch/**"]

[[links]]
kind = "blocked-by"
target = "01MAP504Y7AE0K6VQVP4DA2DD7"

[[acceptance]]
text = '`edition = "1.2"` in lithos.toml is M00113 from all three programs. The message names 1.2, the release that runs and where to get the newer one. A project of 1.0 is taken by a release that calls itself 1.3 in the test. Both sides of the case run.'
bound = false
+++

Part of: One command checks, builds and tests a board with its firmware and ends with one answer.

Rules: lithos 10.2.

Red test: conformance/lithos/M00113_toolchain_mismatch.

Codes: M00113.

Rulings: D-Q11 (docs/spec/quartzite/1.0/RULINGS.md).

The table `[toolchain]` with one hash for each platform goes (D-Q11): nothing fills it, and all ten examples carry placeholders. `qz build --release` gives M00113 for another reason today.
