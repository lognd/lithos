+++
id = "01MAP5WSTXH4Z6C9GR2H0316F7"
title = "The file of a core without priority levels or without vectors as addresses can be written"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:17Z"
updated = "2026-12-25T08:43:17Z"
idempotency_key = "plan-1-0-H-017"
aliases = ["plan H-017"]
labels = ["1.0", "area-h", "creates:conformance/quartzite/_fixtures/avr8/**", "creates:conformance/quartzite/_fixtures/cortex_m0plus/**"]
scope = ["crates/quartzite/quartzite-front/src/facts/**", "crates/quartzite/quartzite-front/tests/facts.rs", "conformance/quartzite/_fixtures/avr8/**", "conformance/quartzite/_fixtures/cortex_m0plus/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WSH1BJE9M6QYJWEG7THW"

[[acceptance]]
text = "A file for an AVR (one handler level, vectors as jumps, 8-bit accesses, masking by the status register) and one for the Cortex-M0+ (four levels, PRIMASK) are read without the rows that the core does not have; a row that does not fit, `level` beside `levels: 1`, is refused at the row; the Cortex-M4 file gives the facts it gave before."
bound = false
+++

Part of: A fact file has one form for each fact, says where it comes from, and is checked before a driver reads it.

Rules: 16.1b; 20.0; B-Q3.

Red test: quartzite-front::facts::an_avr_core_file_is_read_without_levels.

Rulings: H-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

facts/build.rs wants isa, masking, task_level, atomic_width, extent_align, entry_return and level from every core. ~MDM1HB5 (C-131) and ~DZAJTW8 (C-141) read `masking`, area B the widths, the form of the vectors and the float unit.
