Status: current

Rule: The low-side VDS reference of the chosen setting must match the board netting.

Refused, `C53719 vds_reference_mismatch`: `regset_drv = { writer = "quartzite:t.current", ls_ref = "sh" }` (carries/carries.toml)

Fix: `regset_drv = { writer = "quartzite:t.current", ls_ref = "sn" }` (carries/carries.toml)
