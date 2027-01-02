Status: current

Rule: H4 source impedance (7.5 H4, decision N14-C93 (6)): `t_sample.lo >= k_settle * (r_src.hi + r_ain.hi) * c_sh.hi`, `k_settle = max(10, (bits + 2) ln 2)`, so 10 at 12 bits (the bare `(bits + 2) ln 2` is 9.7). Fixture `stm32g474ceu6` (`lib.st`, as `stm32g4`; fixture values): `bits` 12, `r_ain.hi` 1 kohm, `c_sh.hi` 5 pF; `t_sample` 500 ns from the carry `board.v_bus.t_sample`. The divider's Thevenin resistance with `r_vb` 10 kohm +/- 0.1% is at most 9.100 kohm: 10 x 10.100 kohm x 5 pF = 505 ns > 500 ns (9.7 x would pass at 490 ns); with 9.1 kohm it is at most 8.342 kohm: 467 ns. `C50101` is allowed: the case leaves the unused MCU pins unwired.

Refused, `C53708 converter_source_weak`: `part r_vb: generic.resistor { r: 10kohm +/- 0.1%, size: 0603 }` (src/board.cup)

Fix: `part r_vb: generic.resistor { r: 9.1kohm +/- 0.1%, size: 0603 }` (src/board.cup)
