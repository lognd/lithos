Status: current

Rule: No chain of a driver is read while any channel of that driver calibrates.

Refused, `C53713 cal_crosstalk`: `sense_chain i_b: Current { stage shunt = rs[1]; stage amp = drv.csa(ch: b, gain: 20); stage adc = mcu.adc1.ch(2); in_modes [drive, brake]; cal: { driver: { at: [drive.entry], hold: 100us } }; }` (src/board.cup)

Fix: `sense_chain i_b: Current { stage shunt = rs[1]; stage amp = drv.csa(ch: b, gain: 20); stage adc = mcu.adc1.ch(2); in_modes [drive, brake]; cal: { driver: { at: [boot, fault_safe.entry], hold: 100us }, zero_current: { window: 64, mode: coast, when: omega_m <= 5[rad/s] } }; }` (src/board.cup)
