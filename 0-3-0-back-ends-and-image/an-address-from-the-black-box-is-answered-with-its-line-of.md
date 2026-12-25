+++
id = "01MAP53N2163BESY4RNG9S8X68"
title = "An address from the black box is answered with its line of the source"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP51W6VEX5QG0YYA52HZMSG"
reporter = "logandapp"
created = "2026-12-25T08:29:33Z"
updated = "2026-12-25T08:29:33Z"
idempotency_key = "plan-1-0-B-104"
aliases = ["plan B-104"]
labels = ["1.0", "area-b"]
scope = ["crates/quartzite/qz/src/cli.rs", "crates/quartzite/qz/src/lib.rs", "crates/quartzite/qz/tests/cli.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZB8ZRVTMNVKV24D4PMV2"

[[acceptance]]
text = "`qz explain 0x08000a12` in the workspace of bldc_esc prints function, file, line and the text of that line; for an address in a pool, a table or outside the image it says so. With the hash of another image it refuses."
bound = false
+++

Part of: The files of a build serve programmers, debuggers and people.

Rules: 29.1; 23.3.

Red test: qz::cli::an_address_is_answered_with_its_line.

`lines[]` of the annotation file gives it, no DWARF is read. The record of a fault holds return address, number of the site and hash of the image (~BS7FBZG (E-115), ~Y4JZ0DM (E-116), ~V57DJYC (E-120)).
