Status: current

Rule: A chain is read only in its `in_modes`.

Refused, `C53709 sense_chain_mode_invalid`: `mode idle_m case pm.coast { }` (src/t.qz)

Fix: `mode idle_m case pm.coast { dormant [idle_log]; }` (src/t.qz)
