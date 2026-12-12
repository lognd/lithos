Status: current

Rule: H2: ripple plus peak current must stay inside the CSA linear range.

Refused, `C53705 csa_linear_range`: `sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 40); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }` (src/board.cup)

Fix: `sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }` (src/board.cup)
