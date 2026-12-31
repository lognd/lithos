Status: current

Rule: `parasitic` lines that name one net are pieces of its copper (7.3): their capacitances add. Each piece alone would pass.

Refused, `C51002 bus_rise_time_slow`: two lines for `sda1`, 40 pF each at the high end, behind one pull-up of 4.7 kohm: 402 ns against 300 ns (src/board.cup)

Fix: a shorter ribbon, 5 pF: 262 ns. (accept side, src/board.cup)
