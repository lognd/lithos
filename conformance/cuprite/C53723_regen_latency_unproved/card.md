Status: current

Rule: An `Obligation@1` row with no `proved` or `refuted(..)` proof from its prover is refused at the ledger join under the owning product's code (CANON K3).

Refused, `C53723 regen_latency_unproved`: `proofs = []` (carries/carries.toml)

Fix: `proofs = [{ id = "quartzite:t.regen.proof.regen_latency.progress.vbus_clamp", proves = "cuprite:t.progress.vbus_clamp", outcome = "proved" }]` (carries/carries.toml)
