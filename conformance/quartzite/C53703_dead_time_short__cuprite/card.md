Status: current

Rule: The solved controller dead time plus the driver's must cover the FET corner sum in the K6b row.

Refused, `C53703 dead_time_short`: `let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 20ns..=30ns);` (src/t.qz)

Fix: `let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns);` (src/t.qz)
