+++
id = "01MAP55KXPHFM5Z066J133CM88"
title = "The VS Code extension colours both languages, starts the server and has a button for flash"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:37Z"
updated = "2026-12-25T08:30:37Z"
idempotency_key = "plan-1-0-D-067"
aliases = ["plan D-067"]
labels = ["1.0", "area-d", "creates:editors/vscode/**", "creates:tools/make_colours.py", "creates:tools/make_archive.py"]
scope = ["editors/vscode/**", "tools/make_colours.py", "tools/make_archive.py"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVDKXK8EXEJPFKKPH6TP"

[[links]]
kind = "blocked-by"
target = "01MAP54Q39P8WD39CJ0B1VRG9G"

[[links]]
kind = "blocked-by"
target = "01MAP559T3BANQGBXVEWYNYMRR"

[[acceptance]]
text = "The archive holds lithos.vsix, which installs with one command and without a network. The words to colour come from keywords.tsv, so that no word is forgotten. Without lithos on the path the extension says how to get it. A script opens blinky in a VS Code without a screen and sees one diagnostic."
bound = false
+++

Part of: The editor shows mistakes, declarations and types while one types.

Rules: lithos 14.1 regolith-lsp.

Red test: editors/vscode/test/open_blinky.js.

Rulings: D-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

The marketplace needs an account of the owner; the file works without one. No package of npm goes into the extension but the client of the protocol, whose licence is MIT: check it.
