+++
id = "01MAP4ZEARBDVWGBGT00ZFYMF3"
title = "adc_batt sends its reading over the serial port once a second"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:15Z"
updated = "2026-12-25T08:45:38Z"
idempotency_key = "plan-1-0-D-103"
aliases = ["plan D-103"]
labels = ["1.0", "area-d"]
scope = ["examples/adc_batt/**", "crates/quartzite/qz/tests/examples.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z9MZ2BDT0TJQZBYSP6VJ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZBJ7YNHXRTVRB3029R9P"

[[links]]
kind = "blocked-by"
target = "01MAP4ZD6BW08GC8RG8QRK37ZK"

[[links]]
kind = "blocked-by"
target = "01MAP5WFN5KFQ3TKMQ0P4TMMYN"

[[links]]
kind = "blocked-by"
target = "01MAP5WKC5KPPCQ46VXEE2C7AS"

[[links]]
kind = "blocked-by"
target = "01MAP5WM9RYRZVCDS1JWCEPXJ1"

[[acceptance]]
text = "At 3.7 V on the battery net the program sends one line each second whose band holds 3700 mV, in the form `batt 3712 +/- 74 mV`. The value that is read and thrown away today is gone."
bound = false
+++

Part of: The first six programs are short, run on a board one can buy, and read easily.

Rules: quartzite 12.2, 7.1, 19.1.

Red test: qz::examples::adc_batt_sends_a_band_that_holds_the_voltage.

The test in the simulated board (area V) waits for this program: here the emulator with a set converter count is enough.
