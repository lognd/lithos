+++
id = "01MAP55XA6QRPSYTBHZE5ENCNS"
title = "A linear regulator that gets more power than its file allows is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:47Z"
updated = "2026-12-25T08:30:47Z"
idempotency_key = "plan-1-0-U-061"
aliases = ["plan U-061"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-front/src/facet.rs", "crates/cuprite/cuprite-board/src/regulator.rs", "conformance/cuprite/C50701*/**", "crates/cuprite/cuprite-board/tests/corpus.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z6FQP981D508JG67W2EY"

[[links]]
kind = "blocked-by"
target = "01MAP4ZQJNCRQTQ8FAANQQA7JE"

[[acceptance]]
text = "12 V to 3.3 V at 400 mA in a part with `p_max: 1W` is C50701 with 3.5 W beside 1 W; the same at 80 mA passes; a linear regulator without `p_max` has one open row."
bound = false
+++

Part of: Voltages, currents and supplies of a board are computed exactly and compared with the limits of its parts.

Rules: 7.5 E7; 7.3b regulator.

Red test: conformance/cuprite/C50701_dissipation.

Codes: C50701.

Ruling U-Q18. Power is (v_in.hi - v_out.lo) * load.hi. `p_max` holds at the highest air temperature of the board, with the copper that the data sheet states; the part file names the page.
