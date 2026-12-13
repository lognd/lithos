Status: current

Rule: H2 ripple in linear range (7.5 H2, decision N14-C93 (7)): `V_bus / (4 L f_pwm) * R * G + I_pk R G` stays inside the linear range on both sides of the bias point of a bidirectional chain, at each reachable gain, with `L` the motor facet's `l_phase.lo` (phase to neutral) and `I_pk` = `phase_limit.hi`. Fixtures (fixture values): `drv8323rs` `v_lin: [0.25V, 0.25V]`, bias `vref_half`; `bldc_24v` `l_phase.lo` 27 uH; `vref` on `v3v3` 3.25V..=3.35V, so each side allows `vref.lo / 2 - 0.25V` = 1.375 V. With the four-terminal shunt `rs_a` (`lib.example.shunt_1m_2512`, 1 mohm +/- 1%, Kelvin-wired), `V_bus` 30 V and 20 kHz: at G = 40 the sum is 0.561 V + 1.212 V = 1.773 V (refuted); at G = 20 it is 0.887 V. The gain set is the `RegisterSet@1` reachable set (`regset_drv`, reset 20 included), so the fix is in the carry. The fixture CSA margins are symmetric, so the lower side refutes with the upper; no case here separates the two sides (DEFECTS.md D18). `allow` lists the absence codes of provers outside the case and the unwired driver and MCU pins.

Refused, `C53705 csa_linear_range`: `regset_drv = { writer = "quartzite:t.current", gain = ["20", "40"] }` (carries/carries.toml)

Fix: `regset_drv = { writer = "quartzite:t.current", gain = ["20"] }` (carries/carries.toml)
