Status: current

Rule: A `part_temp` row needs a derivable heat for every power mode, and `ref .junction` needs the facet `thermal.theta_jp`.

Refused, `C53906 thermal_row_inputs_missing`: `require part_temp drv: <= 105degC ref .junction source "die limit";` (src/board.cup)

Fix: `proofs = [{ id = "fluorite:cool_t.proof.thermal_intent.part_temp.drv", proves = "cuprite:t.part_temp.drv", outcome = "proved" }]` (carries/carries.toml); `require part_temp drv: <= 105degC ref .pad source "pad limit";` (src/board.cup)
