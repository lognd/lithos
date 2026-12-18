Status: current

Rule: E3 and E10 (7.5): the rise time of a net whose member states a bus limit is checked with no `require` line written. `fx_i2c_od` states `i2c1.rise_time_max` 300ns; with 60pF (15pF..=40pF plus two 10pF pins) a 10kohm +/- 1% pull rises in up to 513ns and is refused (`C51002 bus_rise_time_slow`); 2.2kohm rises in up to 113ns and passes.
