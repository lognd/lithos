Status: current

Rule: H11 (7.5), first clause: `rds_on(T.max) * i_max < v_ds_trip.lo`, so the VDS OCP does not trip in normal operation; a 0.06V trip setting is reached by the FET's hot drop at full current.

Refused, `C53801 ocp_window`: `regset_drv = { writer = "quartzite:t.current", vds_lvl = "0.06V" }` (carries/carries.toml)

Fix: `regset_drv = { writer = "quartzite:t.current", vds_lvl = "0.45V" }` (carries/carries.toml)
