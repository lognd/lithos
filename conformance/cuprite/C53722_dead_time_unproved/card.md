Status: current

Rule: An `Obligation@1` row with no `proved` or `refuted(..)` proof from its prover is refused at the ledger join under the owning product's code (CANON K3).

Refused, `C53722 dead_time_unproved`: `proofs = []` (carries/carries.toml)

Fix: `proofs = [{ id = "quartzite:t.current.proof.dead_time.dead_time", proves = "cuprite:t.dead_time", outcome = "proved" }]` (carries/carries.toml)
