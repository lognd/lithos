W7: the tim3 encoder count and the gpiob pins.

`board.tim3.count(per_rev: 4096)` takes a timer as a quadrature encoder: startup runs the part's
`start_count` sequence (encoder mode on both inputs, reload `per_rev - 1`, counter started) and
then gives the board's two encoder pins their alternate function. A timer without the sequence,
a counter too narrow for `per_rev - 1`, a board without nets on the timer's first two channels or
a pin without the alternate function in the part's `pins` record is `Q07009 hardware_absent`, and
the timer is taken once (`Q43001 resource_taken_twice`). The report states the reload and whether
the angle `(count * 2^16) /~ per_rev` is exact. `tim3` (a 16-bit general timer block, `tim_gp16.qzp`)
and pins pb4 and pb5 are added to the part facts. `qz check` of `bldc_esc` now stops at the
parameters of `task current`.
