Status: current

Rule: A `duty_max` row needs a chain whose ADC is triggered by its bridge timer and whose primary plant composes a `bridge`.

Refused, `C53725 settle_window_no_trigger`: `sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; plant p; }` (src/board.cup); `plant p: Plant<s> side plant { electrical { driver = drv; sense = [i_a] } valid { v_bus in 9V..=30V } }` (src/board.cup)

Fix: `sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: register(drv.csa_ctrl.gain, reset: 20)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; plant p; }` (src/board.cup); `plant p: Plant<s> side plant { electrical { bridge = br(averaged); driver = drv; sense = [i_a] } valid { v_bus in 9V..=30V } }` (src/board.cup)
