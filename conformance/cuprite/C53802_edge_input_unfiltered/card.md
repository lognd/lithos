Status: current

Rule: (v0.5) An edge input's filter time constant must match the signal bandwidth.

Refused, `C53802 edge_input_unfiltered`: `net enc_a: analog { enc.a, mcu.pa0 }  // no filter, 2MHz signal` (src/board.cup)

Fix: `net enc_a: analog { enc.a, r_f.p1 }` (src/board.cup); `net enc_a_f: analog { r_f.p2, c_f.p1, mcu.pa0 }` (src/board.cup)
