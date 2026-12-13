Status: current

Rule: The driver calibration step runs only in a mode whose bridge is off.

Refused, `C53714 cal_while_switching`: `sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; cal: { driver: { at: [boot, fault_safe.entry], hold: 100us }, zero_current: { window: 64, mode: drive, when: omega_m <= 5[rad/s] } }; }` (src/board.cup)

Fix: `sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; cal: { driver: { at: [boot, fault_safe.entry], hold: 100us }, zero_current: { window: 64, mode: coast, when: omega_m <= 5[rad/s] } }; }` (src/board.cup)
