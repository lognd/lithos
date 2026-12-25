+++
id = "01MAP53CMC19VXVNNAPHEYP7WZ"
title = "A debugger shows each `static` by its name and the calls that led to a stop"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51W6VEX5QG0YYA52HZMSG"
reporter = "logandapp"
created = "2026-12-25T08:29:24Z"
updated = "2026-12-25T08:29:24Z"
idempotency_key = "plan-1-0-B-103"
aliases = ["plan B-103"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-link/src/dwarf.rs", "creates:crates/quartzite/quartzite-link/tests/dwarf.rs"]
scope = ["crates/quartzite/quartzite-obj/src/obj.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-mid/src/lower.rs", "docs/using_qz.md", "crates/quartzite/quartzite-link/src/dwarf.rs", "crates/quartzite/quartzite-link/tests/dwarf.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50XBWVGJ21XJFCS35APRW"

[[links]]
kind = "blocked-by"
target = "01MAP519QXEB55ZV31NXT654VB"

[[acceptance]]
text = "At a stop in a function of bldc_esc `gdb` prints `refs` and `st_d` with the names of their fields, and `bt` names each caller up to the task and the code that was interrupted. The page of `qz` says how to start gdb and VS Code with a probe."
bound = false
+++

Part of: The files of a build serve programmers, debuggers and people.

Rules: 29.5.5.

Red test: quartzite-link::dwarf::gdb_prints_the_fields_of_a_shared_object.

Base types, structures and variables at fixed addresses; no locals (29.5.5). `.debug_frame` needs the saved registers of each function, which the back end knows since ~S35APRW (B-036). gdb understands the return value of an exception by itself.
