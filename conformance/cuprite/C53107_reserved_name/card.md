Status: current

Rule: The seven obligation keywords are reserved names in board scope.

Refused, `C53107 reserved_name`: `sense_chain progress: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive]; }` (src/board.cup)

Fix: `sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive]; }` (src/board.cup)
