+++
id = "01MAP4ZD6BW08GC8RG8QRK37ZK"
title = "The programs begin with `runtime { ..board.runtime }` and keep every byte of their images"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:14Z"
updated = "2026-12-25T08:27:14Z"
idempotency_key = "plan-1-0-D-101"
aliases = ["plan D-101"]
labels = ["1.0", "area-d"]
scope = ["examples/*/*/*.qz", "examples/quad_fc/pkgs/lib.fc/fc_mcu.qzf", "crates/quartzite/qz/tests/examples.rs"]

[[acceptance]]
text = "In eight of the nine programs the block of 7 to 14 lines is one line, and the image has the same sha256 as before. bldc_esc keeps its tick behind the spread. quad_fc needs more levels than its part file lists and gets the missing vectors there. A test counts written-out blocks."
bound = false
+++

Part of: The first six programs are short, run on a board one can buy, and read easily.

Rules: quartzite 20.4.

Red test: qz::examples::no_example_writes_out_its_runtime.

Tried on Dec 25 with qz of main: equal images for blinky, hello_blink, fade, adc_batt, hello, apogee_fc, grow_node and bldc_esc; quad_fc ends with Q34403. Do it before area C takes out `budget_timer`: that is one line less in each file.
