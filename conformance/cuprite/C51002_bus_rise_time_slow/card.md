Status: current

Rule: E10: the 30%-70% rise time `0.8473 R C` of every net of an I2C bus is at most the bus mode's limit (fixture `fx_i2c_c`: mode `fast`, 300ns); with 10kohm +/- 1% and the bus total of 15pF..=60pF (trace plus two 10pF pins) `sda1` rises in up to 0.8473 x 10.1kohm x 60pF = 513ns, with 2.2kohm in up to 113ns.

Refused, `C51002 bus_rise_time_slow`: `part r_sda: generic.resistor { r: 10kohm +/- 1% ~ norm(3sigma), size: 0402 }` (src/board.cup)

Fix: `part r_sda: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }` (src/board.cup)
