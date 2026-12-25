+++
id = "01MAP4ZYG1J9FPZB24WSB7Y98E"
title = "A netlist that is missing, edited, too new or made from an older board stops the build"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:32Z"
updated = "2026-12-25T08:27:32Z"
idempotency_key = "plan-1-0-V-074"
aliases = ["plan V-074"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/qz/src/source.rs", "crates/regolith/regolith-tir/src/lib.rs", "crates/regolith/regolith-carry/src/check.rs", "conformance/lithos/R26005_carry_stale/**", "conformance/lithos/R26003_subject_unresolved/**", "conformance/lithos/R26004_carry_hand_edited/**", "conformance/lithos/R00801_format_version_unsupported/**"]

[[acceptance]]
text = "After an edit of blink_board.cup without a new `cup check`, `qz check` is R26005 at the `use` line and names that command; today it ends with exit 0. Missing is R26003, edited R26004, of a newer format R00801, and none of the four advises `git checkout`."
bound = false
+++

Part of: One list of rows carries every answer of a build.

Rules: 27.6; lithos 4.8.

Red test: conformance/lithos/R26005_carry_stale.

Codes: R26005 R26003 R26004 R00801.

Seen on main: a changed `boundary` line, old netlist, exit 0. The block `---request` of the netlist has the sha256 of the board source and of each facet package: compute both again and compare.
