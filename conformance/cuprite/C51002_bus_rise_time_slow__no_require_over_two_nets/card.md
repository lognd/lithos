Status: current

Rule: E10 (7.5): every net of a bus is checked and a refused board raises exactly one `C51002 bus_rise_time_slow`, at the first failing net in source order (`sda1`), although `scl1` (10kohm, `fx_i2c_c` `i2c1.scl`) is just as slow. No `require` line is written. The accept side has 2.2kohm pulls on both nets.
