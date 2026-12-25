+++
id = "01MAP530F41YST6F0S2KF9RCV3"
title = "Whether a processor pin drives its net follows from the function it is bound to"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP52FEPFF0CRX6MF32T3GWQ"
reporter = "logandapp"
created = "2026-12-25T08:29:12Z"
updated = "2026-12-25T08:29:12Z"
idempotency_key = "plan-1-0-U-032"
aliases = ["plan U-032"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/contention.rs", "crates/cuprite/cuprite-board/src/enable.rs", "conformance/cuprite/C50301*/**", "examples/apogee_fc/board/apogee_fc.cup", "crates/cuprite/cuprite-board/tests/corpus.rs"]

[[acceptance]]
text = "quad_fc, apogee_fc and grow_node no longer list `driver_contention`; `spi1.miso` and `usart1.rx` count as inputs, `spi1.sck` as an output, a timer channel as an input when the net has another driver; two SPI parts on one data line whose selects both float before the program runs are C50301, so apogee_fc gets a pull-up on each select here; every case of C50301 that is no FPGA case is full and runs."
bound = false
+++

Part of: Every signal of a board has one driver and a defined level.

Rules: 7.5 E3; 7.3b af.

Red test: conformance/cuprite/C50301_driver_contention__program_enable_unproved.

Codes: C50301.

Rulings: U-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

The part file states only names of functions: a table of about 40 names in cup gives the direction. The two fpga cases of NOT_RUN read a galena interface and leave 1.0.
