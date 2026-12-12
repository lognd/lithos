Status: current

Rule: A cuprite literal for a register-sourced driver setting restates the register writer's value.

Refused, `C53710 driver_setting_restated`: `sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 40); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }` (src/board.cup)

Fix: `sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: register(drv.csa_ctrl.gain, reset: 20)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }` (src/board.cup)
