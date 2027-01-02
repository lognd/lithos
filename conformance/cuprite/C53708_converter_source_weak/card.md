Status: current

Rule: H4: the sample time must cover `max(10, (bits + 2) * ln 2)` source time constants (AN2834 s4.2.8; ten at 12 bits).

Refused, `C53708 converter_source_weak`: `sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage filter = rc(r: 10kohm, c: 1nF); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }` (src/board.cup)

Fix: `sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage filter = rc(r: 100ohm, c: 1nF); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }` (src/board.cup)
