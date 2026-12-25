+++
id = "01MAP5WJRGMS96N18YJNMDV7FN"
title = "Each wait of the start has a longest time, and their sum is a number of the report"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:10Z"
updated = "2026-12-25T08:43:10Z"
idempotency_key = "plan-1-0-H-232"
aliases = ["plan H-232"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "crates/quartzite/qz/src/report.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WJET8PJ1994H4RE10EZQ"

[[acceptance]]
text = "The report of blinky lists clock switch, regulator, memory copy, watchdog start and their sum, each with the limit it comes from; a wait that passes its limit enters the panic path and names the step; the option bit that starts the watchdog by itself is a fact, with the value of a new part."
bound = false
+++

Part of: From reset to the first task each step has its order, its longest time and its settings.

Rules: 20.0; 21.4.

Red test: quartzite-mid::runtime::the_start_is_a_sum_of_limits.

~DQX7V6Z (C-113) compares the sum with the `startup` window and owns Q34307 and Q34308. The limit of an `await` is a number of the manual, or `written` where the manual has none (FLASH_ACR, RCC_CFGR). The copy of .data counts by its size.
