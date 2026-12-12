Status: current

Rule: A bidirectional current needs the bidirectional bias.

Refused, `C53715 unidirectional_on_bidirectional_current`: `sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20, bias: vref_minus(0.3V)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }` (src/board.cup)

Fix: `sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20, bias: vref_half); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }` (src/board.cup)
