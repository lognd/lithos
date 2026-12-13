Status: current

Rule: An `Obligation@1` row with no `proved` or `refuted(..)` proof from its prover is refused at the ledger join under the owning product's code (CANON K3).

Refused, `C53905 thermal_intent_unproved`: `proofs = []` (carries/carries.toml)

Fix: `proofs = [{ id = "fluorite:cool_t.proof.thermal_intent.part_temp.drv", proves = "cuprite:t.part_temp.drv", outcome = "proved" }]` (carries/carries.toml)
