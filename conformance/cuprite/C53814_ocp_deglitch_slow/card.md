Status: current

Rule: H11 (7.5), second clause: the OCP trip plus its deglitch completes before `t_sc_withstand.lo` of the bridge FETs; a 1.88V trip setting lets a short run past the FET's withstand time.

Refused, `C53814 ocp_deglitch_slow`: `regset_drv = { writer = "quartzite:t.current", vds_lvl = "1.88V" }` (carries/carries.toml)

Fix: `regset_drv = { writer = "quartzite:t.current", vds_lvl = "0.45V" }` (carries/carries.toml)
