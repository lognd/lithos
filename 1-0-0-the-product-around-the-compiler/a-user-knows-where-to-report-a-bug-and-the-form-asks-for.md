+++
id = "01MAP561AXJPX6KYHVVPH7AJ7X"
title = "A user knows where to report a bug, and the form asks for what a repair needs"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:51Z"
updated = "2026-12-25T08:30:51Z"
idempotency_key = "plan-1-0-D-288"
aliases = ["plan D-288"]
labels = ["1.0", "area-d", "creates:SECURITY.md", "creates:CONTRIBUTING.md", "creates:.github/ISSUE_TEMPLATE/**"]
scope = ["crates/lithos/lithos-cli/src/**", "SECURITY.md", "CONTRIBUTING.md", ".github/ISSUE_TEMPLATE/**"]

[[links]]
kind = "blocked-by"
target = "01MAP54Q39P8WD39CJ0B1VRG9G"

[[acceptance]]
text = "SECURITY.md, CONTRIBUTING.md and two forms for issues. One form is for a program that was accepted and failed on the bench: it asks for the program, the board and what was seen. `lithos --version --json` prints the rest that the forms ask for."
bound = false
+++

Part of: 1.0 is frozen, tagged and can be trusted by the releases after it.

Rules: lithos 14.7.

Red test: lithos-cli::cli_args::version_as_json_has_release_system_and_sums.

An accepted program that fails is the one report that counts most: it is a hole in a guarantee.
