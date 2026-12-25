+++
id = "01MAP560E3D099KZAY1K0F07BH"
title = "One page sets up VS Code, Neovim, Helix and Zed with `lithos lsp`"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:50Z"
updated = "2026-12-25T08:30:50Z"
idempotency_key = "plan-1-0-D-068"
aliases = ["plan D-068"]
labels = ["1.0", "area-d", "creates:docs/editors.md"]
scope = [".github/workflows/ci.yml", "docs/editors.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP54XMQJ6DPC7MCGXE9339S"

[[acceptance]]
text = "Each of the four has a block to paste and one sentence on what one should see then. The blocks for Neovim and Helix run without a screen in CI and show the diagnostic of the test project."
bound = false
+++

Part of: The editor shows mistakes, declarations and types while one types.

Rules: lithos 14.7.

Red test: tools/tests/test_run_page.py::test_the_editor_page.

Rulings: D-Q2 (docs/spec/quartzite/1.0/RULINGS.md).
