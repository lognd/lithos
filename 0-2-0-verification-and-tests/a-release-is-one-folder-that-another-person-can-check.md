+++
id = "01MAP51FSDNPG7BJ7T8A0W82QE"
title = "A release is one folder that another person can check without our tools"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:22Z"
updated = "2026-12-25T08:28:22Z"
idempotency_key = "plan-1-0-V-114"
aliases = ["plan V-114"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/src/release.rs", "creates:crates/quartzite/qz/tests/release.rs"]
scope = ["crates/lithos/lithos-io/src/lib.rs", "crates/quartzite/qz/src/release.rs", "crates/quartzite/qz/tests/release.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZE1G4ZCC15TNVRSQ00KV"

[[links]]
kind = "blocked-by"
target = "01MAP5180PDRGW5V63R8CYHRMX"

[[links]]
kind = "blocked-by"
target = "01MAP51BQZ239E87AVJ0JPD50F"

[[acceptance]]
text = "`derived/release/esc/` holds .elf, .bin, .hex, both reports, the bench records, SHA256SUMS, and sources.tsv with name and sha256 of each source, package and fact file and of the toolchain. `sha256sum -c SHA256SUMS` passes on a clean machine."
bound = false
+++

Part of: A release is complete or refused.

Rules: 27.2; lithos 14.6.

Red test: qz::release::the_folder_passes_sha256sum.

Write into a temporary directory and rename it at the end, through lithos-io: half a folder must never exist. Recordings that a test reads are sources too.
