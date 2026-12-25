+++
id = "01MAP51PPEQ6NJ51GMCBCHT4C7"
title = "The same sources give the same release folder, in any directory and on each host"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:29Z"
updated = "2026-12-25T08:28:29Z"
idempotency_key = "plan-1-0-V-115"
aliases = ["plan V-115"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/release.rs"]
scope = [".github/workflows/ci.yml", ".github/workflows/macos.yml", "crates/quartzite/qz/tests/release.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51FSDNPG7BJ7T8A0W82QE"

[[acceptance]]
text = "CI builds the examples twice in two directories with different user, time zone and locale and compares every file; a second job compares Linux, Windows and macOS. A copy without any `require` and any test gives the same image."
bound = false
+++

Part of: A release is complete or refused.

Rules: lithos 13.10; 27.2.

Red test: qz::release::two_directories_give_the_same_folder.

Rulings: V-Q11 (docs/spec/quartzite/1.0/RULINGS.md).

39.1 claims equal bytes for one host platform only; X2 asks for two runs. The known risks between hosts are path separators in names and the order of directory entries.
