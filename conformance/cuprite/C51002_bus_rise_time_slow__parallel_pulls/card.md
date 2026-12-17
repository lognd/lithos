Status: current

Rule: E10 with E3 (decision N14-C179): the rise time `0.8473 R C` is read at the weakest combination of the parallel pulls (each at the high end of its band). Two 15kohm +/- 1% pulls are 7.575kohm together and rise in 385.09785ns over 60pF, past the 300ns of mode `fast`; two 10kohm pulls are 5.05kohm and rise in 256.7ns.

Refused, `C51002 bus_rise_time_slow`: see `refuse/src/board.cup` (src/board.cup)

Fix: two 10kohm pulls (src/board.cup)
