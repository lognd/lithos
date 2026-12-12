Status: current

Rule: An `Obligation@1` row with no `proved` or `refuted(..)` proof from its prover is refused at the ledger join under the owning product's code (CANON K3).

Refused, `C53724 settle_window_unproved`: `proofs = []` (carries/carries.toml)

Fix: `proofs = [{ id = "quartzite:t.current.proof.settle_window.duty_max.i_a", proves = "cuprite:t.duty_max.i_a", outcome = "proved" }]` (carries/carries.toml)
