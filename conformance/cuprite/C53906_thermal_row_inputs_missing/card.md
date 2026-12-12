Status: current

Rule: A `temp_assumed` row needs a derivable heat for every power mode, and `ref .junction` needs the facet `thermal.theta_jp`.

Refused, `C53906 thermal_row_inputs_missing`: `temp_assumed drv: 105degC ref .junction source "die limit";` (src/board.cup)

Fix: `proofs = [{ id = "fluorite:cool_t.proof.thermal_intent.temp_assumed.drv", proves = "cuprite:t.temp_assumed.drv", outcome = "proved" }]` (carries/carries.toml); `temp_assumed drv: 105degC ref .pad source "pad limit";` (src/board.cup)
